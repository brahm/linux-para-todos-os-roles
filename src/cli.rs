// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! A linha de comando do `bora`: interpreta os argumentos, chama a parte que
//! faz o trabalho e escreve o resultado. Quem chama é o `main.rs`.
//!
//! Com os `menus`, é a única parte que lê argumentos e escreve na tela
//! (fronteira 1 de `docs/architecture.md`). As outras devolvem dados, e é
//! aqui que eles viram texto para uma pessoa. Os comandos recebem um
//! [`Terminal`], para os testes trocarem o terminal por texto.

use std::fmt;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::arquivos::Dono;
use crate::executor::{self, Contexto, Evento, SistemaReal};
use crate::inventario::{self, Inventario};
use crate::menus;
use crate::role::{self, Gerenciador, Maquina, Role};

const VERSAO: &str = env!("CARGO_PKG_VERSION");
const SITE: &str = "https://brahm.github.io/linux-para-todos-os-roles/";

/// Os códigos de saída: 0 deu certo, 1 o comando falhou e 2 o pedido não
/// foi entendido, como o shell e a maioria das ferramentas usam, para um
/// script saber separar "usei errado" de "deu errado".
const FALHOU: u8 = 1;
const SAIDA_DE_USO: u8 = 2;

/// O que a pessoa pediu ao `bora`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comando {
    Ajuda,
    Versao,
    Inventario,
    /// Mostra o esquema do rolê em JSON Schema (F-018).
    Esquema,
    /// Aplica o rolê da pasta ou do manifesto (F-012). `sim` pula a
    /// confirmação.
    Aplicar {
        caminho: PathBuf,
        sim: bool,
    },
    /// Confere o rolê da pasta ou do manifesto (F-013).
    Conferir {
        caminho: PathBuf,
    },
    /// Desfaz a aplicação mais recente (F-014).
    Desfazer {
        sim: bool,
    },
    /// Abre o menu dos rolês de uma pasta (F-016).
    Menu {
        pasta: PathBuf,
    },
}

/// Um pedido que o `bora` não entendeu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDeUso {
    ComandoDesconhecido(String),
    ArgumentoSobrando {
        comando: String,
        argumento: String,
    },
    FaltaArgumento {
        comando: String,
        falta: &'static str,
    },
}

impl fmt::Display for ErroDeUso {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ComandoDesconhecido(comando) => {
                write!(f, "não conheço o comando \"{comando}\"")
            }
            Self::ArgumentoSobrando { comando, argumento } => {
                write!(f, "o comando \"{comando}\" não esperava \"{argumento}\"")
            }
            Self::FaltaArgumento { comando, falta } => {
                write!(f, "o comando \"{comando}\" precisa de {falta}")
            }
        }
    }
}

impl std::error::Error for ErroDeUso {}

/// Descobre o comando a partir dos argumentos, sem o nome do programa.
///
/// Sem argumento nenhum, o comando é a ajuda. Os comandos aceitam o nome com
/// e sem acento, e a ajuda e a versão aceitam também as opções de costume
/// (`--help`, `-h`, `--version`, `-V`). `aplicar` e `desfazer` aceitam
/// `--sim` em qualquer posição.
pub fn interpretar(args: impl IntoIterator<Item = String>) -> Result<Comando, ErroDeUso> {
    let mut args = args.into_iter();
    let Some(nome) = args.next() else {
        return Ok(Comando::Ajuda);
    };
    let mut resto: Vec<String> = args.collect();
    let aceita_sim = matches!(nome.as_str(), "aplicar" | "desfazer");
    let sim = aceita_sim && resto.iter().any(|arg| arg == "--sim");
    if aceita_sim {
        resto.retain(|arg| arg != "--sim");
    }
    let mut resto = resto.into_iter();
    let mut caminho = |falta| {
        resto
            .next()
            .map(PathBuf::from)
            .ok_or(ErroDeUso::FaltaArgumento {
                comando: nome.clone(),
                falta,
            })
    };
    let comando = match nome.as_str() {
        "ajuda" | "--help" | "-h" => Comando::Ajuda,
        "versao" | "versão" | "--version" | "-V" => Comando::Versao,
        "inventario" | "inventário" => Comando::Inventario,
        "esquema" => Comando::Esquema,
        "aplicar" => Comando::Aplicar {
            caminho: caminho("a pasta do rolê")?,
            sim,
        },
        "conferir" => Comando::Conferir {
            caminho: caminho("a pasta do rolê")?,
        },
        "desfazer" => Comando::Desfazer { sim },
        "menu" => Comando::Menu {
            pasta: caminho("a pasta com os rolês")?,
        },
        _ => return Err(ErroDeUso::ComandoDesconhecido(nome)),
    };
    match resto.next() {
        Some(argumento) => Err(ErroDeUso::ArgumentoSobrando {
            comando: nome,
            argumento,
        }),
        None => Ok(comando),
    }
}

