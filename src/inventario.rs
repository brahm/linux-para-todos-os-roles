// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! O inventário da máquina (D-003), no básico de que um rolê precisa
//! (F-002, F-017): a distro, a arquitetura, o kernel, a memória e o disco
//! livre. Quem chama é o `cli`.
//!
//! O módulo só lê, nunca muda nada na máquina, e não escreve na tela. A
//! interpretação dos arquivos do sistema fica em funções que recebem o texto
//! (fronteira 2 de `docs/architecture.md`), e só [`ler`] abre arquivos.

use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Onde a distro se apresenta, e a reserva que o `os-release(5)` manda
/// tentar quando o primeiro caminho não existe.
const CAMINHO_DO_OS_RELEASE: &str = "/etc/os-release";
const RESERVA_DO_OS_RELEASE: &str = "/usr/lib/os-release";
const CAMINHO_DO_KERNEL: &str = "/proc/sys/kernel/osrelease";
const CAMINHO_DA_MEMORIA: &str = "/proc/meminfo";

/// O que o `bora` sabe da máquina nesta fatia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inventario {
    pub distro: Distro,
    /// A arquitetura da máquina, como o `uname -m` escreve: `x86_64`. É a
    /// do kernel, e não a do binário: um `bora` de 32 bits num kernel de 64
    /// diz `x86_64`.
    pub arquitetura: String,
    /// A versão do kernel em uso, como `6.8.0-49-generic`.
    pub kernel: String,
    /// A memória total, em kibibytes, a unidade do `/proc/meminfo`.
    pub memoria_total_kib: u64,
    /// O espaço livre na raiz do sistema, em kibibytes, para quem não é
    /// root (o `bavail` do `statvfs`).
    pub disco_livre_kib: u64,
}

/// A distro, como ela se descreve no `os-release`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Distro {
    /// O identificador em minúsculas, como `ubuntu` ou `debian`. É por ele
    /// que um rolê diz para quais distros foi validado.
    pub id: String,
    /// O nome para mostrar a uma pessoa, como `Ubuntu 24.04.1 LTS`.
    pub nome: String,
    /// A versão, como `24.04`. Distros de lançamento contínuo não têm.
    pub versao: Option<String>,
    /// As distros de que esta deriva, do `ID_LIKE`, como `debian` no
    /// Ubuntu. É por elas que o `bora` acha o gerenciador de pacotes.
    pub parecida_com: Vec<String>,
}

/// Por que o inventário não pôde ser feito.
#[derive(Debug)]
pub enum ErroDeInventario {
    /// Um arquivo do sistema não pôde ser lido.
    Leitura {
        caminho: &'static str,
        causa: io::Error,
    },
    /// O arquivo foi lido, mas não trazia o dado esperado.
    SemDado {
        caminho: &'static str,
        dado: &'static str,
    },
    /// O sistema não disse o espaço livre do disco.
    Disco(io::Error),
}

impl fmt::Display for ErroDeInventario {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Leitura { caminho, causa } => {
                write!(f, "não consegui ler {caminho}: {causa}")
            }
            Self::SemDado { caminho, dado } => {
                write!(f, "{caminho} não traz {dado}")
            }
            Self::Disco(causa) => write!(f, "não consegui ver o espaço livre em /: {causa}"),
        }
    }
}

impl std::error::Error for ErroDeInventario {}

/// Lê a máquina e devolve o inventário. Não muda nada no sistema.
///
/// Falha quando um dos arquivos do sistema não pode ser lido, ou quando o
/// `/proc/meminfo` não traz a memória total. O erro diz qual arquivo.
pub fn ler() -> Result<Inventario, ErroDeInventario> {
    // Quando nenhum dos dois pode ser lido, o erro mostrado é o do caminho
    // principal, que é onde a pessoa vai procurar.
    let os_release = ler_arquivo(CAMINHO_DO_OS_RELEASE)
        .or_else(|erro| ler_arquivo(RESERVA_DO_OS_RELEASE).map_err(|_| erro))?;
    let kernel = ler_arquivo(CAMINHO_DO_KERNEL)?;
    let meminfo = ler_arquivo(CAMINHO_DA_MEMORIA)?;

    let memoria_total_kib = interpretar_meminfo(&meminfo).ok_or(ErroDeInventario::SemDado {
        caminho: CAMINHO_DA_MEMORIA,
        dado: "a memória total (MemTotal)",
    })?;

    let disco = rustix::fs::statvfs("/").map_err(|e| ErroDeInventario::Disco(e.into()))?;
    let disco_livre_kib = disco.f_bavail.saturating_mul(disco.f_frsize) / 1024;

    Ok(Inventario {
        distro: interpretar_os_release(&os_release),
        arquitetura: rustix::system::uname()
            .machine()
            .to_string_lossy()
            .into_owned(),
        kernel: kernel.trim().to_string(),
        memoria_total_kib,
        disco_livre_kib,
    })
}

