// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! As três operações de um rolê (D-002): aplicar com o registro do que foi
//! feito (F-012), conferir passo a passo (F-013) e desfazer a aplicação
//! mais recente a partir do registro (F-014). Quem chama é o `cli`, com um
//! rolê que já passou pela validação de `role`.
//!
//! É a única parte que roda comandos de um rolê (fronteira 3 de
//! `docs/architecture.md`), e toda escrita em disco passa por `arquivos`.
//! Os comandos saem pela interface [`Sistema`], para os testes trocarem o
//! sistema de verdade por um falso. O registro fica em `/var/lib/bora` e é
//! gravado antes de cada passo mudar a máquina: se o `bora` cair no meio,
//! o desfazer ainda sabe o que pode ter mudado. As regras estão em
//! `docs/specs/F-012-motor-do-role.md`.

use std::fmt;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::arquivos::{self, Dono, ErroDeArquivo, Metadados};
use crate::role::{self, Desktop, Gerenciador, Passo, Role};

/// A pasta do registro numa máquina de verdade.
pub const PASTA_DO_REGISTRO: &str = "/var/lib/bora";

/// A versão do formato do registro, gravada em cada um.
const FORMATO_DO_REGISTRO: u32 = 1;

/// O maior arquivo que o `bora` guarda antes de trocar. Um arquivo maior
/// faz o passo falhar antes de mudar qualquer coisa.
const LIMITE_DA_COPIA: usize = 16 * 1024 * 1024;

/// O que roda um programa. Na máquina é [`SistemaReal`]; nos testes, um
/// falso que anota as chamadas.
pub trait Sistema {
    /// Roda o programa sem shell, com a entrada fechada, e devolve o que
    /// ele escreveu. Para consultas, que não mudam nada.
    fn consultar(&mut self, argv: &[String]) -> io::Result<Saida>;

    /// Roda o programa sem shell, com a entrada fechada, deixando a saída
    /// dele ir para o terminal. Para o que muda a máquina e pode demorar,
    /// como instalar pacotes. `ambiente` soma variáveis às que já existem.
    fn mudar(&mut self, argv: &[String], ambiente: &[(&str, &str)]) -> io::Result<Saida>;

    /// Roda um ensaio ou uma consulta do gerenciador de pacotes, que não
    /// muda nada, na conta do `bora` e com `LC_ALL=C`, e devolve a saída
    /// padrão e a de erro juntas: é nelas que o gerenciador diz por que
    /// recusou, e as chaves da ficha de um pacote ficam em inglês.
    fn ensaiar(&mut self, argv: &[String]) -> io::Result<Saida>;
}

/// Como um programa terminou.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Saida {
    pub sucesso: bool,
    /// O código de saída; `None` quando um sinal matou o programa.
    pub codigo: Option<i32>,
    /// A saída padrão em [`Sistema::consultar`]; a padrão e a de erro em
    /// [`Sistema::ensaiar`]; vazia em [`Sistema::mudar`].
    pub texto: String,
}

/// O [`Sistema`] da máquina, com `std::process::Command`.
#[derive(Debug, Default)]
pub struct SistemaReal {
    /// A conta em que as consultas rodam. Com sudo, é a de quem chamou: o
    /// `conferir` de um rolê não passa por revisão nem confirmação, e por
    /// isso não roda como root (F-013 AC-10).
    pub consultar_como: Option<Conta>,
}

/// Uma conta para rodar as consultas: o dono e a pasta pessoal, que vira o
/// `HOME`. Sem ele, um `conferir` como `test -f ~/.x` olharia a pasta do
/// root, porque o sudo põe o `HOME` do root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conta {
    pub dono: Dono,
    pub casa: PathBuf,
}

impl Sistema for SistemaReal {
    fn consultar(&mut self, argv: &[String]) -> io::Result<Saida> {
        let mut comando = match &self.consultar_como {
            // Numa sessão nova, sem terminal: na sessão do bora o comando
            // poderia abrir /dev/tty e empurrar teclas no bora root ou no
            // shell root (TIOCSTI), e a troca de conta não serviria de nada
            // (S-013). O `unsafe` proibido deixa de fora o setsid() no filho,
            // então quem faz é o `setsid` do util-linux.
            Some(_) => {
                let Some((programa, resto)) = argv.split_first() else {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, "comando vazio"));
                };
                let mut com_sessao = vec!["setsid".to_owned(), "--wait".to_owned()];
                com_sessao.push(achar(programa)?.to_string_lossy().into_owned());
                com_sessao.extend_from_slice(resto);
                comando(&com_sessao)?
            }
            None => comando(argv)?,
        };
        if let Some(conta) = &self.consultar_como {
            // O std tira também os grupos extras do root ao trocar a conta.
            comando
                .uid(conta.dono.uid)
                .gid(conta.dono.gid)
                .env("HOME", &conta.casa);
        }
        let saida = comando
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()?;
        Ok(Saida {
            sucesso: saida.status.success(),
            codigo: saida.status.code(),
            texto: String::from_utf8_lossy(&saida.stdout).into_owned(),
        })
    }

    fn mudar(&mut self, argv: &[String], ambiente: &[(&str, &str)]) -> io::Result<Saida> {
        // O andamento dos programas vai para a saída de erro: a saída do bora
        // pode ser o prompt do `ajustar`, quando ele precisa instalar o curl.
        let status = comando(argv)?
            .envs(ambiente.iter().copied())
            .stdout(io::stderr())
            .status()?;
        Ok(Saida {
            sucesso: status.success(),
            codigo: status.code(),
            texto: String::new(),
        })
    }

    fn ensaiar(&mut self, argv: &[String]) -> io::Result<Saida> {
        let saida = comando(argv)?
            .env("LC_ALL", "C")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()?;
        let mut texto = String::from_utf8_lossy(&saida.stdout).into_owned();
        texto.push_str(&String::from_utf8_lossy(&saida.stderr));
        Ok(Saida {
            sucesso: saida.status.success(),
            codigo: saida.status.code(),
            texto,
        })
    }
}

/// O caminho do programa como o `Command` o acharia pelo `PATH`, para um
/// programa que não existe dar o mesmo erro com o `setsid` na frente.
fn achar(programa: &str) -> io::Result<PathBuf> {
    if programa.contains('/') {
        return Ok(PathBuf::from(programa));
    }
    let caminhos = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&caminhos)
        .map(|pasta| pasta.join(programa))
        .find(|caminho| caminho.is_file())
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
}

/// Um `Command` sem shell, com a entrada fechada para nenhum programa
/// parar esperando resposta, e rodando a partir de `/`.
fn comando(argv: &[String]) -> io::Result<Command> {
    let Some((programa, argumentos)) = argv.split_first() else {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "comando vazio"));
    };
    let mut comando = Command::new(programa);
    comando
        .args(argumentos)
        .stdin(Stdio::null())
        .current_dir("/");
    Ok(comando)
}

/// Onde e para quem o rolê é aplicado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contexto {
    /// O gerenciador de pacotes da máquina, se o `bora` conhece.
    pub gerenciador: Option<Gerenciador>,
    /// A pasta pessoal de quem chamou o `bora` (com sudo, a de quem pediu
    /// o sudo), que é o `~/` dos caminhos do rolê.
    pub pasta_pessoal: PathBuf,
    /// O dono que os arquivos e pastas criados na pasta pessoal recebem.
    pub dono_pessoal: Dono,
    /// A pasta do registro: [`PASTA_DO_REGISTRO`] numa máquina de verdade.
    pub registro: PathBuf,
}

impl Contexto {
    /// O caminho de verdade de um caminho do rolê: `~/` vira a pasta
    /// pessoal.
    pub fn caminho(&self, do_role: &str) -> PathBuf {
        match do_role.strip_prefix("~/") {
            Some(resto) => self.pasta_pessoal.join(resto),
            None => PathBuf::from(do_role),
        }
    }

    /// O dono de um arquivo novo: a pessoa, dentro da pasta pessoal dela;
    /// quem roda o `bora`, fora.
    fn dono_de(&self, caminho: &Path) -> Option<Dono> {
        // Uma conta de sistema pode ter `/` como pasta pessoal, e então
        // tudo estaria "dentro" dela.
        (self.pasta_pessoal != Path::new("/") && caminho.starts_with(&self.pasta_pessoal))
            .then_some(self.dono_pessoal)
    }

    fn aplicacoes(&self) -> PathBuf {
        self.registro.join("aplicacoes")
    }
}

/// O registro de uma aplicação, gravado em JSON (F-012).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registro {
    pub formato: u32,
    pub role_id: String,
    pub role_nome: String,
    /// O momento em que a aplicação começou, em segundos desde 1970 (UTC).
    pub inicio: u64,
    pub estado: Estado,
    /// O que cada passo mudou ou pode ter mudado, na ordem da aplicação.
    pub passos: Vec<Feito>,
    /// O que o desfazer deixou de propósito, com o motivo: um pacote de
    /// que outro passou a depender fica instalado (D-044). Fica fora do JSON
    /// quando vazio, e um registro antigo, sem ele, continua válido.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pendencias: Vec<String>,
    /// O número no rolê de cada item de `passos`, para as mensagens de um
    /// desfazer repetido falarem do mesmo passo que a primeira tentativa.
    /// Vazio quer dizer 1, 2, 3...: o aplicar grava um item por passo, em
    /// ordem, e só o desfazer que deixa passos para trás preenche a lista.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub numeros: Vec<usize>,
    /// O desktop escolhido no aplicar, quando o rolê depende dele (D-049),
    /// para o `conferir` usar a mesma escolha sem perguntar (B-014).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desktop: Option<Desktop>,
    /// A [`Role::soma`] do rolê aplicado, para o `bora promover` (F-055).
    /// Falta num registro de antes dele.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soma: Option<String>,
}

impl Registro {
    /// O número no rolê do item `i` de `passos`, contado de 1.
    fn numero_do_passo(&self, i: usize) -> usize {
        self.numeros.get(i).copied().unwrap_or(i + 1)
    }
}

/// Em que pé está uma aplicação.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Estado {
    /// Aplicando agora, ou o `bora` caiu no meio.
    EmAndamento,
    /// Todos os passos deram certo.
    Aplicado,
    /// Um passo falhou, ou o desfazer não conseguiu desfazer tudo: os
    /// passos que sobraram no registro ainda podem ter mudado a máquina.
    Interrompido,
    /// Tudo foi desfeito.
    Desfeito,
}

/// O que um passo mudou, com o necessário para desfazer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "lowercase")]
pub enum Feito {
    /// Os pacotes que não estavam instalados antes do passo. Só eles são
    /// removidos no desfazer.
    Pacotes {
        gerenciador: Gerenciador,
        instalados: Vec<String>,
    },
    /// Um arquivo escrito. `antes` diz como ele era, e `None` quer dizer
    /// que não existia. As cópias ficam na pasta da aplicação.
    Arquivo {
        caminho: PathBuf,
        antes: Option<Metadados>,
        copia: Option<String>,
        escrito: String,
    },
    /// Um comando rodado, com o comando que o desfaz.
    Comando { desfazer: Vec<String> },
}

