// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! Toda escrita em disco feita em nome de um rolê (F-015, D-010): ler,
//! escrever e apagar um arquivo sem nunca seguir um link simbólico em
//! nenhum trecho do caminho. Quem chama é o `executor`.
//!
//! O `bora` roda como root, e a pasta pessoal pertence a outra pessoa, que
//! pode trocar uma pasta por um link para `/etc` no meio da escrita. Por
//! isso o caminho nunca é entregue inteiro ao sistema: cada trecho é
//! aberto a partir da pasta anterior, já aberta, com `O_NOFOLLOW`, e um
//! link em qualquer trecho é recusado. Não existe intervalo entre conferir
//! e abrir em que alguém possa trocar o trecho (fronteira 4 de
//! `docs/architecture.md`).

use std::fmt;
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::OwnedFd;
use std::path::{Component, Path, PathBuf};

use rustix::fs::{AtFlags, FileType, FlockOperation, Gid, Mode, OFlags, Uid};
use rustix::io::Errno;

/// O dono que um arquivo ou uma pasta criada recebe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Dono {
    pub uid: u32,
    pub gid: u32,
}

/// O que se sabe de um arquivo lido, para devolvê-lo igual depois.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Metadados {
    /// As permissões, sem o tipo do arquivo: `0o644`.
    pub modo: u32,
    pub dono: Dono,
}

/// Por que uma operação em disco foi recusada ou falhou.
#[derive(Debug)]
pub enum ErroDeArquivo {
    /// O caminho não é absoluto, ou tem `.` ou `..`.
    CaminhoInvalido(PathBuf),
    /// Um trecho do caminho é um link simbólico (D-010).
    LinkSimbolico(PathBuf),
    /// O caminho existe, mas não é um arquivo comum (é uma pasta, um
    /// dispositivo, um pipe), ou um trecho do meio não é uma pasta.
    NaoEArquivo(PathBuf),
    /// O arquivo tem outro nome no disco (um link físico): lê-lo como root
    /// poderia copiar um arquivo protegido para a pasta de alguém.
    VariosNomes(PathBuf),
    /// O arquivo passa do tamanho que quem chamou aceita.
    Grande { caminho: PathBuf, limite: usize },
    /// Outra execução do `bora` está mexendo no registro.
    Ocupado(PathBuf),
    /// O sistema recusou a operação.
    Sistema {
        operacao: &'static str,
        caminho: PathBuf,
        causa: std::io::Error,
    },
}

impl fmt::Display for ErroDeArquivo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CaminhoInvalido(c) => {
                write!(f, "{} não é um caminho absoluto sem . nem ..", c.display())
            }
            Self::LinkSimbolico(c) => write!(
                f,
                "{} é um link simbólico, e o bora não escreve nem lê através de links (D-010)",
                c.display()
            ),
            Self::NaoEArquivo(c) => write!(f, "{} não é um arquivo comum", c.display()),
            Self::VariosNomes(c) => write!(
                f,
                "{} tem mais de um nome no disco (link físico), e o bora não mexe nele",
                c.display()
            ),
            Self::Grande { caminho, limite } => write!(
                f,
                "{} passa de {} KiB, o maior que o bora guarda",
                caminho.display(),
                limite / 1024
            ),
            Self::Ocupado(c) => write!(
                f,
                "outro bora está aplicando ou desfazendo um rolê agora (trava em {})",
                c.display()
            ),
            Self::Sistema {
                operacao,
                caminho,
                causa,
            } => write!(f, "não consegui {operacao} {}: {causa}", caminho.display()),
        }
    }
}

impl std::error::Error for ErroDeArquivo {}

