// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! O inventário da máquina (D-003). Quem chama é o `cli`.
//!
//! Tem duas medidas. [`ler`] traz o básico de que um rolê precisa (F-002,
//! F-017): a distro, a arquitetura, o kernel, a memória e o disco livre.
//! [`completo`] junta a ele o hardware, a configuração do sistema, os
//! pacotes, os serviços e a rede (F-040 a F-044), que podem ser gravados
//! num arquivo (F-045); [`Resumo`] é a parte sem dados sensíveis que vai
//! para a IA (F-046). A especificação está em
//! `docs/specs/F-040-inventario-completo.md`.
//!
//! O módulo só lê, nunca muda nada na máquina, e não escreve na tela. A
//! interpretação dos arquivos do sistema e da saída dos comandos fica em
//! funções que recebem o texto (fronteira 2 de `docs/architecture.md`); só
//! as funções sem `interpretar` no nome abrem arquivos ou rodam comandos.

mod hardware;
mod pacotes;
mod rede;
mod resumo;
mod servicos;
mod sistema;

pub use hardware::{Disco, Hardware, PlacaDeVideo, Processador};
pub use pacotes::{BancoDePacotes, Pacote};
pub use rede::{Interface, Rede, RotaPadrao};
pub use resumo::Resumo;
pub use servicos::Servico;
pub use sistema::Sistema;

use serde::Serialize;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A versão do formato do arquivo do inventário (F-045). Muda quando um
/// campo muda de sentido ou sai; um campo novo não muda a versão.
pub const FORMATO_DO_INVENTARIO: u32 = 1;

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
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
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
    ler_texto(Path::new(caminho)).map_err(|causa| ErroDeInventario::Leitura { caminho, causa })
}

/// Lê um arquivo do sistema como texto. O que não for UTF-8 vira o
/// caractere de substituição, em vez de derrubar a leitura: um byte
/// estragado no `os-release` não pode deixar a máquina sem inventário
/// (achado 3 de `docs/audits/2026-12-02.md`).
fn ler_texto(caminho: &Path) -> io::Result<String> {
    fs::read(caminho).map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

/// Lê um arquivo do sistema que pode faltar: `None` quando não existe ou
/// não abre, já sem o espaço e a quebra de linha das pontas.
fn ler_se_der(caminho: impl AsRef<Path>) -> Option<String> {
    ler_texto(caminho.as_ref())
        .ok()
        .map(|texto| texto.trim().to_string())
}

/// O que aconteceu ao rodar um comando que só lê.
enum Rodado {
    /// O comando rodou e deu certo; a saída, como texto.
    Saida(String),
    /// O comando não existe nesta máquina.
    NaoExiste,
    /// O comando existe, mas falhou; o motivo, para o aviso.
    Falhou(String),
}

/// Roda um comando que só lê, sem entrada, em inglês (`LC_ALL=C`) para a
/// saída ter sempre a mesma forma, e sem cores.
fn rodar(programa: &str, argumentos: &[&str]) -> Rodado {
    let saida = Command::new(programa)
        .args(argumentos)
        .env("LC_ALL", "C")
        .env("SYSTEMD_COLORS", "0")
        .stdin(Stdio::null())
        .output();
    match saida {
        Err(erro) if erro.kind() == io::ErrorKind::NotFound => Rodado::NaoExiste,
        Err(erro) => Rodado::Falhou(erro.to_string()),
        Ok(saida) if saida.status.success() => {
            Rodado::Saida(String::from_utf8_lossy(&saida.stdout).into_owned())
        }
        Ok(saida) => Rodado::Falhou(format!(
            "{}: {}",
            saida.status,
            String::from_utf8_lossy(&saida.stderr).trim()
        )),
    }
}

/// O inventário completo (F-040 a F-045): o que vai para o arquivo.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Completo {
    /// A versão do formato, [`FORMATO_DO_INVENTARIO`].
    pub formato: u32,
    /// A versão do `bora` que fez o inventário.
    pub bora: String,
    pub sistema: Sistema,
    pub hardware: Hardware,
    /// Um banco por gerenciador presente na máquina; quase sempre um só.
    pub pacotes: Vec<BancoDePacotes>,
    /// Os serviços do systemd. `None` numa máquina sem systemd.
    pub servicos: Option<Vec<Servico>>,
    pub rede: Rede,
    /// O que não pôde ser lido, em frases para a pessoa. O resto saiu.
    pub avisos: Vec<String>,
}

/// Diz se os bytes são um arquivo de inventário gravado pelo `bora`, de
/// qualquer formato: um objeto JSON com `formato` e `sistema`. É o que o
/// `--gravar` aceita trocar por um novo.
pub fn e_um_inventario(bytes: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(bytes)
        .is_ok_and(|valor| valor["formato"].is_u64() && valor["sistema"].is_object())
}

/// Lê a máquina inteira. Não muda nada no sistema.
///
/// Falha só quando falha o básico de [`ler`]. Qualquer outra parte que
/// não pode ser lida vira uma frase em [`Completo::avisos`].
pub fn completo() -> Result<Completo, ErroDeInventario> {
    let basico = ler()?;
    let mut avisos = Vec::new();
    let sistema = sistema::ler(&basico);
    let hardware = hardware::ler(&basico, &mut avisos);
    let pacotes = pacotes::ler(&mut avisos);
    let servicos = servicos::ler(&mut avisos);
    let rede = rede::ler(&mut avisos);
    Ok(Completo {
        formato: FORMATO_DO_INVENTARIO,
        bora: env!("CARGO_PKG_VERSION").to_string(),
        sistema,
        hardware,
        pacotes,
        servicos,
        rede,
        avisos,
    })
}