/// O andamento, para o `cli` mostrar enquanto o trabalho anda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evento {
    /// Um passo vai começar: o número dele (de 1), o total e o que faz.
    Passo {
        numero: usize,
        total: usize,
        descricao: String,
    },
    /// Algo que a pessoa precisa saber, mas que não parou o trabalho.
    Aviso(String),
}

/// Por que uma operação parou.
#[derive(Debug)]
pub enum ErroDoExecutor {
    /// A escrita ou a leitura em disco foi recusada ou falhou.
    Arquivo(ErroDeArquivo),
    /// Um programa não pôde nem ser iniciado.
    Programa { programa: String, causa: io::Error },
    /// Um comando terminou com erro.
    Comando {
        argv: Vec<String>,
        codigo: Option<i32>,
    },
    /// A máquina não tem o que o passo pede.
    SemGerenciador { passo: usize },
    /// Outros pacotes dependem dos que o desfazer removeria, e removê-los
    /// levaria junto o que a pessoa instalou depois.
    Dependem { pacotes: Vec<String> },
    /// O registro não pôde ser lido ou gravado.
    Registro(String),
    /// O arquivo que o passo trocaria tem setuid, setgid ou sticky. O
    /// desfazer não devolveria esses bits, e um programa com setuid é
    /// assunto de segurança demais para um rolê mexer (B-011).
    BitsEspeciais(PathBuf),
    /// O gerenciador não conhece um pacote com exatamente esse nome, ou
    /// ele não ficou instalado depois do install (S-011, B-012).
    PacoteNaoExiste {
        nome: String,
        gerenciador: Gerenciador,
    },
}

impl fmt::Display for ErroDoExecutor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Arquivo(erro) => erro.fmt(f),
            Self::Programa { programa, causa } => {
                write!(f, "não consegui rodar {programa}: {causa}")
            }
            Self::Comando { argv, codigo } => {
                let codigo = codigo.map_or("um sinal".to_string(), |c| format!("o código {c}"));
                write!(f, "o comando \"{}\" terminou com {codigo}", argv.join(" "))?;
                // O caso comum no Arch é a base de pacotes velha (D-053).
                if argv.starts_with(&["pacman".to_string(), "-S".to_string()]) {
                    write!(
                        f,
                        ". Se o pacman não achou um arquivo para baixar, a base de pacotes está velha: atualize o sistema com \"sudo pacman -Syu\" e rode o bora de novo"
                    )?;
                }
                Ok(())
            }
            Self::SemGerenciador { passo } => write!(
                f,
                "o passo {passo} instala pacotes, e o rolê não diz os pacotes para esta distro"
            ),
            Self::Dependem { pacotes } => write!(
                f,
                "outros pacotes dependem de {}, e o bora não os remove para não levar junto o que foi instalado depois do rolê",
                pacotes.join(", ")
            ),
            Self::Registro(texto) => write!(f, "o registro do bora: {texto}"),
            Self::PacoteNaoExiste { nome, gerenciador } => {
                write!(
                    f,
                    "o {} não tem um pacote chamado exatamente {nome}, ou ele não ficou instalado",
                    gerenciador.nome()
                )?;
                // Uma base velha também não conhece um pacote novo (D-053).
                if *gerenciador == Gerenciador::Pacman {
                    write!(
                        f,
                        ". Se a base de pacotes está velha, atualize o sistema com \"sudo pacman -Syu\" e rode o bora de novo"
                    )?;
                }
                Ok(())
            }
            Self::BitsEspeciais(caminho) => write!(
                f,
                "{} tem setuid, setgid ou sticky, e o bora não troca um arquivo assim",
                caminho.display()
            ),
        }
    }
}

impl std::error::Error for ErroDoExecutor {}

impl From<ErroDeArquivo> for ErroDoExecutor {
    fn from(erro: ErroDeArquivo) -> Self {
        Self::Arquivo(erro)
    }
}

/// O que aplicar vai mudar, uma linha por passo, para a pessoa revisar
/// antes de confirmar (F-016). Não toca na máquina.
pub fn planejar(role: &Role, contexto: &Contexto) -> Vec<String> {
    role.manifesto()
        .passos
        .iter()
        .enumerate()
        .map(|(i, passo)| {
            let numero = i + 1;
            match passo {
                Passo::Pacotes(pacotes) => match contexto.gerenciador {
                    Some(g) if !pacotes.do_gerenciador(g).is_empty() => format!(
                        "{numero}. {}: instala com o {} os pacotes {}",
                        pacotes.descricao,
                        g.nome(),
                        pacotes.do_gerenciador(g).join(", ")
                    ),
                    _ => format!("{numero}. {}: sem pacotes para esta distro", pacotes.descricao),
                },
                Passo::Arquivo(arquivo) => format!(
                    "{numero}. {}: escreve {} (permissões 0o{:o}); um arquivo que já exista é guardado para o desfazer",
                    arquivo.descricao,
                    contexto.caminho(&arquivo.caminho).display(),
                    arquivo.modo
                ),
                Passo::Comando(comando) => format!(
                    "{numero}. {}: roda como root \"{}\"",
                    comando.descricao,
                    comando.aplicar.join(" ")
                ),
            }
        })
        .collect()
}

/// Aplica o rolê, passo a passo, gravando o registro antes de cada passo
/// mudar a máquina (F-012).
///
/// Para no primeiro passo que falha. O registro fica como `Interrompido`, e
/// [`desfazer`] desfaz o que chegou a ser feito. Devolve o número da
/// aplicação no registro.
pub fn aplicar(
    role: &Role,
    contexto: &Contexto,
    sistema: &mut dyn Sistema,
    avisar: &mut dyn FnMut(Evento),
) -> Result<u32, ErroDoExecutor> {
    let _trava = travar(contexto)?;
    let numero = proximo_numero(contexto)?;
    let pasta = contexto.aplicacoes().join(format!("{numero:06}"));
    arquivos::criar_pasta(&pasta, 0o700)?;

    let manifesto = role.manifesto();
    let mut registro = Registro {
        formato: FORMATO_DO_REGISTRO,
        role_id: manifesto.id.clone(),
        role_nome: manifesto.nome.clone(),
        inicio: agora(),
        estado: Estado::EmAndamento,
        passos: Vec::new(),
        pendencias: Vec::new(),
        numeros: Vec::new(),
        desktop: role.desktop(),
        soma: Some(role.soma()),
    };
    salvar(&pasta, &registro)?;

    let total = manifesto.passos.len();
    let mut resultado = Ok(());
    // O apt-get update roda uma vez por aplicação, e não por passo.
    let mut lista_atualizada = false;
    for (i, passo) in manifesto.passos.iter().enumerate() {
        avisar(Evento::Passo {
            numero: i + 1,
            total,
            descricao: descricao(passo).to_string(),
        });
        resultado = aplicar_passo(
            i,
            passo,
            contexto,
            sistema,
            &pasta,
            &mut registro,
            &mut lista_atualizada,
        );
        if resultado.is_err() {
            break;
        }
    }
    registro.estado = match (&resultado, registro.passos.is_empty()) {
        (Ok(()), _) => Estado::Aplicado,
        // Parou antes de mudar qualquer coisa: não sobra nada a desfazer, e
        // a aplicação não pode tomar a vez da anterior no desfazer.
        (Err(_), true) => Estado::Desfeito,
        (Err(_), false) => Estado::Interrompido,
    };
    // Se o passo falhou, o erro dele é o que a pessoa precisa ver; o
    // registro em andamento já basta para o desfazer.
    let salvo = salvar(&pasta, &registro);
    resultado?;
    salvo?;
    Ok(numero)
}

fn aplicar_passo(
    indice: usize,
    passo: &Passo,
    contexto: &Contexto,
    sistema: &mut dyn Sistema,
    pasta: &Path,
    registro: &mut Registro,
    lista_atualizada: &mut bool,
) -> Result<(), ErroDoExecutor> {
    match passo {
        Passo::Pacotes(pacotes) => {
            let gerenciador = contexto
                .gerenciador
                .filter(|g| !pacotes.do_gerenciador(*g).is_empty())
                .ok_or(ErroDoExecutor::SemGerenciador { passo: indice + 1 })?;
            let mut faltam = Vec::new();
            for nome in pacotes.do_gerenciador(gerenciador) {
                if !instalado(sistema, gerenciador, nome)? {
                    faltam.push(nome.clone());
                }
            }
            // Um nome que não existe é recusado antes de o passo entrar no
            // registro: o passo não mudou nada, e não há o que desfazer.
            if !faltam.is_empty() {
                preparar(sistema, gerenciador, &faltam, lista_atualizada)?;
            }
            registro.passos.push(Feito::Pacotes {
                gerenciador,
                instalados: faltam.clone(),
            });
            salvar(pasta, registro)?;
            if !faltam.is_empty() {
                instalar(sistema, gerenciador, &faltam)?;
            }
        }
        Passo::Arquivo(arquivo) => {
            let destino = contexto.caminho(&arquivo.caminho);
            let antes = arquivos::ler(&destino, LIMITE_DA_COPIA)?;
            if antes
                .as_ref()
                .is_some_and(|(_, metadados)| metadados.modo & 0o7000 != 0)
            {
                return Err(ErroDoExecutor::BitsEspeciais(destino));
            }
            let copia = match &antes {
                Some((conteudo, _)) => {
                    let nome = format!("copia-{indice}");
                    arquivos::escrever(&pasta.join(&nome), conteudo, 0o600, None)?;
                    Some(nome)
                }
                None => None,
            };
            let escrito = format!("escrito-{indice}");
            arquivos::escrever(
                &pasta.join(&escrito),
                arquivo.conteudo.as_bytes(),
                0o600,
                None,
            )?;
            let dono = match &antes {
                // Quem já era dono do arquivo continua dono.
                Some((_, metadados)) => Some(metadados.dono),
                None => contexto.dono_de(&destino),
            };
            registro.passos.push(Feito::Arquivo {
                caminho: destino.clone(),
                antes: antes.map(|(_, metadados)| metadados),
                copia,
                escrito,
            });
            salvar(pasta, registro)?;
            arquivos::escrever(&destino, arquivo.conteudo.as_bytes(), arquivo.modo, dono)?;
        }
        Passo::Comando(comando) => {
            registro.passos.push(Feito::Comando {
                desfazer: comando.desfazer.clone(),
            });
            salvar(pasta, registro)?;
            exigir(sistema.mudar(&comando.aplicar, &[]), &comando.aplicar)?;
        }
    }
    Ok(())
}

/// O resultado da conferência de um passo (F-013).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conferencia {
    pub descricao: String,
    pub certo: bool,
    /// O que está diferente, quando não está certo.
    pub detalhe: Option<String>,
}

/// Confere cada passo do rolê na máquina, sem mudar nada (F-013). Não usa
/// o registro: confere o rolê, mesmo que outra pessoa o tenha aplicado.
pub fn conferir(role: &Role, contexto: &Contexto, sistema: &mut dyn Sistema) -> Vec<Conferencia> {
    role.manifesto()
        .passos
        .iter()
        .enumerate()
        .map(|(i, passo)| {
            let detalhe = match conferir_passo(i, passo, contexto, sistema) {
                Ok(detalhe) => detalhe,
                Err(erro) => Some(erro.to_string()),
            };
            Conferencia {
                descricao: descricao(passo).to_string(),
                certo: detalhe.is_none(),
                detalhe,
            }
        })
        .collect()
}