/// Lê um arquivo comum de até `limite` bytes, com as permissões e o dono.
///
/// Devolve `None` quando o arquivo, ou uma pasta do caminho, não existe.
/// Recusa link simbólico em qualquer trecho, o que não é arquivo comum, o
/// arquivo com mais de um nome e o maior que o limite.
pub fn ler(caminho: &Path, limite: usize) -> Result<Option<(Vec<u8>, Metadados)>, ErroDeArquivo> {
    let (pasta, nome) = separar(caminho)?;
    let Some(pasta) = abrir_pasta(pasta, None)? else {
        return Ok(None);
    };
    // O O_NONBLOCK impede que um pipe posto no lugar do arquivo prenda o
    // bora na abertura; o fstat logo abaixo recusa o que não for arquivo.
    let fd = match rustix::fs::openat(
        &pasta,
        nome,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    ) {
        Ok(fd) => fd,
        Err(Errno::NOENT) => return Ok(None),
        Err(erro) => return Err(classificar(&pasta, nome, caminho, "abrir", erro)),
    };
    let estado = rustix::fs::fstat(&fd).map_err(|e| sistema("conferir", caminho, e))?;
    if FileType::from_raw_mode(estado.st_mode) != FileType::RegularFile {
        return Err(ErroDeArquivo::NaoEArquivo(caminho.to_path_buf()));
    }
    if estado.st_nlink > 1 {
        return Err(ErroDeArquivo::VariosNomes(caminho.to_path_buf()));
    }
    let mut conteudo = Vec::new();
    File::from(fd)
        .take(limite as u64 + 1)
        .read_to_end(&mut conteudo)
        .map_err(|causa| ErroDeArquivo::Sistema {
            operacao: "ler",
            caminho: caminho.to_path_buf(),
            causa,
        })?;
    if conteudo.len() > limite {
        return Err(ErroDeArquivo::Grande {
            caminho: caminho.to_path_buf(),
            limite,
        });
    }
    let metadados = Metadados {
        modo: estado.st_mode & 0o7777,
        dono: Dono {
            uid: estado.st_uid,
            gid: estado.st_gid,
        },
    };
    Ok(Some((conteudo, metadados)))
}

/// Escreve o arquivo inteiro, de uma vez: quem lê vê o arquivo antigo ou o
/// novo, nunca a metade.
///
/// As pastas que faltam são criadas com `0o755` e o mesmo `dono`. Sem
/// `dono`, o arquivo fica com quem roda o `bora`. Recusa link simbólico em
/// qualquer trecho, inclusive no próprio arquivo, e caminho que já existe
/// sem ser arquivo comum.
pub fn escrever(
    caminho: &Path,
    conteudo: &[u8],
    modo: u32,
    dono: Option<Dono>,
) -> Result<(), ErroDeArquivo> {
    let (pasta, nome) = separar(caminho)?;
    let pasta = abrir_ou_criar(pasta, dono)?;
    match rustix::fs::statat(&pasta, nome, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(estado) => match FileType::from_raw_mode(estado.st_mode) {
            FileType::RegularFile => {}
            FileType::Symlink => return Err(ErroDeArquivo::LinkSimbolico(caminho.to_path_buf())),
            _ => return Err(ErroDeArquivo::NaoEArquivo(caminho.to_path_buf())),
        },
        Err(Errno::NOENT) => {}
        Err(erro) => return Err(sistema("conferir", caminho, erro)),
    }

    // O arquivo novo nasce com outro nome na mesma pasta e só então toma o
    // lugar do antigo. O rename troca a entrada da pasta e não segue link.
    let temporario = format!(".{}.bora-{}", nome.to_string_lossy(), std::process::id());
    let fd = rustix::fs::openat(
        &pasta,
        temporario.as_str(),
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(0o600),
    )
    .map_err(|e| sistema("criar o temporário de", caminho, e))?;
    let resultado = gravar(fd, conteudo, modo, dono, caminho).and_then(|()| {
        rustix::fs::renameat(&pasta, temporario.as_str(), &pasta, nome)
            .map_err(|e| sistema("pôr no lugar", caminho, e))?;
        // Sem gravar a pasta, uma queda de energia pode desfazer o rename,
        // e o registro voltaria a uma versão sem o passo que já mudou a
        // máquina (F-012).
        rustix::fs::fsync(&pasta).map_err(|e| sistema("gravar a pasta de", caminho, e))
    });
    if resultado.is_err() {
        // O temporário não pode ficar para trás; se nem isso der, o erro
        // que importa é o da escrita.
        let _ = rustix::fs::unlinkat(&pasta, temporario.as_str(), AtFlags::empty());
    }
    resultado
}

fn gravar(
    fd: OwnedFd,
    conteudo: &[u8],
    modo: u32,
    dono: Option<Dono>,
    caminho: &Path,
) -> Result<(), ErroDeArquivo> {
    // O dono vem antes do modo: trocar o dono limpa os bits especiais.
    if let Some(dono) = dono {
        trocar_dono(&fd, dono).map_err(|e| sistema("trocar o dono de", caminho, e))?;
    }
    rustix::fs::fchmod(&fd, Mode::from_raw_mode(modo & 0o777))
        .map_err(|e| sistema("trocar as permissões de", caminho, e))?;
    let mut arquivo = File::from(fd);
    arquivo
        .write_all(conteudo)
        .and_then(|()| arquivo.sync_all())
        .map_err(|causa| ErroDeArquivo::Sistema {
            operacao: "escrever",
            caminho: caminho.to_path_buf(),
            causa,
        })
}