/// A entrada, a saída e a saída de erro de um comando.
pub struct Terminal<'a> {
    pub entrada: &'a mut dyn BufRead,
    pub saida: &'a mut dyn Write,
    pub erro: &'a mut dyn Write,
}

impl Terminal<'_> {
    /// Escreve uma mensagem de erro, com o nome do programa na frente e sem
    /// nada que mande comandos ao terminal: um erro pode citar o manifesto.
    fn avisar(&mut self, mensagem: &str) {
        // Se nem a saída de erro aceita texto, não sobra onde avisar: o
        // código de saída continua dizendo que falhou.
        let _ = writeln!(self.erro, "bora: {}", menus::limpar(mensagem));
    }
}

/// Roda o `bora` com os argumentos dados no terminal de verdade e devolve o
/// código de saída: 0 quando deu certo, 1 quando o comando falhou e 2
/// quando o pedido não foi entendido.
pub fn executar(args: impl IntoIterator<Item = String>) -> ExitCode {
    let entrada = io::stdin();
    let mut terminal = Terminal {
        entrada: &mut entrada.lock(),
        saida: &mut io::stdout().lock(),
        erro: &mut io::stderr().lock(),
    };
    ExitCode::from(executar_em(args, &mut terminal))
}

/// [`executar`] num terminal qualquer.
pub fn executar_em(args: impl IntoIterator<Item = String>, terminal: &mut Terminal) -> u8 {
    let comando = match interpretar(args) {
        Ok(comando) => comando,
        Err(erro) => {
            terminal.avisar(&format!(
                "{erro}\nRode \"bora ajuda\" para ver os comandos."
            ));
            return SAIDA_DE_USO;
        }
    };
    // Uma saída fechada antes da hora só é normal num comando que só lê.
    let so_le = matches!(
        comando,
        Comando::Ajuda | Comando::Versao | Comando::Esquema | Comando::Inventario
    );
    let resultado = match comando {
        Comando::Ajuda => write!(terminal.saida, "{}", ajuda()).map(|()| 0),
        Comando::Versao => writeln!(terminal.saida, "bora {VERSAO}").map(|()| 0),
        Comando::Esquema => write!(terminal.saida, "{}", role::esquema()).map(|()| 0),
        Comando::Inventario => match inventario::ler() {
            Ok(inventario) => {
                write!(terminal.saida, "{}", texto_do_inventario(&inventario)).map(|()| 0)
            }
            Err(erro) => {
                terminal.avisar(&format!("o inventário não saiu: {erro}"));
                Ok(FALHOU)
            }
        },
        Comando::Aplicar { caminho, sim } => {
            lendo_o_role(terminal, &caminho, |t, role| aplicar(t, role, sim))
        }
        Comando::Conferir { caminho } => lendo_o_role(terminal, &caminho, conferir),
        Comando::Desfazer { sim } => desfazer(terminal, sim),
        Comando::Menu { pasta } => menu(terminal, &pasta),
    };
    match resultado {
        Ok(codigo) => codigo,
        // `bora ajuda | head -1` fecha a saída antes da hora. Isso não é um
        // erro do bora, e com `println!` viraria um pânico.
        // Em aplicar ou desfazer, ela pode ter cortado a revisão ou o fim:
        // o código de saída diz que não deu certo.
        Err(erro) if so_le && erro.kind() == io::ErrorKind::BrokenPipe => 0,
        Err(erro) => {
            terminal.avisar(&format!("não consegui escrever na tela: {erro}"));
            FALHOU
        }
    }
}