/// `None` quando o passo está aplicado; senão, o que falta.
fn conferir_passo(
    indice: usize,
    passo: &Passo,
    contexto: &Contexto,
    sistema: &mut dyn Sistema,
) -> Result<Option<String>, ErroDoExecutor> {
    match passo {
        Passo::Pacotes(pacotes) => {
            let gerenciador = contexto
                .gerenciador
                .filter(|g| !pacotes.do_gerenciador(*g).is_empty())
                .ok_or(ErroDoExecutor::SemGerenciador { passo: indice + 1 })?;
            let mut faltam = Vec::new();
            for nome in pacotes.do_gerenciador(gerenciador) {
                if !instalado(sistema, gerenciador, nome)? {
                    faltam.push(nome.as_str());
                }
            }
            Ok((!faltam.is_empty()).then(|| format!("faltam os pacotes {}", faltam.join(", "))))
        }
        Passo::Arquivo(arquivo) => {
            let destino = contexto.caminho(&arquivo.caminho);
            let lido = match arquivos::ler(&destino, role::LIMITE_DO_CONTEUDO) {
                // Maior que o maior conteúdo que um rolê pode ter: não é o
                // conteúdo do rolê.
                Err(ErroDeArquivo::Grande { .. }) => {
                    return Ok(Some(format!("{} tem outro conteúdo", destino.display())));
                }
                outro => outro?,
            };
            Ok(match lido {
                None => Some(format!("{} não existe", destino.display())),
                Some((conteudo, _)) if conteudo != arquivo.conteudo.as_bytes() => {
                    Some(format!("{} tem outro conteúdo", destino.display()))
                }
                Some((_, metadados)) if metadados.modo != arquivo.modo => Some(format!(
                    "{} tem as permissões 0o{:o}, e o rolê pede 0o{:o}",
                    destino.display(),
                    metadados.modo,
                    arquivo.modo
                )),
                Some(_) => None,
            })
        }
        Passo::Comando(comando) => {
            let saida = sistema
                .consultar(&comando.conferir)
                .map_err(|causa| programa(&comando.conferir, causa))?;
            Ok((!saida.sucesso).then(|| {
                format!(
                    "\"{}\" diz que não está aplicado",
                    comando.conferir.join(" ")
                )
            }))
        }
    }
}

/// A aplicação que [`desfazer`] desfaria agora: a mais recente que não foi
/// desfeita. `None` quando não há nenhuma.
pub fn pendente(contexto: &Contexto) -> Result<Option<(u32, Registro)>, ErroDoExecutor> {
    achar_aplicacao(contexto, |registro| registro.estado != Estado::Desfeito)
}

/// A aplicação mais recente que `serve` aceita.
pub fn achar_aplicacao(
    contexto: &Contexto,
    serve: impl Fn(&Registro) -> bool,
) -> Result<Option<(u32, Registro)>, ErroDoExecutor> {
    for numero in numeros(contexto)?.into_iter().rev() {
        let pasta = pasta_da(contexto, numero);
        // Uma pasta sem registro é de um aplicar que caiu antes de gravar
        // o primeiro: nada mudou, e ela não pode travar o desfazer das
        // anteriores.
        if arquivos::ler(&pasta.join("registro.json"), LIMITE_DA_COPIA)?.is_none() {
            continue;
        }
        let registro = carregar(&pasta)?;
        if serve(&registro) {
            return Ok(Some((numero, registro)));
        }
    }
    Ok(None)
}

/// Diz se a aplicação pendente é deste rolê e parou no meio, isto é, se
/// `bora desfazer` voltaria o que ele mudou. Depois de um erro, a dica de
/// desfazer só aparece nesse caso: um erro antes de qualquer mudança (outro
/// `bora` com a trava, um link no primeiro arquivo) deixa pendente a
/// aplicação anterior, que pode ser de outro rolê.
pub fn ficou_pela_metade(contexto: &Contexto, role_id: &str) -> bool {
    matches!(
        pendente(contexto),
        Ok(Some((_, registro))) if registro.role_id == role_id && registro.estado == Estado::Interrompido
    )
}

/// O que desfazer vai fazer, uma linha por passo, na ordem em que vai
/// acontecer, para a pessoa revisar antes de confirmar (F-016).
pub fn planejar_desfazer(registro: &Registro) -> Vec<String> {
    registro
        .passos
        .iter()
        .rev()
        .map(linha_de_desfazer)
        .collect()
}

/// O que desfazer um passo faz, numa linha.
fn linha_de_desfazer(feito: &Feito) -> String {
    match feito {
        Feito::Pacotes { instalados, .. } if instalados.is_empty() => {
            "nada a remover: os pacotes já estavam instalados antes do rolê".to_string()
        }
        Feito::Pacotes {
            gerenciador,
            instalados,
        } => format!(
            "remove com o {} os pacotes {}",
            gerenciador.nome(),
            instalados.join(", ")
        ),
        Feito::Arquivo {
            caminho,
            antes: Some(_),
            ..
        } => format!("devolve o {} que existia antes", caminho.display()),
        Feito::Arquivo { caminho, .. } => format!("apaga {}", caminho.display()),
        Feito::Comando { desfazer } => format!("roda como root \"{}\"", desfazer.join(" ")),
    }
}

/// O resultado de um desfazer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desfeito {
    pub numero: u32,
    pub role_nome: String,
    /// Os passos que não deu para desfazer, com o motivo. Eles ficam no
    /// registro, e um novo desfazer tenta de novo.
    pub falhas: Vec<String>,
    /// O que ficou de propósito, também gravado no registro (D-044).
    pub pendencias: Vec<String>,
}

/// Desfaz a aplicação mais recente que ainda não foi desfeita, do último
/// passo para o primeiro (F-014). `Ok(None)` quando não há o que desfazer.
/// Com `revisada`, recusa sem mudar nada se a aplicação da vez não é a que
/// a pessoa revisou e confirmou.
///
/// Um passo que falha não para os outros. Um arquivo que mudou depois do
/// rolê fica como está, com um aviso, porque apagá-lo perderia o trabalho
/// de alguém.
pub fn desfazer(
    contexto: &Contexto,
    revisada: Option<u32>,
    sistema: &mut dyn Sistema,
    avisar: &mut dyn FnMut(Evento),
) -> Result<Option<Desfeito>, ErroDoExecutor> {
    let _trava = travar(contexto)?;
    let Some((numero, mut registro)) = pendente(contexto)? else {
        return Ok(None);
    };
    // Entre a revisão e a trava, outro bora pode ter aplicado um rolê: a
    // pessoa confirmou desfazer a aplicação que viu, e não outra.
    if revisada.is_some_and(|revisada| revisada != numero) {
        return Err(ErroDoExecutor::Registro(format!(
            "a aplicação mais recente mudou para a {numero} depois da revisão; nada foi desfeito, rode de novo para revisar"
        )));
    }
    let pasta = pasta_da(contexto, numero);
    let total = registro.passos.len();
    let mut sobraram = Vec::new();
    let mut falhas = Vec::new();
    let mut pendencias = Vec::new();
    for (i, feito) in registro.passos.iter().enumerate().rev() {
        avisar(Evento::Passo {
            numero: total - i,
            total,
            descricao: linha_de_desfazer(feito),
        });
        if let Err(erro) = desfazer_passo(feito, &pasta, sistema, avisar, &mut pendencias) {
            let numero = registro.numero_do_passo(i);
            falhas.push(format!("passo {numero}: {erro}"));
            sobraram.push((numero, feito.clone()));
        }
    }
    sobraram.reverse();
    registro.estado = if sobraram.is_empty() {
        Estado::Desfeito
    } else {
        Estado::Interrompido
    };
    (registro.numeros, registro.passos) = sobraram.into_iter().unzip();
    registro.pendencias.extend(pendencias.iter().cloned());
    salvar(&pasta, &registro)?;
    Ok(Some(Desfeito {
        numero,
        role_nome: registro.role_nome,
        falhas,
        pendencias,
    }))
}

fn desfazer_passo(
    feito: &Feito,
    pasta: &Path,
    sistema: &mut dyn Sistema,
    avisar: &mut dyn FnMut(Evento),
    pendencias: &mut Vec<String>,
) -> Result<(), ErroDoExecutor> {
    match feito {
        Feito::Pacotes {
            gerenciador,
            instalados,
        } => {
            // Só remove o que ainda está lá: o aplicar pode ter caído antes
            // de instalar.
            let mut presentes = Vec::new();
            for nome in instalados {
                if instalado(sistema, *gerenciador, nome)? {
                    presentes.push(nome.clone());
                }
            }
            if !presentes.is_empty() {
                match remover(sistema, *gerenciador, &presentes) {
                    // Outro pacote passou a depender destes: removê-los
                    // levaria o outro junto. Ficam instalados, com aviso, e
                    // a pendência vai para o registro (D-044).
                    Err(ErroDoExecutor::Dependem { pacotes }) => {
                        let pendencia = format!(
                            "os pacotes {} ficaram instalados, porque outros pacotes dependem deles",
                            pacotes.join(", ")
                        );
                        avisar(Evento::Aviso(pendencia.clone()));
                        pendencias.push(pendencia);
                    }
                    outro => outro?,
                }
            }
        }
        Feito::Arquivo {
            caminho,
            antes,
            copia,
            escrito,
        } => {
            let escrito = ler_do_registro(&pasta.join(escrito))?;
            let mudou_depois = || {
                Evento::Aviso(format!(
                    "{} mudou depois do rolê e ficou como está; o que existia antes está em {}",
                    caminho.display(),
                    copia.as_ref().map_or_else(
                        || "lugar nenhum, porque ele não existia".to_string(),
                        |copia| pasta.join(copia).display().to_string()
                    )
                ))
            };
            let atual = match arquivos::ler(caminho, LIMITE_DA_COPIA) {
                // Um link, um link físico, uma pasta ou um arquivo grande
                // no lugar do que o rolê escreveu é um arquivo que mudou
                // depois dele. Tratado como erro, ele travaria para sempre
                // o desfazer desta aplicação e das mais antigas.
                Err(
                    ErroDeArquivo::LinkSimbolico(_)
                    | ErroDeArquivo::NaoEArquivo(_)
                    | ErroDeArquivo::VariosNomes(_)
                    | ErroDeArquivo::Grande { .. },
                ) => {
                    avisar(mudou_depois());
                    return Ok(());
                }
                outro => outro?,
            };
            let original = match copia {
                Some(copia) => Some(ler_do_registro(&pasta.join(copia))?),
                None => None,
            };
            match (atual, antes, original) {
                // O arquivo está como o rolê deixou: volta ao que era.
                (Some((conteudo, _)), Some(antes), Some(original)) if conteudo == escrito => {
                    arquivos::escrever(caminho, &original, antes.modo, Some(antes.dono))?;
                }
                (Some((conteudo, _)), None, _) if conteudo == escrito => {
                    arquivos::apagar(caminho)?;
                }
                // O aplicar caiu antes de escrever: nada mudou.
                (None, None, _) => {}
                (Some((conteudo, _)), Some(_), Some(original)) if conteudo == original => {}
                // Alguém mudou o arquivo depois do rolê.
                _ => avisar(mudou_depois()),
            }
        }
        Feito::Comando { desfazer } => {
            exigir(sistema.mudar(desfazer, &[]), desfazer)?;
        }
    }
    Ok(())
}

