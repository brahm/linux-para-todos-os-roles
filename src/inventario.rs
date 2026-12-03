// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! O inventário da máquina (D-003), na primeira fatia (F-002): a distro, a
//! arquitetura, o kernel e a memória. Quem chama é o `cli`.
//!
//! O módulo só lê, nunca muda nada na máquina, e não escreve na tela. A
//! interpretação dos arquivos do sistema fica em funções que recebem o texto
//! (fronteira 2 de `docs/architecture.md`), e só [`ler`] abre arquivos.

use std::fmt;
use std::fs;
use std::io;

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
    /// A arquitetura para a qual o `bora` foi compilado, como `x86_64`.
    pub arquitetura: String,
    /// A versão do kernel em uso, como `6.8.0-49-generic`.
    pub kernel: String,
    /// A memória total, em kibibytes, a unidade do `/proc/meminfo`.
    pub memoria_total_kib: u64,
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

    Ok(Inventario {
        distro: interpretar_os_release(&os_release),
        arquitetura: std::env::consts::ARCH.to_string(),
        kernel: kernel.trim().to_string(),
        memoria_total_kib,
    })
}

fn ler_arquivo(caminho: &'static str) -> Result<String, ErroDeInventario> {
    fs::read_to_string(caminho).map_err(|causa| ErroDeInventario::Leitura { caminho, causa })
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
            _ => {}
        }
    }

    Distro {
        id: id.unwrap_or_else(|| "linux".to_string()),
        nome: nome_completo
            .or(nome)
            .unwrap_or_else(|| "Linux".to_string()),
        versao,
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