/// Lê e valida o rolê, e só então chama a operação.
fn lendo_o_role(
    terminal: &mut Terminal,
    caminho: &Path,
    operacao: impl FnOnce(&mut Terminal, &Role) -> io::Result<u8>,
) -> io::Result<u8> {
    match role::ler(caminho) {
        Ok(role) => operacao(terminal, &role),
        Err(erro) => {
            terminal.avisar(&format!(
                "o rolê de {} foi recusado: {erro}",
                caminho.display()
            ));
            Ok(FALHOU)
        }
    }
}

/// O inventário e quem chamou, juntos no que o rolê e o executor precisam.
fn a_maquina() -> Result<(Maquina, Contexto), inventario::ErroDeInventario> {
    let inventario = inventario::ler()?;
    let pessoa = inventario::quem_chamou()?;
    let distro = &inventario.distro;
    let gerenciador = Gerenciador::da_distro(&distro.id, &distro.parecida_com);
    let maquina = Maquina {
        distro_id: distro.id.clone(),
        distro_versao: distro.versao.clone(),
        arquitetura: inventario.arquitetura.clone(),
        memoria_mib: inventario.memoria_total_kib / 1024,
        disco_livre_mib: inventario.disco_livre_kib / 1024,
        gerenciador,
    };
    let contexto = Contexto {
        gerenciador,
        pasta_pessoal: pessoa.pasta,
        dono_pessoal: Dono {
            uid: pessoa.uid,
            gid: pessoa.gid,
        },
        registro: PathBuf::from(executor::PASTA_DO_REGISTRO),
    };
    Ok((maquina, contexto))
}

/// O contexto do desfazer, sem o inventário da máquina. O desfazer só usa
/// o registro, que guarda caminhos absolutos e o gerenciador de cada passo,
/// e o dono das consultas. Ele é o caminho de volta quando algo saiu do
/// normal, então não pode parar por um dado que não usa: sem a conta de
/// quem chamou, as consultas rodam como root, e a pasta pessoal `/` faz
/// nenhum arquivo ganhar o dono da pessoa.
fn contexto_do_desfazer(pessoa: Option<inventario::Pessoa>) -> Contexto {
    let (dono, pasta) = match pessoa {
        Some(p) => (
            Dono {
                uid: p.uid,
                gid: p.gid,
            },
            p.pasta,
        ),
        None => (Dono { uid: 0, gid: 0 }, PathBuf::from("/")),
    };
    Contexto {
        gerenciador: None,
        pasta_pessoal: pasta,
        dono_pessoal: dono,
        registro: PathBuf::from(executor::PASTA_DO_REGISTRO),
    }
}

/// O sistema de verdade. Como root, as consultas (a conferência dos
/// comandos de um rolê e a dos pacotes) rodam fora do root, porque não
/// passam por revisão nem confirmação (F-013 AC-10).
fn sistema(contexto: &Contexto) -> SistemaReal {
    SistemaReal {
        consultar_como: conta_das_consultas(
            inventario::e_root(),
            contexto.dono_pessoal,
            &contexto.pasta_pessoal,
        ),
    }
}

/// A conta `nobody`, que tem o número 65534 no Debian, no Ubuntu, no Fedora
/// e no Arch.
const NINGUEM: Dono = Dono {
    uid: 65534,
    gid: 65534,
};