fn ler_arquivo(caminho: &'static str) -> Result<String, ErroDeInventario> {
    fs::read_to_string(caminho).map_err(|causa| ErroDeInventario::Leitura { caminho, causa })
}

/// Quem pediu o trabalho: com sudo, a pessoa que chamou o sudo; sem, quem
/// roda o `bora`. A pasta pessoal dela é o `~/` dos rolês.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pessoa {
    pub uid: u32,
    pub gid: u32,
    pub pasta: PathBuf,
}

/// As sessões gráficas instaladas: o nome de cada arquivo `.desktop` de
/// `/usr/share/xsessions` e `/usr/share/wayland-sessions`, sem a extensão,
/// em ordem. Vazio numa máquina sem ambiente gráfico. Uma pasta que não
/// existe ou não abre conta como vazia: o inventário só olha.
pub fn sessoes() -> Vec<String> {
    let mut nomes: Vec<String> = ["/usr/share/xsessions", "/usr/share/wayland-sessions"]
        .iter()
        .filter_map(|pasta| fs::read_dir(pasta).ok())
        .flatten()
        .filter_map(|entrada| {
            let nome = entrada.ok()?.file_name().into_string().ok()?;
            nome.strip_suffix(".desktop").map(str::to_string)
        })
        .collect();
    nomes.sort();
    nomes.dedup();
    nomes
}

/// Diz se o `bora` roda como root.
pub fn e_root() -> bool {
    rustix::process::geteuid().is_root()
}

/// Acha quem pediu o trabalho e a pasta pessoal dela.
///
/// Como root, confia no `SUDO_UID`, que o próprio sudo põe e que uma
/// pessoa sem root não consegue forjar para o root. A conta é lida pelo
/// `getent`, que enxerga também contas de rede (LDAP, SSSD), e não só o
/// `/etc/passwd`.
pub fn quem_chamou() -> Result<Pessoa, ErroDeInventario> {
    let uid = match std::env::var("SUDO_UID") {
        Ok(uid) if e_root() => uid.parse().ok(),
        _ => None,
    }
    .unwrap_or_else(|| rustix::process::getuid().as_raw());
    let sem_conta = ErroDeInventario::SemDado {
        caminho: "getent passwd",
        dado: "a conta de quem chamou o bora",
    };
    let saida = Command::new("getent")
        .args(["passwd", &uid.to_string()])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|causa| ErroDeInventario::Leitura {
            caminho: "getent passwd",
            causa,
        })?;
    if !saida.status.success() {
        return Err(sem_conta);
    }
    interpretar_passwd(&String::from_utf8_lossy(&saida.stdout)).ok_or(sem_conta)
}

/// Interpreta uma linha do `passwd(5)`: `nome:x:uid:gid:gecos:pasta:shell`.
/// Devolve `None` quando a linha não tem essa forma ou a pasta não é
/// absoluta.
pub fn interpretar_passwd(linha: &str) -> Option<Pessoa> {
    let campos: Vec<&str> = linha.trim_end_matches('\n').split(':').collect();
    let [_, _, uid, gid, _, pasta, _] = campos[..] else {
        return None;
    };
    let pasta = PathBuf::from(pasta);
    pasta.is_absolute().then_some(())?;
    Some(Pessoa {
        uid: uid.parse().ok()?,
        gid: gid.parse().ok()?,
        pasta,
    })
}