/// Diz se o pacote está instalado, perguntando ao gerenciador.
fn instalado(
    sistema: &mut dyn Sistema,
    gerenciador: Gerenciador,
    nome: &str,
) -> Result<bool, ErroDoExecutor> {
    let argv: Vec<String> = match gerenciador {
        Gerenciador::Apt => vec!["dpkg-query", "-W", "-f=${db:Status-Status}\\n", nome],
        Gerenciador::Dnf => vec!["rpm", "-q", "--quiet", nome],
        Gerenciador::Pacman => vec!["pacman", "-Qq", nome],
    }
    .into_iter()
    .map(String::from)
    .collect();
    let saida = sistema
        .consultar(&argv)
        .map_err(|causa| programa(&argv, causa))?;
    Ok(match gerenciador {
        // O dpkg-query também sai com 0 para um pacote removido que deixou
        // a configuração; só "installed" quer dizer instalado. Um pacote
        // Multi-Arch: same dá uma linha por arquitetura, e basta uma.
        Gerenciador::Apt => saida.sucesso && saida.texto.lines().any(|l| l == "installed"),
        Gerenciador::Dnf | Gerenciador::Pacman => saida.sucesso,
    })
}

/// O apt não pode parar para perguntar nada no meio do rolê.
const AMBIENTE_DO_APT: &[(&str, &str)] = &[("DEBIAN_FRONTEND", "noninteractive")];

/// Deixa o gerenciador pronto para instalar `nomes`: atualiza a lista do
/// apt, uma vez por aplicação, e confere que cada nome existe exatamente.
/// O apt-get lê como expressão regular um nome com "." ou "+" que não
/// existe, e instalaria pacotes que a revisão não mostrou (S-011).
fn preparar(
    sistema: &mut dyn Sistema,
    gerenciador: Gerenciador,
    nomes: &[String],
    lista_atualizada: &mut bool,
) -> Result<(), ErroDoExecutor> {
    if gerenciador == Gerenciador::Apt && !*lista_atualizada {
        // A lista de pacotes de uma máquina recém-instalada pode estar
        // velha, e o install falha sem ela.
        let atualizar = com_nomes(&["apt-get", "update"], &[]);
        exigir(sistema.mudar(&atualizar, AMBIENTE_DO_APT), &atualizar)?;
        *lista_atualizada = true;
    }
    for nome in nomes {
        existe(sistema, gerenciador, nome)?;
    }
    Ok(())
}

/// Instala o `curl`, que baixa o catálogo (D-045), fora de qualquer rolê e
/// sem registro para desfazer. Confere o nome exato antes e a instalação
/// depois, como um passo de pacotes.
pub fn instalar_o_curl(
    sistema: &mut dyn Sistema,
    gerenciador: Gerenciador,
) -> Result<(), ErroDoExecutor> {
    let mut nomes = vec!["curl".to_string()];
    // No Debian e no Ubuntu, o curl só recomenda os certificados, e sem os
    // recomendados (D-051) ele não abre conexão HTTPS nenhuma. No Fedora e
    // no Arch, eles vêm como dependência.
    if gerenciador == Gerenciador::Apt {
        nomes.push("ca-certificates".to_string());
    }
    preparar(sistema, gerenciador, &nomes, &mut false)?;
    instalar(sistema, gerenciador, &nomes)
}

/// Instala os pacotes, já preparados por [`preparar`], e confere que cada
/// nome ficou instalado.
fn instalar(
    sistema: &mut dyn Sistema,
    gerenciador: Gerenciador,
    nomes: &[String],
) -> Result<(), ErroDoExecutor> {
    let (argv, ambiente): (&[&str], &[(&str, &str)]) = match gerenciador {
        // Sem os pacotes recomendados (D-051): o rolê instala o que a
        // revisão mostra, e não os extras que a distro sugere. O pacman não
        // instala as dependências opcionais por conta própria.
        Gerenciador::Apt => (
            &["apt-get", "install", "-y", "--no-install-recommends"],
            AMBIENTE_DO_APT,
        ),
        Gerenciador::Dnf => (
            &["dnf", "install", "-y", "--setopt=install_weak_deps=False"],
            &[],
        ),
        // Sem -Sy (D-053): sincronizar sem atualizar tudo quebra o Arch, e
        // o -Syu mudaria o sistema inteiro, que o desfazer não volta. Se a
        // base está velha e o download falha, o erro pede o -Syu à pessoa.
        Gerenciador::Pacman => (&["pacman", "-S", "--needed", "--noconfirm"], &[]),
    };
    let argv = com_nomes(argv, nomes);
    exigir(sistema.mudar(&argv, ambiente), &argv)?;
    for nome in nomes {
        if !instalado(sistema, gerenciador, nome)? {
            return Err(ErroDoExecutor::PacoteNaoExiste {
                nome: nome.clone(),
                gerenciador,
            });
        }
    }
    Ok(())
}

/// Confere que o gerenciador conhece um pacote com exatamente esse nome,
/// pela ficha dele ("Package: nome" no apt, "Name : nome" no dnf e no
/// pacman). Roda pelo `ensaiar`, como root e em `LC_ALL=C`, porque o dnf
/// precisa do cache do root e as chaves da ficha mudam com o idioma.
fn existe(
    sistema: &mut dyn Sistema,
    gerenciador: Gerenciador,
    nome: &str,
) -> Result<(), ErroDoExecutor> {
    let ficha: &[&str] = match gerenciador {
        Gerenciador::Apt => &["apt-cache", "show", "--no-all-versions"],
        Gerenciador::Dnf => &["dnf", "info", "--quiet"],
        Gerenciador::Pacman => &["pacman", "-Si"],
    };
    let argv = com_nomes(ficha, &[nome.to_string()]);
    let saida = sistema
        .ensaiar(&argv)
        .map_err(|causa| programa(&argv, causa))?;
    if saida.sucesso && ficha_tem_o_nome(&saida.texto, nome) {
        Ok(())
    } else {
        Err(ErroDoExecutor::PacoteNaoExiste {
            nome: nome.to_string(),
            gerenciador,
        })
    }
}

/// Diz se a ficha de um pacote tem uma linha `Package: nome` ou
/// `Name : nome` com o nome exato, e não só um nome parecido. Uma linha
/// que começa com espaço continua a descrição de algum pacote, e não conta.
fn ficha_tem_o_nome(texto: &str, nome: &str) -> bool {
    texto.lines().any(|linha| {
        linha.split_once(':').is_some_and(|(chave, valor)| {
            matches!(chave.trim_end(), "Package" | "Name") && valor.trim() == nome
        })
    })
}

fn remover(
    sistema: &mut dyn Sistema,
    gerenciador: Gerenciador,
    nomes: &[String],
) -> Result<(), ErroDoExecutor> {
    // O apt-get e o dnf removem junto, sem perguntar, quem depende dos
    // pacotes. Um ensaio antes recusa esse caso. O pacman -Rs também
    // recusaria, mas com um erro igual aos outros; o ensaio (-p só lista)
    // separa "alguém depende" de uma falha qualquer.
    let ensaio: &[&str] = match gerenciador {
        Gerenciador::Apt => &["dpkg", "--dry-run", "--remove"],
        Gerenciador::Dnf => &["rpm", "-e", "--test"],
        Gerenciador::Pacman => &["pacman", "-Rsp"],
    };
    let ensaio = com_nomes(ensaio, nomes);
    let saida = sistema
        .ensaiar(&ensaio)
        .map_err(|causa| programa(&ensaio, causa))?;
    if !saida.sucesso {
        // Só a recusa por dependência vira pendência (D-044). Uma trava do
        // dpkg ou um banco em uso é uma falha comum: o passo fica no
        // registro, e um novo desfazer tenta de novo.
        if e_recusa_por_dependencia(&saida.texto) {
            return Err(ErroDoExecutor::Dependem {
                pacotes: nomes.to_vec(),
            });
        }
        exigir(Ok(saida), &ensaio)?;
    }
    let (argv, ambiente): (&[&str], &[(&str, &str)]) = match gerenciador {
        Gerenciador::Apt => (&["apt-get", "remove", "-y"], AMBIENTE_DO_APT),
        Gerenciador::Dnf => (&["dnf", "remove", "-y"], &[]),
        // O -s leva junto as dependências que só esses pacotes usavam.
        Gerenciador::Pacman => (&["pacman", "-Rs", "--noconfirm"], &[]),
    };
    let argv = com_nomes(argv, nomes);
    exigir(sistema.mudar(&argv, ambiente), &argv)
}

/// Diz se a saída de um ensaio de remoção, em `LC_ALL=C`, é a recusa
/// porque outro pacote depende: "dependency problems" no dpkg, "is needed
/// by" no rpm, "breaks dependency" no pacman.
fn e_recusa_por_dependencia(texto: &str) -> bool {
    ["dependency problems", "is needed by", "breaks dependency"]
        .iter()
        .any(|marca| texto.contains(marca))
}

fn com_nomes(comando: &[&str], nomes: &[String]) -> Vec<String> {
    comando
        .iter()
        .map(|parte| parte.to_string())
        .chain(nomes.iter().cloned())
        .collect()
}

/// Transforma a saída de um comando que muda a máquina em erro quando ele
/// não deu certo.
fn exigir(saida: io::Result<Saida>, argv: &[String]) -> Result<(), ErroDoExecutor> {
    let saida = saida.map_err(|causa| programa(argv, causa))?;
    if saida.sucesso {
        Ok(())
    } else {
        Err(ErroDoExecutor::Comando {
            argv: argv.to_vec(),
            codigo: saida.codigo,
        })
    }
}

fn programa(argv: &[String], causa: io::Error) -> ErroDoExecutor {
    ErroDoExecutor::Programa {
        programa: argv.first().cloned().unwrap_or_default(),
        causa,
    }
}

fn descricao(passo: &Passo) -> &str {
    match passo {
        Passo::Pacotes(p) => &p.descricao,
        Passo::Arquivo(a) => &a.descricao,
        Passo::Comando(c) => &c.descricao,
    }
}

/// Só um `bora` mexe no registro por vez.
fn travar(contexto: &Contexto) -> Result<arquivos::Trava, ErroDoExecutor> {
    arquivos::criar_pasta(&contexto.registro, 0o700)?;
    arquivos::criar_pasta(&contexto.aplicacoes(), 0o700)?;
    Ok(arquivos::travar(&contexto.registro.join("trava"))?)
}

fn pasta_da(contexto: &Contexto, numero: u32) -> PathBuf {
    contexto.aplicacoes().join(format!("{numero:06}"))
}