/// A conta das consultas. Sem root, a de quem roda. Com sudo, a de quem
/// chamou o sudo. Num shell de root sem sudo (su, doas, login de root),
/// quem chamou é o próprio root, e as consultas vão para o `nobody`, sem
/// pasta pessoal.
fn conta_das_consultas(root: bool, dono: Dono, casa: &Path) -> Option<executor::Conta> {
    if !root {
        return None;
    }
    Some(if dono.uid == 0 {
        executor::Conta {
            dono: NINGUEM,
            casa: PathBuf::from("/nonexistent"),
        }
    } else {
        executor::Conta {
            dono,
            casa: casa.to_path_buf(),
        }
    })
}

/// Mostra o andamento de um passo, ou um aviso, enquanto o trabalho anda.
fn mostrar(saida: &mut dyn Write) -> impl FnMut(Evento) + '_ {
    move |evento| {
        // O andamento é um extra: se a tela falhar no meio, o trabalho
        // continua, e o erro aparece na próxima escrita que importa.
        let _ = match evento {
            Evento::Passo {
                numero,
                total,
                descricao,
            } => writeln!(saida, "\n[{numero}/{total}] {descricao}"),
            Evento::Aviso(texto) => writeln!(saida, "Atenção: {texto}"),
        };
    }
}

/// Aplica um rolê depois de conferir a máquina, mostrar o que vai mudar e
/// pedir a confirmação (F-012, F-016, F-017).
fn aplicar(terminal: &mut Terminal, role: &Role, sim: bool) -> io::Result<u8> {
    let (maquina, contexto) = match a_maquina() {
        Ok(maquina) => maquina,
        Err(erro) => {
            terminal.avisar(&format!("não consegui olhar a máquina: {erro}"));
            return Ok(FALHOU);
        }
    };
    let manifesto = role.manifesto();
    let pendencias = role::conferir_maquina(role, &maquina);
    if !pendencias.is_empty() {
        let lista: Vec<String> = pendencias.iter().map(|p| format!("\n  - {p}")).collect();
        terminal.avisar(&format!(
            "o rolê \"{}\" não pode ser aplicado nesta máquina:{}",
            manifesto.nome,
            lista.concat()
        ));
        return Ok(FALHOU);
    }
    if !inventario::e_root() {
        terminal
            .avisar("aplicar muda o sistema e precisa de root: rode de novo com sudo na frente");
        return Ok(FALHOU);
    }

    writeln!(terminal.saida, "{}: {}\n", manifesto.nome, manifesto.resumo)?;
    writeln!(terminal.saida, "O que vai mudar nesta máquina:")?;
    for linha in executor::planejar(role, &contexto) {
        writeln!(terminal.saida, "  {linha}")?;
    }
    writeln!(terminal.saida)?;
    if !sim && !menus::confirmar(terminal.entrada, terminal.saida, "Aplicar o rolê?")? {
        writeln!(terminal.saida, "Nada foi mudado.")?;
        return Ok(0);
    }

    let resultado = executor::aplicar(
        role,
        &contexto,
        &mut sistema(&contexto),
        &mut mostrar(terminal.saida),
    );
    match resultado {
        Ok(numero) => {
            writeln!(
                terminal.saida,
                "\nPronto: o rolê \"{}\" foi aplicado (aplicação {numero} do registro).\n\
                 Para conferir: bora conferir <pasta do rolê>\n\
                 Para desfazer: sudo bora desfazer",
                manifesto.nome
            )?;
            Ok(0)
        }
        Err(erro) if executor::ficou_pela_metade(&contexto, &manifesto.id) => {
            terminal.avisar(&format!(
                "o rolê parou no meio: {erro}\n\
                 O que foi feito até aqui está no registro. Para voltar a máquina ao que era, rode: sudo bora desfazer"
            ));
            Ok(FALHOU)
        }
        Err(erro) => {
            terminal.avisar(&format!("o rolê não foi aplicado: {erro}"));
            Ok(FALHOU)
        }
    }
}