/// Interpreta o texto de um `os-release(5)`.
///
/// Nunca falha: o formato manda ignorar as linhas que não der para entender
/// e usar `linux` e `Linux` quando a distro não diz o identificador nem o
/// nome. O nome mostrado é o `PRETTY_NAME` e, na falta dele, o `NAME`.
pub fn interpretar_os_release(texto: &str) -> Distro {
    let mut id = None;
    let mut nome = None;
    let mut nome_completo = None;
    let mut versao = None;
    let mut parecida_com = Vec::new();

    for linha in texto.lines() {
        let linha = linha.trim();
        if linha.starts_with('#') {
            continue;
        }
        let Some((chave, valor)) = linha.split_once('=') else {
            continue;
        };
        let valor = tirar_aspas(valor);
        // Um valor vazio conta como ausente, para o padrão do formato valer.
        if valor.is_empty() {
            continue;
        }
        match chave.trim() {
            "ID" => id = Some(valor),
            "NAME" => nome = Some(valor),
            "PRETTY_NAME" => nome_completo = Some(valor),
            "VERSION_ID" => versao = Some(valor),
            "ID_LIKE" => parecida_com = valor.split_whitespace().map(str::to_string).collect(),
            _ => {}
        }
    }

    Distro {
        id: id.unwrap_or_else(|| "linux".to_string()),
        nome: nome_completo
            .or(nome)
            .unwrap_or_else(|| "Linux".to_string()),
        versao,
        parecida_com,
    }
}

/// Tira as aspas de um valor do `os-release`, que segue as regras do shell:
/// aspas simples guardam o texto como está, e dentro das duplas a barra
/// invertida protege só `$`, `` ` ``, `"` e `\`. Antes de qualquer outro
/// caractere ela fica no texto, como o shell faz.
fn tirar_aspas(valor: &str) -> String {
    let valor = valor.trim();
    if let Some(dentro) = entre(valor, '\'') {
        return dentro.to_string();
    }
    let Some(dentro) = entre(valor, '"') else {
        return valor.to_string();
    };
    let mut saida = String::with_capacity(dentro.len());
    let mut letras = dentro.chars().peekable();
    while let Some(letra) = letras.next() {
        if letra == '\\' && matches!(letras.peek(), Some('$' | '`' | '"' | '\\')) {
            saida.extend(letras.next());
        } else {
            saida.push(letra);
        }
    }
    saida
}

/// O miolo de um texto que começa e termina com a mesma aspa.
fn entre(valor: &str, aspa: char) -> Option<&str> {
    valor.strip_prefix(aspa)?.strip_suffix(aspa)
}