/// Apaga um arquivo comum. Devolve `false` quando ele já não existia.
/// Recusa link simbólico em qualquer trecho e o que não é arquivo comum.
pub fn apagar(caminho: &Path) -> Result<bool, ErroDeArquivo> {
    let (pasta, nome) = separar(caminho)?;
    let Some(pasta) = abrir_pasta(pasta, None)? else {
        return Ok(false);
    };
    match rustix::fs::statat(&pasta, nome, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(estado) => match FileType::from_raw_mode(estado.st_mode) {
            FileType::RegularFile => {}
            FileType::Symlink => return Err(ErroDeArquivo::LinkSimbolico(caminho.to_path_buf())),
            _ => return Err(ErroDeArquivo::NaoEArquivo(caminho.to_path_buf())),
        },
        Err(Errno::NOENT) => return Ok(false),
        Err(erro) => return Err(sistema("conferir", caminho, erro)),
    }
    rustix::fs::unlinkat(&pasta, nome, AtFlags::empty())
        .map_err(|e| sistema("apagar", caminho, e))?;
    Ok(true)
}

/// Cria a pasta, e as que faltam antes dela, e confere que nenhum trecho é
/// link. A última pasta fica com o modo dado mesmo quando já existia, para
/// o registro do `bora` voltar a ser só do root. As do caminho que já
/// existiam ficam como estão.
pub fn criar_pasta(caminho: &Path, modo: u32) -> Result<(), ErroDeArquivo> {
    let pasta = abrir_ou_criar(caminho, None)?;
    rustix::fs::fchmod(&pasta, Mode::from_raw_mode(modo & 0o777))
        .map_err(|e| sistema("trocar as permissões de", caminho, e))
}

/// Cria uma pasta que ainda não existe, com `0o755` e o `dono` dado, dentro
/// de uma que já existe. Falha se o nome já está em uso, até por uma pasta:
/// assim ela é sempre de quem a pediu, e nunca uma que outra conta pôs ali
/// antes. Recusa link simbólico em qualquer trecho.
pub fn criar_pasta_nova(caminho: &Path, dono: Option<Dono>) -> Result<(), ErroDeArquivo> {
    let (pai, nome) = separar(caminho)?;
    let pai = abrir_pasta(pai, None)?.ok_or_else(|| sistema("abrir", pai, Errno::NOENT))?;
    rustix::fs::mkdirat(&pai, nome, Mode::from_raw_mode(0o755))
        .map_err(|e| sistema("criar", caminho, e))?;
    if let Some(dono) = dono {
        let pasta = rustix::fs::openat(
            &pai,
            nome,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|e| classificar(&pai, nome, caminho, "abrir", e))?;
        trocar_dono(&pasta, dono).map_err(|e| sistema("trocar o dono de", caminho, e))?;
    }
    Ok(())
}

/// Uma trava exclusiva: enquanto ela existe, outro `bora` que pedir a
/// mesma trava recebe [`ErroDeArquivo::Ocupado`]. Ela se solta quando sai
/// de escopo ou quando o processo termina, mesmo se ele cair.
#[derive(Debug)]
pub struct Trava {
    // Só segurar o descritor já mantém a trava.
    _descritor: OwnedFd,
}

/// Pega a trava do arquivo dado, criando-o se preciso.
pub fn travar(caminho: &Path) -> Result<Trava, ErroDeArquivo> {
    let (pasta, nome) = separar(caminho)?;
    let pasta = abrir_ou_criar(pasta, None)?;
    let fd = rustix::fs::openat(
        &pasta,
        nome,
        OFlags::RDWR | OFlags::CREATE | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(0o600),
    )
    .map_err(|erro| classificar(&pasta, nome, caminho, "abrir", erro))?;
    match rustix::fs::flock(&fd, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(Trava { _descritor: fd }),
        Err(Errno::WOULDBLOCK) => Err(ErroDeArquivo::Ocupado(caminho.to_path_buf())),
        Err(erro) => Err(sistema("travar", caminho, erro)),
    }
}