/// Confere cada passo do rolê e mostra o resultado (F-013). Sai com 1
/// quando algum passo não está aplicado.
fn conferir(terminal: &mut Terminal, role: &Role) -> io::Result<u8> {
    let contexto = match a_maquina() {
        Ok((_, contexto)) => contexto,
        Err(erro) => {
            terminal.avisar(&format!("não consegui olhar a máquina: {erro}"));
            return Ok(FALHOU);
        }
    };
    let conferencias = executor::conferir(role, &contexto, &mut sistema(&contexto));
    writeln!(
        terminal.saida,
        "Conferência do rolê \"{}\":\n",
        role.manifesto().nome
    )?;
    for (i, conferencia) in conferencias.iter().enumerate() {
        let situacao = if conferencia.certo { "certo" } else { "falta" };
        writeln!(
            terminal.saida,
            "  {}. {situacao}: {}",
            i + 1,
            conferencia.descricao
        )?;
        if let Some(detalhe) = &conferencia.detalhe {
            writeln!(terminal.saida, "     {}", menus::limpar(detalhe))?;
        }
    }
    let faltam = conferencias.iter().filter(|c| !c.certo).count();
    if faltam == 0 {
        writeln!(terminal.saida, "\nTodos os passos estão aplicados.")?;
        Ok(0)
    } else {
        writeln!(
            terminal.saida,
            "\n{faltam} de {} passos não estão aplicados.",
            conferencias.len()
        )?;
        Ok(FALHOU)
    }
}

/// Desfaz a aplicação mais recente, depois de mostrar o que vai mudar e
/// pedir a confirmação (F-014, F-016).
fn desfazer(terminal: &mut Terminal, sim: bool) -> io::Result<u8> {
    if !inventario::e_root() {
        terminal
            .avisar("desfazer muda o sistema e precisa de root: rode de novo com sudo na frente");
        return Ok(FALHOU);
    }
    let contexto = contexto_do_desfazer(inventario::quem_chamou().ok());
    let (numero, registro) = match executor::pendente(&contexto) {
        Ok(Some(pendente)) => pendente,
        Ok(None) => {
            writeln!(terminal.saida, "Não há aplicação de rolê para desfazer.")?;
            return Ok(0);
        }
        Err(erro) => {
            terminal.avisar(&erro.to_string());
            return Ok(FALHOU);
        }
    };
    writeln!(
        terminal.saida,
        "A aplicação mais recente é a {numero}, do rolê \"{}\". Desfazer vai:",
        registro.role_nome
    )?;
    for linha in executor::planejar_desfazer(&registro) {
        writeln!(terminal.saida, "  - {linha}")?;
    }
    writeln!(terminal.saida)?;
    if !sim && !menus::confirmar(terminal.entrada, terminal.saida, "Desfazer?")? {
        writeln!(terminal.saida, "Nada foi mudado.")?;
        return Ok(0);
    }
    let resultado = executor::desfazer(
        &contexto,
        Some(numero),
        &mut sistema(&contexto),
        &mut mostrar(terminal.saida),
    );
    // O que ficou de propósito (D-044) já saiu como aviso no meio do
    // andamento; o resumo repete no fim, onde a pessoa lê, com ou sem falhas.
    if let Ok(Some(desfeito)) = &resultado {
        for pendencia in &desfeito.pendencias {
            writeln!(terminal.saida, "\nFicou para trás: {pendencia}.")?;
        }
    }
    match resultado {
        Ok(Some(desfeito)) if desfeito.falhas.is_empty() => {
            writeln!(
                terminal.saida,
                "\nPronto: a aplicação {} do rolê \"{}\" foi desfeita.",
                desfeito.numero, desfeito.role_nome
            )?;
            Ok(0)
        }
        Ok(Some(desfeito)) => {
            let lista: Vec<String> = desfeito
                .falhas
                .iter()
                .map(|f| format!("\n  - {f}"))
                .collect();
            terminal.avisar(&format!(
                "alguns passos não foram desfeitos e ficaram no registro:{}\nCorrija o motivo e rode sudo bora desfazer de novo.",
                lista.concat()
            ));
            Ok(FALHOU)
        }
        Ok(None) => {
            writeln!(terminal.saida, "Não há aplicação de rolê para desfazer.")?;
            Ok(0)
        }
        Err(erro) => {
            terminal.avisar(&erro.to_string());
            Ok(FALHOU)
        }
    }
}