/// Quem pediu o trabalho: com sudo, a pessoa que chamou o sudo; sem, quem
/// roda o `bora`. A pasta pessoal dela é o `~/` dos rolês.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pessoa {
    /// O nome da conta, como `ana`.
    pub nome: String,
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
    let [nome, _, uid, gid, _, pasta, _] = campos[..] else {
        return None;
    };
    let pasta = PathBuf::from(pasta);
    pasta.is_absolute().then_some(())?;
    Some(Pessoa {
        nome: nome.to_string(),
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
    campo_do_meminfo(texto, "MemTotal:")
}

/// O número, em kibibytes, da linha `campo` de um `/proc/meminfo`.
fn campo_do_meminfo(texto: &str, campo: &str) -> Option<u64> {
    texto
        .lines()
        .find_map(|linha| linha.strip_prefix(campo))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;

    /// Um inventário cheio de dados sensíveis, cada um com uma marca que
    /// não pode aparecer no resumo.
    pub(crate) fn inventario_sensivel() -> Completo {
        let servico = |nome: &str, ativo: &str| Servico {
            nome: nome.to_string(),
            ativo: ativo.to_string(),
            estado: "running".to_string(),
            habilitado: Some("enabled".to_string()),
        };
        let interface = |nome: &str, tipo: &str, mac: &str, endereco: &str| Interface {
            nome: nome.to_string(),
            tipo: tipo.to_string(),
            estado: "up".to_string(),
            mac: Some(mac.to_string()),
            enderecos: vec![endereco.to_string()],
        };
        Completo {
            formato: 1,
            bora: "0.1.0".to_string(),
            sistema: Sistema {
                distro: Distro {
                    id: "ubuntu".to_string(),
                    nome: "Ubuntu 24.04.1 LTS".to_string(),
                    versao: Some("24.04".to_string()),
                    parecida_com: vec!["debian".to_string()],
                },
                arquitetura: "x86_64".to_string(),
                kernel: "6.8.0-49-generic".to_string(),
                inicio: Some("systemd".to_string()),
                uefi: true,
                sessoes: vec!["ubuntu".to_string()],
                idioma: Some("pt_BR.UTF-8".to_string()),
                fuso_horario: Some("America/Fuso_Secreto".to_string()),
                nome_da_maquina: Some("maquina-secreta".to_string()),
            },
            hardware: Hardware {
                processador: Processador {
                    modelo: Some("Intel(R) Core(TM) i5".to_string()),
                    nucleos: Some(4),
                    threads: 8,
                },
                memoria_total_kib: 16 * 1024 * 1024,
                swap_total_kib: 2 * 1024 * 1024,
                disco_livre_kib: 100 * 1024 * 1024,
                discos: vec![Disco {
                    nome: "nvme0n1".to_string(),
                    tamanho_kib: 500 * 1024 * 1024,
                    modelo: Some("MODELO-SERIE-123".to_string()),
                    rotacional: false,
                    removivel: false,
                }],
                placas_de_video: vec![PlacaDeVideo {
                    fabricante: "Intel".to_string(),
                    id_do_fabricante: "0x8086".to_string(),
                    id_do_dispositivo: "0x5917".to_string(),
                    driver: Some("i915".to_string()),
                }],
            },
            pacotes: vec![BancoDePacotes {
                banco: "dpkg".to_string(),
                pacotes: vec![Pacote {
                    nome: "pacote-secreto".to_string(),
                    versao: "1.0".to_string(),
                }],
            }],
            servicos: Some(vec![
                servico("cron.service", "active"),
                servico("user@1000.service", "active"),
                servico("backup@pessoa-secreta.service", "failed"),
                servico("parado.service", "inactive"),
            ]),
            rede: Rede {
                interfaces: vec![
                    interface("lo", "loopback", "00:00:00:00:00:01", "127.0.0.1/8"),
                    interface("enp3s0", "cabo", "aa:bb:cc:dd:ee:01", "192.168.77.10/24"),
                    interface(
                        "wlx00c0cafe0102",
                        "sem fio",
                        "00:c0:ca:fe:01:02",
                        "10.99.88.77/16",
                    ),
                ],
                rota_padrao: Some(RotaPadrao {
                    interface: "enp3s0".to_string(),
                    gateway: Some("192.168.77.1".to_string()),
                }),
                dns: vec!["9.9.9.9".to_string()],
            },
            avisos: vec!["aviso-secreto".to_string()],
        }
    }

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
    fn f045_reconhece_um_arquivo_de_inventario() {
        let gravado = serde_json::to_vec(&inventario_sensivel()).unwrap();
        assert!(e_um_inventario(&gravado));
        for outro in [
            &b""[..],
            b"minhas notas",
            b"{}",
            b"{\"formato\": 1}",
            b"[1]",
        ] {
            assert!(
                !e_um_inventario(outro),
                "{:?}",
                String::from_utf8_lossy(outro)
            );
        }
    }

    // F-041 AC-1: o os-release que não é UTF-8.
    #[test]
    fn f041_os_release_que_nao_e_utf8_nao_derruba_o_inventario() {
        // Achado 3 da auditoria de 2026-12-02: um byte inválido fazia a
        // leitura falhar, e o inventário inteiro saía com erro.
        let pasta = crate::arquivos::testes::Pasta::nova("os-release-latin1");
        let caminho = pasta.0.join("os-release");
        fs::write(&caminho, b"ID=distro\nPRETTY_NAME=\"Distr\xe3o\"\n").unwrap();
        let texto = ler_texto(&caminho).unwrap();
        let distro = interpretar_os_release(&texto);
        assert_eq!(distro.id, "distro");
        assert_eq!(distro.nome, "Distr\u{FFFD}o");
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
                nome: "brahm".to_string(),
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