/// Os números das aplicações no registro, em ordem crescente. Ignora o que
/// não tem nome de número.
fn numeros(contexto: &Contexto) -> Result<Vec<u32>, ErroDoExecutor> {
    let pasta = contexto.aplicacoes();
    let entradas = match std::fs::read_dir(&pasta) {
        Ok(entradas) => entradas,
        Err(erro) if erro.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(erro) => {
            return Err(ErroDoExecutor::Registro(format!(
                "não consegui listar {}: {erro}",
                pasta.display()
            )));
        }
    };
    let mut numeros: Vec<u32> = entradas
        .filter_map(|entrada| entrada.ok()?.file_name().to_str()?.parse().ok())
        .collect();
    numeros.sort_unstable();
    Ok(numeros)
}

fn proximo_numero(contexto: &Contexto) -> Result<u32, ErroDoExecutor> {
    let ultimo = numeros(contexto)?.last().copied().unwrap_or(0);
    ultimo
        .checked_add(1)
        .ok_or_else(|| ErroDoExecutor::Registro("o registro chegou ao maior número".to_string()))
}

fn salvar(pasta: &Path, registro: &Registro) -> Result<(), ErroDoExecutor> {
    let texto = serde_json::to_vec_pretty(registro)
        .map_err(|erro| ErroDoExecutor::Registro(erro.to_string()))?;
    arquivos::escrever(&pasta.join("registro.json"), &texto, 0o600, None)?;
    Ok(())
}

fn carregar(pasta: &Path) -> Result<Registro, ErroDoExecutor> {
    let caminho = pasta.join("registro.json");
    let bytes = ler_do_registro(&caminho)?;
    let registro: Registro = serde_json::from_slice(&bytes).map_err(|erro| {
        ErroDoExecutor::Registro(format!("{} está quebrado: {erro}", caminho.display()))
    })?;
    if registro.formato != FORMATO_DO_REGISTRO {
        return Err(ErroDoExecutor::Registro(format!(
            "{} é do formato {}, e este bora só conhece o {FORMATO_DO_REGISTRO}",
            caminho.display(),
            registro.formato
        )));
    }
    Ok(registro)
}

fn ler_do_registro(caminho: &Path) -> Result<Vec<u8>, ErroDoExecutor> {
    match arquivos::ler(caminho, LIMITE_DA_COPIA)? {
        Some((bytes, _)) => Ok(bytes),
        None => Err(ErroDoExecutor::Registro(format!(
            "{} sumiu",
            caminho.display()
        ))),
    }
}

fn agora() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::arquivos::testes::{Pasta, sem_processos_em_paralelo};
    use std::collections::BTreeSet;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    /// Um sistema falso: pacotes num conjunto, e comandos `liga X`,
    /// `confere X` e `desliga X` que mexem noutro. Anota cada mudança.
    #[derive(Default)]
    struct Falso {
        pacotes: BTreeSet<String>,
        ligados: BTreeSet<String>,
        /// Programas, ou programa e subcomando ("apt-get install"), que
        /// terminam com erro.
        quebrados: BTreeSet<String>,
        /// Pacotes de que outro pacote depende: o ensaio de remoção falha.
        presos: BTreeSet<String>,
        /// Nomes que o gerenciador não conhece.
        inexistentes: BTreeSet<String>,
        /// Nomes que o install aceita sem instalar, como um nome que o
        /// apt-get leu como expressão regular.
        fantasmas: BTreeSet<String>,
        mudancas: Vec<String>,
    }

    impl Sistema for Falso {
        fn consultar(&mut self, argv: &[String]) -> io::Result<Saida> {
            let ultimo = argv.last().cloned().unwrap_or_default();
            let (sucesso, texto) = match argv[0].as_str() {
                "dpkg-query" => {
                    let tem = self.pacotes.contains(&ultimo);
                    (tem, if tem { "installed" } else { "" }.to_string())
                }
                "confere" => (self.ligados.contains(&ultimo), String::new()),
                outro => panic!("consulta inesperada: {outro}"),
            };
            Ok(Saida {
                sucesso,
                codigo: Some(if sucesso { 0 } else { 1 }),
                texto,
            })
        }

        fn mudar(&mut self, argv: &[String], ambiente: &[(&str, &str)]) -> io::Result<Saida> {
            self.mudancas.push(argv.join(" "));
            let subcomando = argv[..2.min(argv.len())].join(" ");
            if self.quebrados.contains(&argv[0]) || self.quebrados.contains(&subcomando) {
                return Ok(Saida {
                    sucesso: false,
                    codigo: Some(3),
                    texto: String::new(),
                });
            }
            match (argv[0].as_str(), argv.get(1).map(String::as_str)) {
                ("apt-get", Some("update")) => {}
                ("apt-get", Some("install")) => {
                    assert_eq!(ambiente, AMBIENTE_DO_APT);
                    let fantasmas = &self.fantasmas;
                    self.pacotes.extend(
                        argv[3..]
                            .iter()
                            .filter(|nome| !nome.starts_with('-') && !fantasmas.contains(*nome))
                            .cloned(),
                    );
                }
                ("apt-get", Some("remove")) => {
                    for nome in &argv[3..] {
                        self.pacotes.remove(nome);
                    }
                }
                ("liga", Some(x)) => {
                    self.ligados.insert(x.to_string());
                }
                ("desliga", Some(x)) => {
                    self.ligados.remove(x);
                }
                _ => return Err(io::Error::new(io::ErrorKind::NotFound, "não existe")),
            }
            Ok(Saida {
                sucesso: true,
                codigo: Some(0),
                texto: String::new(),
            })
        }

        /// O `dpkg --dry-run --remove`: recusa com o texto do dpkg quando um
        /// pacote está preso, e com o de uma trava quando o dpkg está
        /// entre os quebrados.
        fn ensaiar(&mut self, argv: &[String]) -> io::Result<Saida> {
            if argv[..2] == ["apt-cache", "show"] {
                let nome = &argv[3];
                let existe = !self.inexistentes.contains(nome);
                return Ok(Saida {
                    sucesso: existe,
                    codigo: Some(if existe { 0 } else { 100 }),
                    texto: if existe {
                        format!("Package: {nome}\nVersion: 1.0\n")
                    } else {
                        "E: No packages found\n".to_string()
                    },
                });
            }
            self.mudancas.push(argv.join(" "));
            assert_eq!(&argv[..3], ["dpkg", "--dry-run", "--remove"]);
            let texto = if self.quebrados.contains("dpkg") {
                "dpkg: error: dpkg frontend lock was locked by another process\n".to_string()
            } else if argv[3..].iter().any(|nome| self.presos.contains(nome)) {
                "dpkg: dependency problems prevent removal of vim:\n".to_string()
            } else {
                String::new()
            };
            Ok(Saida {
                sucesso: texto.is_empty(),
                codigo: Some(if texto.is_empty() { 0 } else { 1 }),
                texto,
            })
        }
    }

    const ROLE: &str = r#"
formato = 1
id = "teste"
nome = "Teste"
resumo = "Rolê dos testes do executor"
descricao = "Instala, escreve e liga."
distros = [{ id = "ubuntu" }]
requisitos = { arquiteturas = ["x86_64"] }

[[passos]]
tipo = "pacotes"
descricao = "Instala o editor e o git"
apt = ["vim", "git"]

[[passos]]
tipo = "arquivo"
descricao = "Configura o editor"
caminho = "~/.config/editor/config"
conteudo = "novo\n"
modo = 0o600

[[passos]]
tipo = "arquivo"
descricao = "Troca um arquivo que já existe"
caminho = "~/.perfil"
conteudo = "perfil do rolê\n"