/// O menu dos rolês de uma pasta (F-016): escolher o rolê, ler a descrição
/// e escolher entre aplicar e conferir. Volta à lista depois de cada
/// operação, até a pessoa sair.
fn menu(terminal: &mut Terminal, pasta: &Path) -> io::Result<u8> {
    let roles = match menus::roles_da_pasta(pasta) {
        Ok(roles) if roles.is_empty() => {
            terminal.avisar(&format!(
                "{} não tem nenhum rolê (uma pasta com {} dentro)",
                pasta.display(),
                role::NOME_DO_MANIFESTO
            ));
            return Ok(FALHOU);
        }
        Ok(roles) => roles,
        Err(erro) => {
            terminal.avisar(&format!("não consegui ler {}: {erro}", pasta.display()));
            return Ok(FALHOU);
        }
    };
    let maquina = a_maquina().map(|(maquina, _)| maquina);
    let opcoes: Vec<String> = roles
        .iter()
        .map(|(caminho, lido)| match lido {
            Ok(role) => format!("{}: {}", role.manifesto().nome, role.manifesto().resumo),
            Err(_) => menus::limpar(&format!(
                "{} (recusado: escolha para ver o motivo)",
                caminho.display()
            ))
            // O nome da pasta vem de fora: nada de quebra de linha que
            // imite outra opção.
            .replace('\n', "?"),
        })
        .collect();
    let mut ultimo = 0;
    while let Some(escolha) = menus::escolher(
        terminal.entrada,
        terminal.saida,
        "Rolês disponíveis:",
        &opcoes,
    )? {
        let (caminho, lido) = &roles[escolha];
        let role = match lido {
            Ok(role) => role,
            Err(erro) => {
                writeln!(
                    terminal.saida,
                    "\n{}",
                    menus::limpar(&format!(
                        "O rolê de {} foi recusado: {erro}",
                        caminho.display()
                    ))
                )?;
                continue;
            }
        };
        // Sem o inventário, a descrição não pode dizer que a máquina serve.
        let pendencias = match &maquina {
            Ok(maquina) => role::conferir_maquina(role, maquina),
            Err(erro) => vec![format!("não consegui olhar a máquina: {erro}")],
        };
        writeln!(terminal.saida, "\n{}", menus::descrever(role, &pendencias))?;
        let acoes = ["Aplicar".to_string(), "Conferir".to_string()];
        ultimo = match menus::escolher(terminal.entrada, terminal.saida, "O que fazer?", &acoes)? {
            Some(0) => aplicar(terminal, role, false)?,
            Some(_) => conferir(terminal, role)?,
            None => ultimo,
        };
    }
    Ok(ultimo)
}

fn ajuda() -> String {
    format!(
        "bora {VERSAO}, do Linux para todos os rolês

Uso: bora <comando>

Comandos:
  menu <pasta>          escolhe um rolê da pasta, lê a descrição e aplica ou confere
  aplicar <rolê>        aplica o rolê da pasta, depois de mostrar o que muda
  conferir <rolê>       confere, passo a passo, se o rolê está aplicado
  desfazer              desfaz a aplicação de rolê mais recente
  inventario            mostra o que o bora sabe desta máquina
  esquema               mostra o esquema do rolê, em JSON Schema
  ajuda                 mostra esta ajuda
  versao                mostra a versão do bora

Aplicar e desfazer mudam o sistema: rode com sudo. Os dois mostram o que
vai mudar e pedem confirmação; --sim responde que sim sem perguntar.

O catálogo oficial de rolês chega numa próxima fase. O roteiro e o painel
do projeto estão em {SITE}
"
    )
}