/// Acha a memória total, em kibibytes, no texto de um `/proc/meminfo`.
///
/// Devolve `None` quando a linha `MemTotal` não existe ou não traz um número.
pub fn interpretar_meminfo(texto: &str) -> Option<u64> {
    texto
        .lines()
        .find_map(|linha| linha.strip_prefix("MemTotal:"))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    // Cópias do /etc/os-release do Ubuntu 24.04 LTS e do Debian 12. O Ubuntu
    // e o Debian são duas das quatro distros do MVP (D-032). Em P2 estas
    // cópias dão lugar às das versões validadas (R-002, R-003), e entram as
    // do Fedora e do Arch (R-005, R-006).
    const UBUNTU: &str = r#"PRETTY_NAME="Ubuntu 24.04.1 LTS"
NAME="Ubuntu"
VERSION_ID="24.04"
VERSION="24.04.1 LTS (Noble Numbat)"
VERSION_CODENAME=noble
ID=ubuntu
ID_LIKE=debian
HOME_URL="https://www.ubuntu.com/"
UBUNTU_CODENAME=noble
"#;

    const DEBIAN: &str = r#"PRETTY_NAME="Debian GNU/Linux 12 (bookworm)"
NAME="Debian GNU/Linux"
VERSION_ID="12"
VERSION="12 (bookworm)"
VERSION_CODENAME=bookworm
ID=debian
HOME_URL="https://www.debian.org/"
"#;

    #[test]
    fn f002_le_o_os_release_do_ubuntu() {
        assert_eq!(
            interpretar_os_release(UBUNTU),
            Distro {
                id: "ubuntu".to_string(),
                nome: "Ubuntu 24.04.1 LTS".to_string(),
                versao: Some("24.04".to_string()),
                parecida_com: vec!["debian".to_string()],
            }
        );
    }

    #[test]
    fn f002_le_o_os_release_do_debian() {
        assert_eq!(
            interpretar_os_release(DEBIAN),
            Distro {
                id: "debian".to_string(),
                nome: "Debian GNU/Linux 12 (bookworm)".to_string(),
                versao: Some("12".to_string()),
                parecida_com: Vec::new(),
            }
        );
    }

    #[test]
    fn f002_distro_sem_versao_nem_nome_completo_usa_o_nome() {
        // O Arch é de lançamento contínuo: não tem VERSION_ID.
        let distro = interpretar_os_release("NAME='Arch Linux'\nID=arch\n");
        assert_eq!(distro.nome, "Arch Linux");
        assert_eq!(distro.versao, None);
    }

    #[test]
    fn f002_entrada_quebrada_cai_nos_padroes_do_formato() {
        // Lixo, linha sem igual, valor vazio, comentário e bytes soltos: nada
        // disso pode derrubar o bora nem inventar uma distro.
        let quebrada = "\u{0}\u{1}lixo\n=\n====\nID=\n# ID=comentada\n\\\nVERSION_ID\n";
        assert_eq!(
            interpretar_os_release(quebrada),
            Distro {
                id: "linux".to_string(),
                nome: "Linux".to_string(),
                versao: None,
                parecida_com: Vec::new(),
            }
        );
        // Aspas sem par ficam como estão, em vez de comer o texto.
        assert_eq!(interpretar_os_release("NAME=\"sem fim").nome, "\"sem fim");
    }

    #[test]
    fn f002_aspas_duplas_aceitam_a_barra_invertida() {
        let distro = interpretar_os_release(r#"PRETTY_NAME="Distro \"do Zé\" \$1""#);
        assert_eq!(distro.nome, r#"Distro "do Zé" $1"#);
    }

    #[test]
    fn f002_barra_antes_de_letra_comum_fica_como_no_shell() {
        // No shell, dentro de aspas duplas, a barra só protege $, `, " e \.
        // Antes de outra letra ela fica no texto.
        let distro = interpretar_os_release(r#"PRETTY_NAME="C:\Temp \n \\ fim""#);
        assert_eq!(distro.nome, r"C:\Temp \n \ fim");
    }

    #[test]
    fn f017_o_id_like_pode_ter_varias_distros() {
        let distro = interpretar_os_release("ID=almalinux\nID_LIKE=\"rhel centos fedora\"\n");
        assert_eq!(distro.parecida_com, ["rhel", "centos", "fedora"]);
    }

    #[test]
    fn f012_le_a_conta_do_passwd() {
        assert_eq!(
            interpretar_passwd("brahm:x:1000:1000:Brahm,,,:/home/brahm:/bin/bash\n"),
            Some(Pessoa {
                uid: 1000,
                gid: 1000,
                pasta: PathBuf::from("/home/brahm"),
            })
        );
        for quebrada in [
            "",
            "a:b",
            "x:x:mil:1:g:/home/x:/bin/sh",
            "x:x:1:1:g:relativa:/bin/sh",
        ] {
            assert_eq!(interpretar_passwd(quebrada), None, "{quebrada:?}");
        }
    }

    #[test]
    fn f002_acha_a_memoria_total() {
        let meminfo = "MemTotal:       16316412 kB\nMemFree:         1234567 kB\n";
        assert_eq!(interpretar_meminfo(meminfo), Some(16_316_412));
    }

    #[test]
    fn f002_meminfo_quebrado_nao_vira_numero() {
        assert_eq!(interpretar_meminfo(""), None);
        assert_eq!(interpretar_meminfo("MemFree: 10 kB\n"), None);
        assert_eq!(interpretar_meminfo("MemTotal:\n"), None);
        assert_eq!(interpretar_meminfo("MemTotal: muita kB\n"), None);
        assert_eq!(interpretar_meminfo("MemTotal: -5 kB\n"), None);
    }
}