/// Separa a pasta do nome do arquivo e confere que o caminho é absoluto e
/// sem `.` nem `..`.
fn separar(caminho: &Path) -> Result<(&Path, &std::ffi::OsStr), ErroDeArquivo> {
    let invalido = || ErroDeArquivo::CaminhoInvalido(caminho.to_path_buf());
    if !caminho.is_absolute()
        || caminho
            .components()
            .any(|c| matches!(c, Component::CurDir | Component::ParentDir))
    {
        return Err(invalido());
    }
    match (caminho.parent(), caminho.file_name()) {
        (Some(pasta), Some(nome)) => Ok((pasta, nome)),
        _ => Err(invalido()),
    }
}

/// Abre uma pasta trecho a trecho a partir de `/`, recusando link em
/// qualquer trecho.
///
/// `criar` diz o que fazer com a pasta que falta: `None` devolve `Ok(None)`,
/// e `Some(dono)` a cria com `0o755` e o dono dado (o de quem roda o
/// `bora`, quando o dono é `None`).
fn abrir_pasta(
    caminho: &Path,
    criar: Option<Option<Dono>>,
) -> Result<Option<OwnedFd>, ErroDeArquivo> {
    // shortcut: recusa link também nos trechos do sistema, como o /home que aponta para /var/home no Fedora Silverblue; trocar se uma distro validada tiver um link assim.
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let mut atual = rustix::fs::openat(rustix::fs::CWD, "/", flags, Mode::empty())
        .map_err(|e| sistema("abrir", Path::new("/"), e))?;
    let mut percorrido = PathBuf::from("/");
    for trecho in caminho.components() {
        let trecho = match trecho {
            Component::RootDir => continue,
            Component::Normal(trecho) => trecho,
            _ => return Err(ErroDeArquivo::CaminhoInvalido(caminho.to_path_buf())),
        };
        percorrido.push(trecho);
        let proxima = match rustix::fs::openat(&atual, trecho, flags, Mode::empty()) {
            Ok(fd) => fd,
            Err(Errno::NOENT) => {
                let Some(dono) = criar else {
                    return Ok(None);
                };
                match rustix::fs::mkdirat(&atual, trecho, Mode::from_raw_mode(0o755)) {
                    // Outro processo pode ter criado a pasta no meio tempo.
                    Ok(()) | Err(Errno::EXIST) => {}
                    Err(erro) => return Err(sistema("criar a pasta", &percorrido, erro)),
                }
                let fd = rustix::fs::openat(&atual, trecho, flags, Mode::empty())
                    .map_err(|erro| classificar(&atual, trecho, &percorrido, "abrir", erro))?;
                if let Some(dono) = dono {
                    trocar_dono(&fd, dono)
                        .map_err(|e| sistema("trocar o dono de", &percorrido, e))?;
                }
                fd
            }
            Err(erro) => return Err(classificar(&atual, trecho, &percorrido, "abrir", erro)),
        };
        atual = proxima;
    }
    Ok(Some(atual))
}

/// [`abrir_pasta`] criando o que falta.
fn abrir_ou_criar(caminho: &Path, dono: Option<Dono>) -> Result<OwnedFd, ErroDeArquivo> {
    // Com `criar`, a única volta sem pasta é a que já virou erro.
    abrir_pasta(caminho, Some(dono))?
        .ok_or_else(|| ErroDeArquivo::CaminhoInvalido(caminho.to_path_buf()))
}

/// Diz por que a abertura sem seguir link falhou: o Linux responde ELOOP
/// ou ENOTDIR para um link, e ENOTDIR também para um arquivo no meio do
/// caminho.
fn classificar(
    pasta: &OwnedFd,
    nome: &std::ffi::OsStr,
    caminho: &Path,
    operacao: &'static str,
    erro: Errno,
) -> ErroDeArquivo {
    if matches!(erro, Errno::LOOP | Errno::NOTDIR) {
        let tipo = rustix::fs::statat(pasta, nome, AtFlags::SYMLINK_NOFOLLOW)
            .map(|estado| FileType::from_raw_mode(estado.st_mode));
        return match tipo {
            Ok(FileType::Symlink) => ErroDeArquivo::LinkSimbolico(caminho.to_path_buf()),
            _ => ErroDeArquivo::NaoEArquivo(caminho.to_path_buf()),
        };
    }
    sistema(operacao, caminho, erro)
}

fn trocar_dono(fd: &OwnedFd, dono: Dono) -> rustix::io::Result<()> {
    rustix::fs::fchown(
        fd,
        Some(Uid::from_raw_unchecked(dono.uid)),
        Some(Gid::from_raw_unchecked(dono.gid)),
    )
}