/// O inventário como texto para o terminal.
fn texto_do_inventario(inventario: &Inventario) -> String {
    let distro = &inventario.distro;
    let identificacao = match &distro.versao {
        Some(versao) => format!("{} {versao}", distro.id),
        None => distro.id.clone(),
    };
    menus::limpar(&format!(
        "Inventário desta máquina

  Distro        {} ({identificacao})
  Arquitetura   {}
  Kernel        {}
  Memória       {}
  Disco livre   {} em /

Este é o inventário básico, o que um rolê confere antes de ser aplicado.
Pacotes, serviços e rede chegam numa fase posterior do roteiro.
",
        distro.nome,
        inventario.arquitetura,
        inventario.kernel,
        em_gib(inventario.memoria_total_kib),
        em_gib(inventario.disco_livre_kib),
    ))
}

/// Kibibytes em gibibytes, com uma casa e vírgula decimal: `15,6 GiB`.
fn em_gib(kib: u64) -> String {
    const KIB_POR_GIB: u128 = 1024 * 1024;
    // A conta é feita em décimos e com inteiros, para arredondar igual em
    // toda máquina. O u128 existe para o maior u64 não estourar na conta.
    let decimos = (u128::from(kib) * 10 + KIB_POR_GIB / 2) / KIB_POR_GIB;
    format!("{},{} GiB", decimos / 10, decimos % 10)
}

#[cfg(test)]
mod testes {

    #[test]
    fn f013_conferir_como_root_sem_sudo_nao_roda_como_root() {
        // Um shell de root sem sudo (su, doas, login de root) não tem
        // SUDO_UID, e quem chamou vira o próprio root. Os comandos de
        // conferência do rolê não passam por revisão, então não podem
        // rodar como root (F-013 AC-10, achado da auditoria de 2026-12-09).
        let root = Dono { uid: 0, gid: 0 };
        let conta = conta_das_consultas(true, root, Path::new("/root")).unwrap();
        assert_ne!(conta.dono.uid, 0);
        assert_ne!(conta.dono.gid, 0);
        assert_ne!(conta.casa, Path::new("/root"));
        // Com sudo, a conta de quem chamou; sem root, nenhuma troca.
        let ana = Dono {
            uid: 1000,
            gid: 1000,
        };
        let conta = conta_das_consultas(true, ana, Path::new("/home/ana")).unwrap();
        assert_eq!(conta.dono, ana);
        assert!(conta_das_consultas(false, ana, Path::new("/home/ana")).is_none());
    }

    #[test]
    fn f014_desfazer_nao_depende_da_conta_de_quem_chamou() {
        let sem_conta = contexto_do_desfazer(None);
        assert_eq!(
            sem_conta.registro,
            PathBuf::from(executor::PASTA_DO_REGISTRO)
        );
        assert_eq!(sem_conta.dono_pessoal, Dono { uid: 0, gid: 0 });
        assert_eq!(sem_conta.pasta_pessoal, PathBuf::from("/"));
        let com_conta = contexto_do_desfazer(Some(inventario::Pessoa {
            uid: 1000,
            gid: 1000,
            pasta: PathBuf::from("/home/ana"),
        }));
        assert_eq!(
            com_conta.dono_pessoal,
            Dono {
                uid: 1000,
                gid: 1000
            }
        );
    }
    use super::*;
    use crate::inventario::Distro;