[[passos]]
tipo = "comando"
descricao = "Liga o serviço"
aplicar = ["liga", "servico"]
conferir = ["confere", "servico"]
desfazer = ["desliga", "servico"]
"#;

    fn role() -> Role {
        role::interpretar(ROLE).expect("o rolê dos testes é válido")
    }

    /// Uma máquina limpa numa pasta temporária: a pasta pessoal com um
    /// `.perfil` que já existia, e o git já instalado.
    fn maquina(nome: &str) -> (Pasta, Contexto, Falso) {
        // Os testes daqui aplicam e desfazem, e pegam a trava de novo.
        let pasta = Pasta::na_vez(nome);
        let casa = pasta.0.join("casa");
        std::fs::create_dir(&casa).unwrap();
        std::fs::write(casa.join(".perfil"), "perfil antigo\n").unwrap();
        std::fs::set_permissions(casa.join(".perfil"), std::fs::Permissions::from_mode(0o640))
            .unwrap();
        let eu = std::fs::metadata(&casa).unwrap();
        let contexto = Contexto {
            gerenciador: Some(Gerenciador::Apt),
            pasta_pessoal: casa,
            dono_pessoal: Dono {
                uid: eu.uid(),
                gid: eu.gid(),
            },
            registro: pasta.0.join("registro"),
        };
        let sistema = Falso {
            pacotes: BTreeSet::from(["git".to_string()]),
            ..Falso::default()
        };
        (pasta, contexto, sistema)
    }

    fn calado() -> impl FnMut(Evento) {
        |_| {}
    }

    #[test]
    fn f012_aplicar_faz_cada_passo_e_grava_o_registro() {
        let (_pasta, contexto, mut sistema) = maquina("executor-aplicar");
        let mut eventos = Vec::new();
        let numero = aplicar(&role(), &contexto, &mut sistema, &mut |e| eventos.push(e)).unwrap();
        assert_eq!(numero, 1);
        assert_eq!(eventos.len(), 4);

        // Só o pacote que faltava foi instalado.
        assert_eq!(
            sistema.mudancas,
            [
                "apt-get update",
                "apt-get install -y --no-install-recommends vim",
                "liga servico"
            ]
        );
        let config = contexto.pasta_pessoal.join(".config/editor/config");
        assert_eq!(std::fs::read_to_string(&config).unwrap(), "novo\n");
        assert_eq!(
            std::fs::metadata(&config).unwrap().permissions().mode() & 0o777,
            0o600
        );
        // O arquivo que já existia mantém o dono, e o modo vem do rolê.
        let perfil = contexto.pasta_pessoal.join(".perfil");
        assert_eq!(
            std::fs::read_to_string(&perfil).unwrap(),
            "perfil do rolê\n"
        );

        let (n, registro) = pendente(&contexto).unwrap().unwrap();
        assert_eq!(n, 1);
        assert_eq!(registro.estado, Estado::Aplicado);
        assert_eq!(registro.role_id, "teste");
        assert_eq!(
            registro.passos[0],
            Feito::Pacotes {
                gerenciador: Gerenciador::Apt,
                instalados: vec!["vim".to_string()],
            }
        );
        let modo_do_registro = std::fs::metadata(&contexto.registro)
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(modo_do_registro & 0o777, 0o700);
    }

    #[test]
    fn f013_conferir_mostra_o_resultado_de_cada_passo() {
        let (_pasta, contexto, mut sistema) = maquina("executor-conferir");
        let antes = conferir(&role(), &contexto, &mut sistema);
        assert_eq!(antes.iter().filter(|c| c.certo).count(), 0);
        assert_eq!(antes[0].detalhe.as_deref(), Some("faltam os pacotes vim"));
        assert!(
            antes[2]
                .detalhe
                .as_deref()
                .unwrap()
                .ends_with(".perfil tem outro conteúdo")
        );

        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        let depois = conferir(&role(), &contexto, &mut sistema);
        assert!(depois.iter().all(|c| c.certo), "{depois:#?}");

        // Uma permissão trocada depois também aparece.
        let config = contexto.pasta_pessoal.join(".config/editor/config");
        std::fs::set_permissions(&config, std::fs::Permissions::from_mode(0o644)).unwrap();
        let mudada = conferir(&role(), &contexto, &mut sistema);
        assert!(
            mudada[1]
                .detalhe
                .as_deref()
                .unwrap()
                .contains("0o644, e o rolê pede 0o600")
        );
    }

    #[test]
    fn f014_desfazer_volta_a_maquina_ao_que_era() {
        let (_pasta, contexto, mut sistema) = maquina("executor-desfazer");
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        let (_, registro) = pendente(&contexto).unwrap().unwrap();
        assert_eq!(
            planejar_desfazer(&registro),
            [
                "roda como root \"desliga servico\"".to_string(),
                format!(
                    "devolve o {} que existia antes",
                    contexto.pasta_pessoal.join(".perfil").display()
                ),
                format!(
                    "apaga {}",
                    contexto
                        .pasta_pessoal
                        .join(".config/editor/config")
                        .display()
                ),
                "remove com o apt os pacotes vim".to_string(),
            ]
        );
        sistema.mudancas.clear();

        let desfeito = desfazer(&contexto, None, &mut sistema, &mut calado())
            .unwrap()
            .unwrap();
        assert_eq!(desfeito.falhas, Vec::<String>::new());
        assert_eq!(
            sistema.mudancas,
            [
                "desliga servico",
                "dpkg --dry-run --remove vim",
                "apt-get remove -y vim"
            ]
        );
        // O git já estava antes e continua.
        assert_eq!(sistema.pacotes, BTreeSet::from(["git".to_string()]));
        assert!(sistema.ligados.is_empty());
        let perfil = contexto.pasta_pessoal.join(".perfil");
        assert_eq!(std::fs::read_to_string(&perfil).unwrap(), "perfil antigo\n");
        assert_eq!(
            std::fs::metadata(&perfil).unwrap().permissions().mode() & 0o777,
            0o640
        );
        assert!(
            !contexto
                .pasta_pessoal
                .join(".config/editor/config")
                .exists()
        );

        // Desfeita, a aplicação sai da fila.
        assert_eq!(pendente(&contexto).unwrap(), None);
        assert_eq!(
            desfazer(&contexto, None, &mut sistema, &mut calado()).unwrap(),
            None
        );
    }

    #[test]
    fn f014_arquivo_mudado_depois_do_role_fica_e_avisa() {
        let (_pasta, contexto, mut sistema) = maquina("executor-mudado");
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        let config = contexto.pasta_pessoal.join(".config/editor/config");
        std::fs::write(&config, "editado à mão\n").unwrap();

        let mut avisos = Vec::new();
        let desfeito = desfazer(&contexto, None, &mut sistema, &mut |e| {
            if let Evento::Aviso(texto) = e {
                avisos.push(texto);
            }
        })
        .unwrap()
        .unwrap();
        assert!(desfeito.falhas.is_empty());
        assert_eq!(std::fs::read_to_string(&config).unwrap(), "editado à mão\n");
        assert_eq!(avisos.len(), 1);
        assert!(avisos[0].contains("mudou depois do rolê"));
    }

    #[test]
    fn f012_passo_que_falha_para_e_o_desfazer_volta_o_que_foi_feito() {
        let (_pasta, contexto, mut sistema) = maquina("executor-falha");
        sistema.quebrados.insert("liga".to_string());
        let erro = aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap_err();
        assert!(
            erro.to_string()
                .contains("\"liga servico\" terminou com o código 3"),
            "{erro}"
        );
        let (_, registro) = pendente(&contexto).unwrap().unwrap();
        assert_eq!(registro.estado, Estado::Interrompido);
        assert_eq!(registro.passos.len(), 4);

        sistema.quebrados.clear();
        let desfeito = desfazer(&contexto, None, &mut sistema, &mut calado())
            .unwrap()
            .unwrap();
        assert!(desfeito.falhas.is_empty());
        assert!(!sistema.pacotes.contains("vim"));
        assert_eq!(
            std::fs::read_to_string(contexto.pasta_pessoal.join(".perfil")).unwrap(),
            "perfil antigo\n"
        );
    }

    #[test]
    fn f014_passo_que_nao_desfaz_fica_no_registro_para_tentar_de_novo() {
        let (_pasta, contexto, mut sistema) = maquina("executor-desfazer-falha");
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        sistema.quebrados.insert("desliga".to_string());
        let desfeito = desfazer(&contexto, None, &mut sistema, &mut calado())
            .unwrap()
            .unwrap();
        assert_eq!(desfeito.falhas.len(), 1);
        assert!(desfeito.falhas[0].starts_with("passo 4:"));
        // Os outros passos foram desfeitos mesmo assim.
        assert!(!sistema.pacotes.contains("vim"));

        let (_, registro) = pendente(&contexto).unwrap().unwrap();
        assert_eq!(registro.estado, Estado::Interrompido);
        assert_eq!(registro.passos.len(), 1);
        // A segunda tentativa fala do mesmo passo 4 do rolê, e não do
        // primeiro dos que sobraram (B-011).
        let desfeito = desfazer(&contexto, None, &mut sistema, &mut calado())
            .unwrap()
            .unwrap();
        assert_eq!(desfeito.falhas.len(), 1);
        assert!(
            desfeito.falhas[0].starts_with("passo 4:"),
            "{:?}",
            desfeito.falhas
        );
        sistema.quebrados.clear();
        let desfeito = desfazer(&contexto, None, &mut sistema, &mut calado())
            .unwrap()
            .unwrap();
        assert!(desfeito.falhas.is_empty());
        assert!(sistema.ligados.is_empty());
    }

    #[test]
    fn f012_pacote_que_nao_existe_com_o_nome_exato_e_recusado_antes_de_instalar() {
        // "vi.m" não existe, e o apt-get o leria como expressão regular,
        // instalando o que a revisão não mostrou (S-011).
        let (_pasta, contexto, mut sistema) = maquina("executor-pacote-inexistente");
        sistema.inexistentes.insert("vim".to_string());
        let erro = aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap_err();
        assert!(
            matches!(erro, ErroDoExecutor::PacoteNaoExiste { .. }),
            "{erro}"
        );
        assert!(
            !sistema
                .mudancas
                .iter()
                .any(|m| m.starts_with("apt-get install")),
            "{:?}",
            sistema.mudancas
        );
        // Nada mudou: a aplicação não fica pendente para o desfazer.
        assert!(pendente(&contexto).unwrap().is_none());
    }

    #[test]
    fn b014_o_registro_guarda_o_desktop_escolhido() {
        let (_pasta, contexto, mut sistema) = maquina("executor-desktop");
        let com_desktop = format!(
            "{ROLE}\n[[passos]]\ntipo = \"pacotes\"\ndescricao = \"Só no GNOME\"\napt = [\"papers\"]\nquando = {{ desktop = [\"gnome\"] }}\n"
        );
        let gnome = role::interpretar(&com_desktop)
            .unwrap()
            .para("ubuntu", None, Desktop::Gnome);
        aplicar(&gnome, &contexto, &mut sistema, &mut calado()).unwrap();
        let (_, registro) = pendente(&contexto).unwrap().unwrap();
        assert_eq!(registro.desktop, Some(Desktop::Gnome));
        // Um rolê que não depende do desktop não grava nenhum.
        desfazer(&contexto, None, &mut sistema, &mut calado()).unwrap();
        let sem = role().para("ubuntu", None, Desktop::Gnome);
        assert_eq!(sem.desktop(), None);
        aplicar(&sem, &contexto, &mut sistema, &mut calado()).unwrap();
        assert_eq!(pendente(&contexto).unwrap().unwrap().1.desktop, None);
    }

    #[test]
    fn d045_instala_o_curl_com_os_certificados_e_recusa_um_nome_que_nao_existe() {
        let mut sistema = Falso::default();
        instalar_o_curl(&mut sistema, Gerenciador::Apt).unwrap();
        assert!(sistema.pacotes.contains("curl"));
        // Sem os certificados, o curl do apt não baixa nada por HTTPS.
        assert!(sistema.pacotes.contains("ca-certificates"));
        assert!(
            sistema
                .mudancas
                .iter()
                .any(|m| m.starts_with("apt-get install") && m.contains(" curl")),
            "{:?}",
            sistema.mudancas
        );
        let mut sem = Falso::default();
        sem.inexistentes.insert("curl".to_string());
        let erro = instalar_o_curl(&mut sem, Gerenciador::Apt).unwrap_err();
        assert!(
            matches!(erro, ErroDoExecutor::PacoteNaoExiste { .. }),
            "{erro}"
        );
        assert!(
            !sem.mudancas
                .iter()
                .any(|m| m.starts_with("apt-get install"))
        );
    }

    #[test]
    fn f012_pacote_que_nao_ficou_instalado_falha_o_passo() {
        let (_pasta, contexto, mut sistema) = maquina("executor-pacote-fantasma");
        sistema.fantasmas.insert("vim".to_string());
        let erro = aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap_err();
        assert!(
            matches!(erro, ErroDoExecutor::PacoteNaoExiste { .. }),
            "{erro}"
        );
        let (_, registro) = pendente(&contexto).unwrap().unwrap();
        assert_eq!(registro.estado, Estado::Interrompido);
    }

    #[test]
    fn f012_a_ficha_precisa_do_nome_exato() {
        assert!(ficha_tem_o_nome("Package: vim\nVersion: 2\n", "vim"));
        assert!(ficha_tem_o_nome("Name            : vim\n", "vim"));
        assert!(!ficha_tem_o_nome("Package: vim-tiny\n", "vim"));
        assert!(!ficha_tem_o_nome("Package: vim\n", "vi.m"));
        assert!(!ficha_tem_o_nome("Description: Name: vim\n", "vim"));
        assert!(!ficha_tem_o_nome("Package: outro\n Name: vim\n", "vim"));
        assert!(!ficha_tem_o_nome("", "vim"));
    }

    #[test]
    fn f012_arquivo_com_setuid_nao_e_trocado() {
        // O desfazer não devolveria o setuid, e um rolê não troca um
        // programa assim (B-011): o passo falha antes de mexer no arquivo.
        let (_pasta, contexto, mut sistema) = maquina("executor-setuid");
        let perfil = contexto.pasta_pessoal.join(".perfil");
        std::fs::set_permissions(&perfil, std::fs::Permissions::from_mode(0o4750)).unwrap();
        let erro = aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap_err();
        assert!(matches!(erro, ErroDoExecutor::BitsEspeciais(_)), "{erro}");
        assert_eq!(std::fs::read_to_string(&perfil).unwrap(), "perfil antigo\n");
        let modo = std::fs::metadata(&perfil).unwrap().permissions().mode();
        assert_eq!(modo & 0o7777, 0o4750);
        // O que veio antes do passo continua desfazível.
        let (_, registro) = pendente(&contexto).unwrap().unwrap();
        assert_eq!(registro.passos.len(), 2);
    }

    #[test]
    fn f014_arquivo_trocado_por_link_depois_do_role_nao_trava_o_desfazer() {
        // Quem guarda a configuração num repositório e põe um link no
        // lugar (como o GNU stow faz) não pode travar o desfazer para
        // sempre: o arquivo mudou depois do rolê e fica como está.
        let (pasta, contexto, mut sistema) = maquina("executor-desfazer-link");
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        let config = contexto.pasta_pessoal.join(".config/editor/config");
        let guardado = pasta.0.join("dotfiles-config");
        std::fs::rename(&config, &guardado).unwrap();
        std::os::unix::fs::symlink(&guardado, &config).unwrap();
        let mut avisos = Vec::new();
        let desfeito = desfazer(&contexto, None, &mut sistema, &mut |e| {
            if let Evento::Aviso(aviso) = e {
                avisos.push(aviso);
            }
        })
        .unwrap()
        .unwrap();
        assert!(desfeito.falhas.is_empty(), "{:?}", desfeito.falhas);
        assert_eq!(avisos.len(), 1);
        assert!(avisos[0].contains("mudou depois do rolê"));
        assert!(std::fs::symlink_metadata(&config).unwrap().is_symlink());
        assert!(pendente(&contexto).unwrap().is_none());
    }

    #[test]
    fn f012_desfazer_depois_de_cair_no_primeiro_passo_nao_remove_nada() {
        // O passo dos pacotes é gravado antes do apt-get install; se ele
        // falha, o desfazer não pode remover o que nunca foi instalado.
        let (_pasta, contexto, mut sistema) = maquina("executor-queda-pacotes");
        sistema.quebrados.insert("apt-get install".to_string());
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap_err();
        sistema.quebrados.clear();
        sistema.mudancas.clear();
        let desfeito = desfazer(&contexto, None, &mut sistema, &mut calado())
            .unwrap()
            .unwrap();
        assert!(desfeito.falhas.is_empty());
        assert!(sistema.mudancas.is_empty(), "{:?}", sistema.mudancas);
        assert!(sistema.pacotes.contains("git"));
    }

    #[test]
    fn f012_arquivo_que_ja_voltou_ao_que_era_nao_gera_aviso() {
        // Os dois casos de quem caiu entre gravar o registro e escrever: o
        // arquivo novo nunca foi criado, e o antigo ainda tem o original.
        let (_pasta, contexto, mut sistema) = maquina("executor-queda-arquivos");
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        std::fs::remove_file(contexto.pasta_pessoal.join(".config/editor/config")).unwrap();
        std::fs::write(contexto.pasta_pessoal.join(".perfil"), "perfil antigo\n").unwrap();
        let mut avisos = Vec::new();
        let desfeito = desfazer(&contexto, None, &mut sistema, &mut |e| {
            if let Evento::Aviso(aviso) = e {
                avisos.push(aviso);
            }
        })
        .unwrap()
        .unwrap();
        assert!(desfeito.falhas.is_empty());
        assert!(avisos.is_empty(), "{avisos:?}");
    }

    #[test]
    fn f012_so_manda_desfazer_quando_a_aplicacao_ficou_pela_metade() {
        let (_pasta, contexto, mut sistema) = maquina("executor-pela-metade");
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        assert!(!ficou_pela_metade(&contexto, "teste"));
        // Outro bora com a trava: nada foi gravado, e a aplicação
        // pendente é a anterior, que deu certo. A vez dos processos já está
        // com a pasta da máquina.
        let trava = travar(&contexto).unwrap();
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap_err();
        drop(trava);
        assert!(!ficou_pela_metade(&contexto, "teste"));
        sistema.quebrados.insert("liga".to_string());
        let erro = aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap_err();
        assert!(matches!(erro, ErroDoExecutor::Comando { .. }), "{erro:?}");
        assert!(ficou_pela_metade(&contexto, "teste"));
        assert!(!ficou_pela_metade(&contexto, "outro"));
    }

    #[test]
    fn f012_apt_get_update_roda_uma_vez_por_aplicacao() {
        let (_pasta, contexto, mut sistema) = maquina("executor-update");
        let dois_passos = ROLE.replacen(
            "[[passos]]",
            "[[passos]]\ntipo = \"pacotes\"\ndescricao = \"Instala o tmux\"\napt = [\"tmux\"]\n\n[[passos]]",
            1,
        );
        let role = role::interpretar(&dois_passos).unwrap();
        aplicar(&role, &contexto, &mut sistema, &mut calado()).unwrap();
        let updates = sistema
            .mudancas
            .iter()
            .filter(|m| *m == "apt-get update")
            .count();
        assert_eq!(updates, 1, "{:?}", sistema.mudancas);
    }

    #[test]
    fn f014_pacote_de_que_outro_depende_fica_com_aviso_e_pendencia() {
        // D-044: um pacote do qual outro passou a depender fica instalado,
        // com um aviso, e a pendência fica no registro; o desfazer não
        // trava por causa dele.
        let (_pasta, contexto, mut sistema) = maquina("executor-dependem");
        let numero = aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        sistema.presos.insert("vim".to_string());
        let mut avisos = Vec::new();
        let desfeito = desfazer(&contexto, None, &mut sistema, &mut |e| {
            if let Evento::Aviso(aviso) = e {
                avisos.push(aviso);
            }
        })
        .unwrap()
        .unwrap();
        assert!(desfeito.falhas.is_empty(), "{:?}", desfeito.falhas);
        assert_eq!(desfeito.pendencias.len(), 1);
        assert!(desfeito.pendencias[0].contains("vim"));
        assert!(avisos.iter().any(|a| a.contains("vim")), "{avisos:?}");
        assert!(sistema.pacotes.contains("vim"));
        assert!(
            !sistema
                .mudancas
                .iter()
                .any(|m| m.starts_with("apt-get remove"))
        );
        assert!(pendente(&contexto).unwrap().is_none());
        let registro = carregar(&pasta_da(&contexto, numero)).unwrap();
        assert_eq!(registro.estado, Estado::Desfeito);
        assert_eq!(registro.pendencias, desfeito.pendencias);
    }

    #[test]
    fn f014_ensaio_que_falha_por_outro_motivo_deixa_o_passo_no_registro() {
        // Uma trava do dpkg ou um banco do rpm em uso não é "alguém
        // depende": o passo fica no registro para tentar de novo, sem
        // pendência com motivo falso.
        let (_pasta, contexto, mut sistema) = maquina("executor-ensaio-quebrado");
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        sistema.quebrados.insert("dpkg".to_string());
        let desfeito = desfazer(&contexto, None, &mut sistema, &mut calado())
            .unwrap()
            .unwrap();
        assert_eq!(desfeito.falhas.len(), 1, "{:?}", desfeito.falhas);
        assert!(desfeito.pendencias.is_empty(), "{:?}", desfeito.pendencias);
        assert!(sistema.pacotes.contains("vim"));
        let (_, registro) = pendente(&contexto).unwrap().unwrap();
        assert_eq!(registro.estado, Estado::Interrompido);
    }

    #[test]
    fn f014_so_a_recusa_por_dependencia_vira_pendencia() {
        assert!(e_recusa_por_dependencia(
            "dpkg: dependency problems prevent removal of vim:"
        ));
        assert!(e_recusa_por_dependencia(
            "error: Failed dependencies:\n\tvim is needed by (installed) foo"
        ));
        assert!(e_recusa_por_dependencia(
            ":: removing vim breaks dependency 'vim' required by foo"
        ));
        assert!(!e_recusa_por_dependencia(
            "dpkg: error: dpkg frontend lock was locked by another process"
        ));
        assert!(!e_recusa_por_dependencia(""));
    }

    #[test]
    fn f014_desfazer_comeca_pela_aplicacao_mais_recente() {
        let (_pasta, contexto, mut sistema) = maquina("executor-pilha");
        assert_eq!(
            aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap(),
            1
        );
        assert_eq!(
            aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap(),
            2
        );
        assert_eq!(
            desfazer(&contexto, None, &mut sistema, &mut calado())
                .unwrap()
                .unwrap()
                .numero,
            2
        );
        // A segunda aplicação achou tudo pronto e não instalou nada; a
        // primeira é que remove o vim.
        assert!(sistema.pacotes.contains("vim"));
        assert_eq!(
            desfazer(&contexto, None, &mut sistema, &mut calado())
                .unwrap()
                .unwrap()
                .numero,
            1
        );
        assert!(!sistema.pacotes.contains("vim"));
        assert_eq!(
            std::fs::read_to_string(contexto.pasta_pessoal.join(".perfil")).unwrap(),
            "perfil antigo\n"
        );
    }

    #[test]
    fn f015_link_na_pasta_pessoal_para_o_role_antes_de_escrever_fora() {
        let (pasta, contexto, mut sistema) = maquina("executor-link");
        let fora = pasta.0.join("fora");
        std::fs::create_dir(&fora).unwrap();
        std::os::unix::fs::symlink(&fora, contexto.pasta_pessoal.join(".config")).unwrap();
        let erro = aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap_err();
        assert!(
            matches!(
                erro,
                ErroDoExecutor::Arquivo(ErroDeArquivo::LinkSimbolico(_))
            ),
            "{erro}"
        );
        assert_eq!(std::fs::read_dir(&fora).unwrap().count(), 0);
    }

    #[test]
    fn f016_o_plano_diz_o_que_cada_passo_vai_mudar() {
        let (_pasta, contexto, _) = maquina("executor-plano");
        let plano = planejar(&role(), &contexto);
        assert_eq!(
            plano[0],
            "1. Instala o editor e o git: instala com o apt os pacotes vim, git"
        );
        assert!(plano[1].contains(".config/editor/config (permissões 0o600)"));
        assert_eq!(
            plano[3],
            "4. Liga o serviço: roda como root \"liga servico\""
        );
        let sem_apt = Contexto {
            gerenciador: Some(Gerenciador::Dnf),
            ..contexto
        };
        assert!(planejar(&role(), &sem_apt)[0].ends_with("sem pacotes para esta distro"));
    }

    #[test]
    fn f012_falha_antes_de_mudar_nada_nao_toma_a_vez_no_desfazer() {
        let (_pasta, contexto, mut sistema) = maquina("executor-sem-mudanca");
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        // Sem gerenciador, o primeiro passo falha antes de mudar algo.
        let sem_apt = Contexto {
            gerenciador: None,
            ..contexto.clone()
        };
        assert!(matches!(
            aplicar(&role(), &sem_apt, &mut sistema, &mut calado()),
            Err(ErroDoExecutor::SemGerenciador { passo: 1 })
        ));
        assert_eq!(pendente(&contexto).unwrap().unwrap().0, 1);
    }

    #[test]
    fn f012_pasta_pessoal_na_raiz_nao_da_o_sistema_a_pessoa() {
        let contexto = Contexto {
            gerenciador: None,
            pasta_pessoal: PathBuf::from("/"),
            dono_pessoal: Dono {
                uid: 1000,
                gid: 1000,
            },
            registro: PathBuf::from("/nao-usado"),
        };
        assert_eq!(contexto.dono_de(Path::new("/etc/x")), None);
    }

    #[test]
    fn f014_desfazer_recusa_quando_a_aplicacao_nao_e_a_revisada() {
        let (_pasta, contexto, mut sistema) = maquina("executor-revisada");
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        let erro = desfazer(&contexto, Some(1), &mut sistema, &mut calado()).unwrap_err();
        assert!(erro.to_string().contains("mudou para a 2"), "{erro}");
        assert_eq!(pendente(&contexto).unwrap().unwrap().0, 2);
        assert_eq!(
            desfazer(&contexto, Some(2), &mut sistema, &mut calado())
                .unwrap()
                .unwrap()
                .numero,
            2
        );
    }

    #[test]
    fn f014_pasta_sem_registro_nao_trava_o_desfazer() {
        let (_pasta, contexto, mut sistema) = maquina("executor-pasta-vazia");
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        std::fs::create_dir(contexto.aplicacoes().join("000002")).unwrap();
        assert_eq!(pendente(&contexto).unwrap().unwrap().0, 1);
    }

    #[test]
    fn f013_o_sistema_real_consulta_na_conta_pedida() {
        // Sem root só dá para pedir a própria conta; o teste confere que a
        // troca roda e chega ao programa (F-013 AC-10).
        let _vez = sem_processos_em_paralelo();
        let eu = std::fs::metadata("/proc/self").unwrap();
        let mut sistema = SistemaReal {
            consultar_como: Some(Conta {
                dono: Dono {
                    uid: eu.uid(),
                    gid: eu.gid(),
                },
                casa: PathBuf::from("/caminho/da/pessoa"),
            }),
        };
        let argv = ["sh", "-c", "echo $HOME"].map(String::from);
        assert_eq!(
            sistema.consultar(&argv).unwrap().texto.trim(),
            "/caminho/da/pessoa"
        );
        let argv = ["id", "-u"].map(String::from);
        let saida = sistema.consultar(&argv).unwrap();
        assert!(saida.sucesso);
        assert_eq!(saida.texto.trim(), eu.uid().to_string());
        let argv = ["id", "-g"].map(String::from);
        assert_eq!(
            sistema.consultar(&argv).unwrap().texto.trim(),
            eu.gid().to_string()
        );
    }

    #[test]
    fn s013_a_consulta_na_conta_pedida_roda_noutra_sessao() {
        // Sem sessão própria, o comando de conferir guardaria o terminal do
        // bora root e poderia empurrar teclas nele (S-013).
        let _vez = sem_processos_em_paralelo();
        let eu = std::fs::metadata("/proc/self").unwrap();
        let mut sistema = SistemaReal {
            consultar_como: Some(Conta {
                dono: Dono {
                    uid: eu.uid(),
                    gid: eu.gid(),
                },
                casa: PathBuf::from("/"),
            }),
        };
        let argv = ["sh", "-c", "cut -d' ' -f6 /proc/$$/stat"].map(String::from);
        let sessao_do_filho = sistema.consultar(&argv).unwrap().texto.trim().to_owned();
        let minha = std::fs::read_to_string("/proc/self/stat").unwrap();
        let minha = minha
            .rsplit(')')
            .next()
            .unwrap()
            .split_whitespace()
            .nth(3)
            .unwrap();
        assert_ne!(sessao_do_filho, minha);
        let erro = sistema
            .consultar(&["nao-existe-este-programa".to_owned()])
            .unwrap_err();
        assert_eq!(erro.kind(), io::ErrorKind::NotFound);
    }

    /// Um sistema que só anota os comandos e responde que deu certo.
    #[derive(Default)]
    struct Gravador(Vec<String>);

    impl Sistema for Gravador {
        fn consultar(&mut self, argv: &[String]) -> io::Result<Saida> {
            self.0.push(argv.join(" "));
            Ok(Saida {
                sucesso: true,
                codigo: Some(0),
                texto: "installed\n".to_string(),
            })
        }

        fn mudar(&mut self, argv: &[String], _: &[(&str, &str)]) -> io::Result<Saida> {
            self.consultar(argv)
        }

        /// Anota o ensaio e responde com uma ficha que tem o último nome,
        /// no jeito do apt e no do dnf e do pacman.
        fn ensaiar(&mut self, argv: &[String]) -> io::Result<Saida> {
            self.0.push(argv.join(" "));
            let nome = argv.last().cloned().unwrap_or_default();
            Ok(Saida {
                sucesso: true,
                codigo: Some(0),
                texto: format!("Package: {nome}\nName            : {nome}\n"),
            })
        }
    }

    /// Responde ao dpkg-query sempre com o mesmo texto.
    struct Dpkg(&'static str);

    impl Sistema for Dpkg {
        fn consultar(&mut self, _: &[String]) -> io::Result<Saida> {
            Ok(Saida {
                sucesso: true,
                codigo: Some(0),
                texto: self.0.to_string(),
            })
        }

        fn mudar(&mut self, argv: &[String], _: &[(&str, &str)]) -> io::Result<Saida> {
            self.consultar(argv)
        }

        fn ensaiar(&mut self, argv: &[String]) -> io::Result<Saida> {
            self.consultar(argv)
        }
    }

    #[test]
    fn f012_pacote_multiarquitetura_instalado_conta_como_instalado() {
        // Um pacote Multi-Arch: same em amd64 e i386 dá uma linha por
        // arquitetura. Tomá-lo por não instalado faria o desfazer
        // remover o que a pessoa já tinha.
        for (texto, esperado) in [
            ("installed\n", true),
            ("installed\ninstalled\n", true),
            ("config-files\ninstalled\n", true),
            ("config-files\n", false),
            ("", false),
        ] {
            let resposta =
                instalado(&mut Dpkg(texto), Gerenciador::Apt, "libgl1-mesa-dri").unwrap();
            assert_eq!(resposta, esperado, "{texto:?}");
        }
    }

    #[test]
    fn f012_os_comandos_de_cada_gerenciador() {
        let nomes = ["vim".to_string(), "git".to_string()];
        let esperados = [
            (
                Gerenciador::Apt,
                vec![
                    "dpkg-query -W -f=${db:Status-Status}\\n vim",
                    "apt-get update",
                    "apt-cache show --no-all-versions vim",
                    "apt-cache show --no-all-versions git",
                    "apt-get install -y --no-install-recommends vim git",
                    "dpkg-query -W -f=${db:Status-Status}\\n vim",
                    "dpkg-query -W -f=${db:Status-Status}\\n git",
                    "dpkg --dry-run --remove vim git",
                    "apt-get remove -y vim git",
                ],
            ),
            (
                Gerenciador::Dnf,
                vec![
                    "rpm -q --quiet vim",
                    "dnf info --quiet vim",
                    "dnf info --quiet git",
                    "dnf install -y --setopt=install_weak_deps=False vim git",
                    "rpm -q --quiet vim",
                    "rpm -q --quiet git",
                    "rpm -e --test vim git",
                    "dnf remove -y vim git",
                ],
            ),
            (
                Gerenciador::Pacman,
                vec![
                    "pacman -Qq vim",
                    "pacman -Si vim",
                    "pacman -Si git",
                    "pacman -S --needed --noconfirm vim git",
                    "pacman -Qq vim",
                    "pacman -Qq git",
                    "pacman -Rsp vim git",
                    "pacman -Rs --noconfirm vim git",
                ],
            ),
        ];
        for (gerenciador, esperado) in esperados {
            let mut sistema = Gravador::default();
            assert!(instalado(&mut sistema, gerenciador, "vim").unwrap());
            preparar(&mut sistema, gerenciador, &nomes, &mut false).unwrap();
            instalar(&mut sistema, gerenciador, &nomes).unwrap();
            remover(&mut sistema, gerenciador, &nomes).unwrap();
            assert_eq!(sistema.0, esperado, "{gerenciador:?}");
        }
    }

    #[test]
    fn f012_registro_quebrado_vira_erro_e_nao_panico() {
        let (_pasta, contexto, mut sistema) = maquina("executor-registro-quebrado");
        aplicar(&role(), &contexto, &mut sistema, &mut calado()).unwrap();
        let caminho = contexto.aplicacoes().join("000001/registro.json");
        std::fs::write(&caminho, "{ quebrado").unwrap();
        assert!(matches!(
            pendente(&contexto),
            Err(ErroDoExecutor::Registro(_))
        ));
        std::fs::write(&caminho, r#"{"formato": 9}"#).unwrap();
        assert!(matches!(
            pendente(&contexto),
            Err(ErroDoExecutor::Registro(_))
        ));
    }

    /// D-053: a falha do pacman -S pede o -Syu à pessoa; a dos outros
    /// gerenciadores não.
    #[test]
    fn d053_erro_do_pacman_pede_atualizar_o_sistema() {
        let erro = |argv: &[&str]| {
            ErroDoExecutor::Comando {
                argv: argv.iter().map(|a| a.to_string()).collect(),
                codigo: Some(1),
            }
            .to_string()
        };
        assert!(
            erro(&["pacman", "-S", "--needed", "--noconfirm", "vim"]).contains("sudo pacman -Syu")
        );
        assert!(!erro(&["apt-get", "install", "-y", "vim"]).contains("pacman"));
        assert!(!erro(&["pacman", "-Rs", "--noconfirm", "vim"]).contains("-Syu"));
        // O pacote que a base velha ainda não conhece pede o mesmo.
        let nao_existe = |gerenciador| {
            ErroDoExecutor::PacoteNaoExiste {
                nome: "vim".to_string(),
                gerenciador,
            }
            .to_string()
        };
        assert!(nao_existe(Gerenciador::Pacman).contains("sudo pacman -Syu"));
        assert!(!nao_existe(Gerenciador::Apt).contains("pacman"));
    }

    // F-050 AC-3: a saída do bora pode ser o prompt, e o andamento de um
    // gerenciador de pacotes não entra nela. Com as duas saídas no mesmo
    // lugar (um terminal), o teste passa sem dizer nada; no CI elas são duas.
    #[test]
    fn f050_o_andamento_dos_programas_vai_para_a_saida_de_erro() {
        let _vez = sem_processos_em_paralelo();
        let arquivo = std::env::temp_dir().join(format!("bora-saida-{}", std::process::id()));
        let pedido = format!(
            "destino=$(readlink /proc/$$/fd/1); echo \"$destino\" > '{}'",
            arquivo.display()
        );
        let mut sistema = SistemaReal {
            consultar_como: None,
        };
        let saida = sistema.mudar(&["sh".into(), "-c".into(), pedido], &[]);
        let destino = std::fs::read_to_string(&arquivo).unwrap();
        std::fs::remove_file(&arquivo).unwrap();
        assert!(saida.unwrap().sucesso);
        let erro = std::fs::read_link("/proc/self/fd/2").unwrap();
        assert_eq!(destino.trim_end(), erro.to_str().unwrap());
    }
}