fn sistema(operacao: &'static str, caminho: &Path, erro: Errno) -> ErroDeArquivo {
    ErroDeArquivo::Sistema {
        operacao,
        caminho: caminho.to_path_buf(),
        causa: erro.into(),
    }
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

    /// Uma pasta temporária só deste teste, apagada no fim. Criada por
    /// [`Pasta::na_vez`], ela guarda também a vez de
    /// [`sem_processos_em_paralelo`] até o fim do teste.
    pub(crate) struct Pasta(pub PathBuf, Option<std::sync::MutexGuard<'static, ()>>);

    /// Separa os testes que soltam uma trava e a pegam de novo dos que
    /// criam processos. Entre o fork e o exec, o filho guarda uma cópia de
    /// todo descritor aberto, a trava também, e a trava solta pelo teste
    /// continua presa até o exec. No `bora` isso não acontece, porque ele
    /// roda numa linha só; nos testes, que rodam em paralelo, acontecia.
    pub(crate) fn sem_processos_em_paralelo() -> std::sync::MutexGuard<'static, ()> {
        static VEZ: std::sync::Mutex<()> = std::sync::Mutex::new(());
        // Um teste que falhou segurando a vez não deve derrubar os outros.
        VEZ.lock()
            .unwrap_or_else(|envenenada| envenenada.into_inner())
    }

    impl Pasta {
        pub(crate) fn nova(nome: &str) -> Self {
            let caminho = std::env::temp_dir().join(format!("bora-{nome}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&caminho);
            std::fs::create_dir_all(&caminho).unwrap();
            // O temp_dir pode passar por um link (/tmp em algumas máquinas);
            // os testes precisam do caminho real.
            Self(std::fs::canonicalize(&caminho).unwrap(), None)
        }

        /// A pasta de um teste que pega a trava do registro mais de uma
        /// vez (aplica e depois desfaz): ele espera a vez dos testes que
        /// criam processos, ou um filho entre o fork e o exec seguraria a
        /// trava que o teste soltou.
        pub(crate) fn na_vez(nome: &str) -> Self {
            let vez = sem_processos_em_paralelo();
            let mut pasta = Self::nova(nome);
            pasta.1 = Some(vez);
            pasta
        }
    }

    impl Drop for Pasta {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn f015_escreve_le_e_apaga_criando_as_pastas() {
        let pasta = Pasta::nova("arquivos-ida-e-volta");
        let caminho = pasta.0.join("a/b/c.conf");
        escrever(&caminho, b"um", 0o640, None).unwrap();
        let (conteudo, metadados) = ler(&caminho, 100).unwrap().unwrap();
        assert_eq!(conteudo, b"um");
        assert_eq!(metadados.modo, 0o640);

        // Escrever de novo troca o arquivo inteiro e não deixa temporário.
        escrever(&caminho, b"dois", 0o600, None).unwrap();
        assert_eq!(std::fs::read(&caminho).unwrap(), b"dois");
        assert_eq!(std::fs::read_dir(pasta.0.join("a/b")).unwrap().count(), 1);

        assert!(apagar(&caminho).unwrap());
        assert!(!apagar(&caminho).unwrap());
        assert_eq!(ler(&caminho, 100).unwrap(), None);
        assert_eq!(ler(&pasta.0.join("nao/existe"), 100).unwrap(), None);
    }

    #[test]
    fn f015_recusa_link_simbolico_em_qualquer_trecho() {
        let pasta = Pasta::nova("arquivos-links");
        let alvo = pasta.0.join("alvo");
        std::fs::create_dir(&alvo).unwrap();
        std::fs::write(alvo.join("segredo"), "não toque").unwrap();
        // Uma pasta do meio que é link, e o próprio arquivo como link.
        symlink(&alvo, pasta.0.join("pasta-link")).unwrap();
        symlink(alvo.join("segredo"), pasta.0.join("arquivo-link")).unwrap();

        let pelo_meio = pasta.0.join("pasta-link/segredo");
        let no_fim = pasta.0.join("arquivo-link");
        for caminho in [&pelo_meio, &no_fim] {
            assert!(matches!(
                escrever(caminho, b"x", 0o644, None),
                Err(ErroDeArquivo::LinkSimbolico(_))
            ));
            assert!(matches!(
                ler(caminho, 100),
                Err(ErroDeArquivo::LinkSimbolico(_))
            ));
            assert!(matches!(
                apagar(caminho),
                Err(ErroDeArquivo::LinkSimbolico(_))
            ));
        }
        // Criar uma pasta nova dentro de um link também é recusado.
        assert!(matches!(
            escrever(&pasta.0.join("pasta-link/nova/x"), b"x", 0o644, None),
            Err(ErroDeArquivo::LinkSimbolico(_))
        ));
        assert_eq!(
            std::fs::read_to_string(alvo.join("segredo")).unwrap(),
            "não toque"
        );
        assert!(!alvo.join("nova").exists());
        assert!(symlink_metadata_e_link(&no_fim));
    }

    fn symlink_metadata_e_link(caminho: &Path) -> bool {
        std::fs::symlink_metadata(caminho)
            .unwrap()
            .file_type()
            .is_symlink()
    }

    #[test]
    fn f015_recusa_o_que_nao_e_arquivo_comum_e_link_fisico() {
        let pasta = Pasta::nova("arquivos-tipos");
        let sub = pasta.0.join("sub");
        std::fs::create_dir(&sub).unwrap();
        assert!(matches!(
            escrever(&sub, b"x", 0o644, None),
            Err(ErroDeArquivo::NaoEArquivo(_))
        ));
        assert!(matches!(ler(&sub, 10), Err(ErroDeArquivo::NaoEArquivo(_))));

        let original = pasta.0.join("original");
        std::fs::write(&original, "x").unwrap();
        std::fs::hard_link(&original, pasta.0.join("outro-nome")).unwrap();
        assert!(matches!(
            ler(&original, 10),
            Err(ErroDeArquivo::VariosNomes(_))
        ));

        std::fs::write(pasta.0.join("grande"), [0u8; 11]).unwrap();
        assert!(matches!(
            ler(&pasta.0.join("grande"), 10),
            Err(ErroDeArquivo::Grande { .. })
        ));
        // Um arquivo no lugar de uma pasta do meio.
        assert!(matches!(
            escrever(&pasta.0.join("grande/x"), b"x", 0o644, None),
            Err(ErroDeArquivo::NaoEArquivo(_))
        ));
    }

    #[test]
    fn f015_caminho_relativo_ou_com_ponto_ponto_e_recusado() {
        for caminho in ["relativo", "/tmp/../etc/passwd", "/"] {
            assert!(
                matches!(
                    escrever(Path::new(caminho), b"x", 0o644, None),
                    Err(ErroDeArquivo::CaminhoInvalido(_))
                ),
                "{caminho}"
            );
        }
    }

    #[test]
    fn f015_o_dono_vale_para_o_arquivo_e_as_pastas_criadas() {
        // Sem root, só dá para "trocar" para o próprio dono; o teste confere
        // que o caminho do dono roda e chega às pastas novas.
        let pasta = Pasta::nova("arquivos-dono");
        let eu = std::fs::metadata(&pasta.0).unwrap();
        let dono = Dono {
            uid: eu.uid(),
            gid: eu.gid(),
        };
        let caminho = pasta.0.join("nova/arquivo");
        escrever(&caminho, b"x", 0o600, Some(dono)).unwrap();
        let criada = std::fs::metadata(pasta.0.join("nova")).unwrap();
        assert_eq!((criada.uid(), criada.gid()), (dono.uid, dono.gid));
        assert_eq!(criada.permissions().mode() & 0o777, 0o755);
    }

    #[test]
    fn f015_a_pasta_nova_nunca_aceita_uma_que_ja_existe() {
        let pasta = Pasta::nova("pasta-nova");
        let nova = pasta.0.join("nova");
        criar_pasta_nova(&nova, None).unwrap();
        assert!(nova.is_dir());
        // De novo, o nome está em uso: por uma pasta, ou por um link.
        assert!(criar_pasta_nova(&nova, None).is_err());
        let link = pasta.0.join("link");
        symlink(&nova, &link).unwrap();
        assert!(criar_pasta_nova(&link, None).is_err());
        // Um link no meio do caminho, ou um pai que não existe.
        assert!(criar_pasta_nova(&link.join("dentro"), None).is_err());
        assert!(!nova.join("dentro").exists());
        assert!(criar_pasta_nova(&pasta.0.join("falta/dentro"), None).is_err());
    }

    #[test]
    fn f015_a_trava_impede_um_segundo_bora() {
        let _vez = sem_processos_em_paralelo();
        let pasta = Pasta::nova("arquivos-trava");
        let caminho = pasta.0.join("trava");
        let primeira = travar(&caminho).unwrap();
        assert!(matches!(travar(&caminho), Err(ErroDeArquivo::Ocupado(_))));
        drop(primeira);
        assert!(travar(&caminho).is_ok());
    }
}