    fn pedir(args: &[&str]) -> Result<Comando, ErroDeUso> {
        interpretar(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn f001_sem_argumentos_o_comando_e_a_ajuda() {
        assert_eq!(pedir(&[]), Ok(Comando::Ajuda));
    }

    #[test]
    fn f001_cada_comando_aceita_os_seus_nomes() {
        for nome in ["ajuda", "--help", "-h"] {
            assert_eq!(pedir(&[nome]), Ok(Comando::Ajuda), "{nome}");
        }
        for nome in ["versao", "versão", "--version", "-V"] {
            assert_eq!(pedir(&[nome]), Ok(Comando::Versao), "{nome}");
        }
        for nome in ["inventario", "inventário"] {
            assert_eq!(pedir(&[nome]), Ok(Comando::Inventario), "{nome}");
        }
    }

    #[test]
    fn f001_comando_desconhecido_e_erro_de_uso_e_a_mensagem_diz_qual() {
        let erro = pedir(&["formatar-tudo"]).unwrap_err();
        assert_eq!(
            erro,
            ErroDeUso::ComandoDesconhecido("formatar-tudo".to_string())
        );
        assert!(erro.to_string().contains("formatar-tudo"));
    }

    #[test]
    fn f001_argumento_sobrando_e_erro_de_uso() {
        assert_eq!(
            pedir(&["versao", "agora"]),
            Err(ErroDeUso::ArgumentoSobrando {
                comando: "versao".to_string(),
                argumento: "agora".to_string(),
            })
        );
        assert!(matches!(
            pedir(&["conferir", "a", "b"]),
            Err(ErroDeUso::ArgumentoSobrando { .. })
        ));
        // O --sim só vale onde há o que confirmar.
        assert!(matches!(
            pedir(&["conferir", "a", "--sim"]),
            Err(ErroDeUso::ArgumentoSobrando { .. })
        ));
    }

    #[test]
    fn f012_os_comandos_dos_roles_recebem_a_pasta_e_o_sim() {
        assert_eq!(
            pedir(&["aplicar", "roles/estudar"]),
            Ok(Comando::Aplicar {
                caminho: PathBuf::from("roles/estudar"),
                sim: false,
            })
        );
        assert_eq!(
            pedir(&["aplicar", "--sim", "x"]),
            Ok(Comando::Aplicar {
                caminho: PathBuf::from("x"),
                sim: true,
            })
        );
        assert_eq!(
            pedir(&["conferir", "x"]),
            Ok(Comando::Conferir {
                caminho: PathBuf::from("x")
            })
        );
        assert_eq!(
            pedir(&["desfazer", "--sim"]),
            Ok(Comando::Desfazer { sim: true })
        );
        assert_eq!(
            pedir(&["menu", "roles"]),
            Ok(Comando::Menu {
                pasta: PathBuf::from("roles")
            })
        );
        assert_eq!(
            pedir(&["aplicar"]),
            Err(ErroDeUso::FaltaArgumento {
                comando: "aplicar".to_string(),
                falta: "a pasta do rolê",
            })
        );
    }

    #[test]
    fn f017_o_inventario_vira_texto_com_os_cinco_dados() {
        let texto = texto_do_inventario(&Inventario {
            distro: Distro {
                id: "ubuntu".to_string(),
                nome: "Ubuntu 24.04.1 LTS".to_string(),
                versao: Some("24.04".to_string()),
                parecida_com: vec!["debian".to_string()],
            },
            arquitetura: "x86_64".to_string(),
            kernel: "6.8.0-49-generic".to_string(),
            memoria_total_kib: 16_316_412,
            disco_livre_kib: 52_428_800,
        });
        assert!(texto.contains("  Distro        Ubuntu 24.04.1 LTS (ubuntu 24.04)\n"));
        assert!(texto.contains("  Arquitetura   x86_64\n"));
        assert!(texto.contains("  Kernel        6.8.0-49-generic\n"));
        assert!(texto.contains("  Memória       15,6 GiB\n"));
        assert!(texto.contains("  Disco livre   50,0 GiB em /\n"));
    }

    #[test]
    fn f002_a_memoria_e_arredondada_para_uma_casa() {
        // 16 316 412 KiB / 1 048 576 = 15,56 GiB; 1 572 864 KiB são 1,5 GiB.
        assert_eq!(em_gib(16_316_412), "15,6 GiB");
        assert_eq!(em_gib(1_572_864), "1,5 GiB");
        assert_eq!(em_gib(1_048_576), "1,0 GiB");
        assert_eq!(em_gib(0), "0,0 GiB");
        // O maior valor possível não pode estourar a conta.
        assert!(em_gib(u64::MAX).ends_with(" GiB"));
    }
}
