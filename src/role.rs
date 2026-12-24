// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! O formato do rolê (F-010, F-018): os tipos do manifesto `role.toml`, a
//! validação que recusa o que foge do formato (F-011) e o esquema em JSON
//! Schema gerado desses mesmos tipos (D-031, D-039). Quem chama é o `cli`,
//! e o rolê validado segue para o `executor`.
//!
//! A especificação está em `docs/specs/F-010-formato-do-role.md`. Os tipos
//! são a fonte única do formato: os comentários de documentação deles
//! viram a descrição de cada campo no esquema, por isso falam com quem
//! escreve um rolê. [`interpretar`] não toca em disco (fronteira 2 de
//! `docs/architecture.md`); só [`ler`] abre o arquivo.

use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// A versão do formato que este `bora` entende. Um manifesto de outra
/// versão é recusado com uma mensagem que diz as duas.
pub const FORMATO: u32 = 1;

/// O nome do manifesto dentro da pasta de um rolê.
pub const NOME_DO_MANIFESTO: &str = "role.toml";

/// O maior manifesto aceito. Cabe o maior conteúdo de arquivo com folga, e
/// impede que um arquivo enorme pare a máquina antes da validação.
pub const LIMITE_DO_MANIFESTO: u64 = 2 * 1024 * 1024;

/// O maior conteúdo de um passo `arquivo`.
pub const LIMITE_DO_CONTEUDO: usize = 1024 * 1024;

/// Um rolê: um roteiro reversível que deixa a máquina pronta para um uso
/// (D-002). Cada passo sabe aplicar, conferir e desfazer o que muda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Rolê do Linux para todos os rolês")]
pub struct Manifesto {
    /// A versão do formato deste manifesto. Hoje só existe a 1.
    #[schemars(range(min = 1, max = 1))]
    pub formato: u32,
    /// O identificador do rolê: letras minúsculas sem acento, números e
    /// hífens, até 40 caracteres, como `pronto-para-estudar`.
    #[schemars(
        length(min = 1, max = 40),
        regex(pattern = r"^[a-z0-9]+(-[a-z0-9]+)*$")
    )]
    pub id: String,
    /// O nome para mostrar, numa linha de até 60 caracteres.
    #[schemars(length(min = 1, max = 60))]
    pub nome: String,
    /// A descrição resumida, numa linha de até 120 caracteres.
    #[schemars(length(min = 1, max = 120))]
    pub resumo: String,
    /// A descrição completa: o que o rolê faz, como e por quê. Pode ter
    /// várias linhas, até 10 000 caracteres.
    #[schemars(length(min = 1, max = 10000))]
    pub descricao: String,
    /// As distros em que o rolê foi validado (aplicado, conferido e
    /// desfeito numa máquina limpa). Em outra distro o `bora` recusa o
    /// rolê, e `bora ajustar` o adapta com a ajuda de uma IA. Só fica
    /// vazia num rolê criado com uma IA, que ninguém validou ainda.
    #[schemars(length(max = 50))]
    pub distros: Vec<DistroValidada>,
    /// A marca de um rolê adaptado ou criado com a ajuda de uma IA e não
    /// validado: as distros para as quais ele foi feito. Quem a escreve é o
    /// `bora`, ao gravar. Um rolê com a marca só é aplicado nessas distros,
    /// porque mudou desde que as de `distros` foram validadas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 50))]
    pub adaptado_para: Vec<DistroValidada>,
    /// Quem testou o rolê nas distros de `distros` e responde por ele, numa
    /// linha de até 60 caracteres. Quem o escreve é o `bora promover`; os
    /// rolês do catálogo ficam sem ele.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = 60))]
    pub responsavel: Option<String>,
    /// O que a máquina precisa ter para receber o rolê.
    pub requisitos: Requisitos,
    /// Os passos, na ordem em que são aplicados. O desfazer roda na ordem
    /// contrária.
    #[schemars(length(min = 1, max = 200))]
    pub passos: Vec<Passo>,
}

/// Uma distro, como o `os-release` a descreve.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DistroValidada {
    /// O `ID` do `os-release`, como `ubuntu`, `debian`, `fedora` ou `arch`.
    pub id: String,
    /// O `VERSION_ID` do `os-release`, como `24.04`. Fica de fora nas
    /// distros de lançamento contínuo, como o Arch, e então vale qualquer
    /// versão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub versao: Option<String>,
}

/// O que a máquina precisa ter (F-017).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Requisitos {
    /// As arquiteturas aceitas, como o `uname -m` as escreve: `x86_64`.
    pub arquiteturas: Vec<String>,
    /// A memória total mínima, em mebibytes. Zero quando não importa.
    #[serde(default)]
    pub memoria_mib: u64,
    /// O espaço livre mínimo na raiz do sistema, em mebibytes. Zero quando
    /// não importa.
    #[serde(default)]
    pub disco_mib: u64,
}

/// Um passo do rolê. O campo `tipo` diz qual é, e cada tipo sabe aplicar,
/// conferir e desfazer o que faz (D-040).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "tipo", rename_all = "lowercase")]
pub enum Passo {
    /// Instala pacotes. Desfazer remove só os que este passo instalou.
    Pacotes(PassoPacotes),
    /// Escreve um arquivo. Desfazer devolve o arquivo que existia antes, ou
    /// apaga o que o passo criou.
    Arquivo(PassoArquivo),
    /// Roda comandos, sem shell, que o próprio passo diz como conferir e
    /// desfazer.
    Comando(PassoComando),
}

/// Os pacotes de um passo, com o nome em cada gerenciador, porque o mesmo
/// programa muda de nome entre as famílias de distro (D-032).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PassoPacotes {
    /// O que o passo faz, numa linha, para a revisão antes de aplicar.
    pub descricao: String,
    /// Os nomes no apt (Debian e Ubuntu).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub apt: Vec<String>,
    /// Os nomes no dnf (Fedora).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dnf: Vec<String>,
    /// Os nomes no pacman (Arch Linux).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pacman: Vec<String>,
    /// Quando o passo vale; sem ele, vale sempre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quando: Option<Quando>,
}

/// Um arquivo que o passo escreve. O `bora` nunca segue um link simbólico
/// no caminho (D-010).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PassoArquivo {
    /// O que o passo faz, numa linha, para a revisão antes de aplicar.
    pub descricao: String,
    /// O caminho absoluto, ou começando por `~/` para a pasta pessoal de
    /// quem chamou o `bora` com sudo. Sem `.` nem `..`.
    pub caminho: String,
    /// O conteúdo inteiro do arquivo, até 1 MiB.
    pub conteudo: String,
    /// As permissões, em octal: `0o644` se ficar de fora. Nada acima de
    /// `0o777`.
    #[serde(default = "modo_padrao")]
    #[schemars(range(max = 0o777))]
    pub modo: u32,
    /// Quando o passo vale; sem ele, vale sempre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quando: Option<Quando>,
}

fn modo_padrao() -> u32 {
    0o644
}

/// Comandos que o passo roda como root, cada um como uma lista: o programa
/// e os argumentos. Nenhum passa por um shell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PassoComando {
    /// O que o passo faz, numa linha, para a revisão antes de aplicar.
    pub descricao: String,
    /// O comando que aplica.
    #[schemars(length(min = 1, max = 101))]
    pub aplicar: Vec<String>,
    /// O comando que confere: sair com 0 quer dizer que está aplicado.
    #[schemars(length(min = 1, max = 101))]
    pub conferir: Vec<String>,
    /// O comando que desfaz. Precisa dar certo mesmo se o aplicar parou no
    /// meio.
    #[schemars(length(min = 1, max = 101))]
    pub desfazer: Vec<String>,
    /// Quando o passo vale; sem ele, vale sempre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quando: Option<Quando>,
}

/// Quando um passo vale (D-049). Cada lista que vem restringe: o passo só
/// vale se o desktop escolhido está em `desktop` e a distro da máquina está
/// em `distros`. Uma lista que fica de fora não restringe nada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Quando {
    /// Os desktops para os quais o passo foi escolhido.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub desktop: Vec<Desktop>,
    /// As distros em que o passo vale, com a mesma regra de `distros` do
    /// rolê: sem `versao`, qualquer versão.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub distros: Vec<DistroValidada>,
}

/// Para qual desktop os aplicativos de um passo foram escolhidos (D-049).
/// O `bora` descobre o desktop da máquina e pergunta se a pessoa prefere
/// aplicativos feitos para ele; quem não prefere, ou usa outro desktop ou
/// um gerenciador de janelas como o niri, fica com `outro`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Desktop {
    /// O GNOME: aplicativos em GTK4 e libadwaita.
    Gnome,
    /// O KDE Plasma: aplicativos em Qt6.
    Plasma,
    /// Sem preferência: os aplicativos mais populares.
    Outro,
}

impl Desktop {
    /// O nome para mostrar.
    pub fn nome(self) -> &'static str {
        match self {
            Self::Gnome => "GNOME",
            Self::Plasma => "Plasma",
            Self::Outro => "nenhum em especial",
        }
    }

    /// Os desktops com aplicativos próprios entre as sessões instaladas,
    /// pelo nome do arquivo `.desktop` de `/usr/share/xsessions` e
    /// `/usr/share/wayland-sessions`, sem a extensão. O Ubuntu chama a
    /// sessão do GNOME de `ubuntu`.
    pub fn das_sessoes(sessoes: &[String]) -> Vec<Desktop> {
        let mut achados = Vec::new();
        for sessao in sessoes {
            let desktop = if sessao.starts_with("gnome") || sessao.starts_with("ubuntu") {
                Self::Gnome
            } else if sessao.starts_with("plasma") {
                Self::Plasma
            } else {
                continue;
            };
            if !achados.contains(&desktop) {
                achados.push(desktop);
            }
        }
        achados
    }
}

impl DistroValidada {
    /// Diz se esta entrada vale para a distro dada.
    fn serve(&self, id: &str, versao: Option<&String>) -> bool {
        self.id == id && self.versao.as_ref().is_none_or(|v| Some(v) == versao)
    }
}

impl Passo {
    /// Quando o passo vale.
    pub fn quando(&self) -> Option<&Quando> {
        match self {
            Self::Pacotes(p) => p.quando.as_ref(),
            Self::Arquivo(a) => a.quando.as_ref(),
            Self::Comando(c) => c.quando.as_ref(),
        }
    }

    /// Diz se o passo vale na distro e com o desktop dados.
    fn vale(&self, distro_id: &str, versao: Option<&String>, desktop: Desktop) -> bool {
        self.quando().is_none_or(|quando| {
            (quando.desktop.is_empty() || quando.desktop.contains(&desktop))
                && (quando.distros.is_empty()
                    || quando.distros.iter().any(|d| d.serve(distro_id, versao)))
        })
    }
}

/// O gerenciador de pacotes de uma família de distro (D-032).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gerenciador {
    Apt,
    Dnf,
    Pacman,
}

impl Gerenciador {
    /// Acha o gerenciador pelo `ID` da distro e, se ele não disser, pelo
    /// `ID_LIKE`, na ordem em que a distro lista. `None` para uma família
    /// que o `bora` ainda não conhece.
    pub fn da_distro(id: &str, parecida_com: &[String]) -> Option<Self> {
        std::iter::once(id)
            .chain(parecida_com.iter().map(String::as_str))
            .find_map(|id| match id {
                "debian" | "ubuntu" => Some(Self::Apt),
                "fedora" | "rhel" | "centos" => Some(Self::Dnf),
                "arch" => Some(Self::Pacman),
                _ => None,
            })
    }

    /// O nome como aparece no manifesto: `apt`, `dnf` ou `pacman`.
    pub fn nome(self) -> &'static str {
        match self {
            Self::Apt => "apt",
            Self::Dnf => "dnf",
            Self::Pacman => "pacman",
        }
    }
}

impl PassoPacotes {
    /// Os pacotes do passo no gerenciador dado; vazio quando o rolê não os
    /// diz para ele.
    pub fn do_gerenciador(&self, gerenciador: Gerenciador) -> &[String] {
        match gerenciador {
            Gerenciador::Apt => &self.apt,
            Gerenciador::Dnf => &self.dnf,
            Gerenciador::Pacman => &self.pacman,
        }
    }
}

/// O que o rolê precisa saber da máquina para dizer se serve nela (F-017).
/// O `cli` monta a partir do inventário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maquina {
    pub distro_id: String,
    pub distro_versao: Option<String>,
    pub arquitetura: String,
    pub memoria_mib: u64,
    pub disco_livre_mib: u64,
    pub gerenciador: Option<Gerenciador>,
}

/// Diz se o rolê aceita a distro da máquina: as da marca, num rolê marcado
/// como não validado, ou as validadas (D-062).
pub fn aceita_a_distro(manifesto: &Manifesto, maquina: &Maquina) -> bool {
    let distros = if manifesto.adaptado_para.is_empty() {
        &manifesto.distros
    } else {
        &manifesto.adaptado_para
    };
    distros
        .iter()
        .any(|distro| distro.serve(&maquina.distro_id, maquina.distro_versao.as_ref()))
}

/// Diz o que impede o rolê nesta máquina, uma frase por pendência; vazio
/// quando a máquina serve (F-017).
///
/// Um rolê não validado para a distro é recusado, menos quando ele tem a
/// marca de adaptado com uma IA para ela (D-062). Quem adapta e marca é o
/// `bora ajustar` (F-050).
pub fn conferir_maquina(role: &Role, maquina: &Maquina) -> Vec<String> {
    let manifesto = role.manifesto();
    let mut pendencias = Vec::new();
    if !aceita_a_distro(manifesto, maquina) {
        let (distros, feito) = if manifesto.adaptado_para.is_empty() {
            (&manifesto.distros, "validado em")
        } else {
            (&manifesto.adaptado_para, "adaptado só para")
        };
        let aqui = match &maquina.distro_versao {
            Some(versao) => format!("{} {versao}", maquina.distro_id),
            None => maquina.distro_id.clone(),
        };
        pendencias.push(format!(
            "o rolê foi {feito} {}, e esta máquina é {aqui}",
            nomes_das_distros(distros)
        ));
    }
    let requisitos = &manifesto.requisitos;
    if !requisitos.arquiteturas.contains(&maquina.arquitetura) {
        pendencias.push(format!(
            "o rolê pede a arquitetura {}, e esta máquina é {}",
            requisitos.arquiteturas.join(" ou "),
            maquina.arquitetura
        ));
    }
    if maquina.memoria_mib < requisitos.memoria_mib {
        pendencias.push(format!(
            "o rolê pede {} MiB de memória, e esta máquina tem {} MiB",
            requisitos.memoria_mib, maquina.memoria_mib
        ));
    }
    if maquina.disco_livre_mib < requisitos.disco_mib {
        pendencias.push(format!(
            "o rolê pede {} MiB livres em /, e há {} MiB",
            requisitos.disco_mib, maquina.disco_livre_mib
        ));
    }
    for (i, passo) in manifesto.passos.iter().enumerate() {
        let Passo::Pacotes(pacotes) = passo else {
            continue;
        };
        // Um passo de outra distro não vale aqui e não precisa dos nomes
        // deste gerenciador. O desktop ainda não foi escolhido: os passos
        // de todos contam.
        let de_outra_distro = passo.quando().is_some_and(|quando| {
            !quando.distros.is_empty()
                && !quando
                    .distros
                    .iter()
                    .any(|d| d.serve(&maquina.distro_id, maquina.distro_versao.as_ref()))
        });
        if de_outra_distro {
            continue;
        }
        match maquina.gerenciador {
            None => {
                pendencias
                    .push("o bora não conhece o gerenciador de pacotes desta distro".to_string());
                break;
            }
            Some(gerenciador) if pacotes.do_gerenciador(gerenciador).is_empty() => {
                pendencias.push(format!(
                    "o passo {} não diz os pacotes para o {}",
                    i + 1,
                    gerenciador.nome()
                ));
            }
            Some(_) => {}
        }
    }
    pendencias
}

/// Um rolê que passou pela validação. Só [`interpretar`] e [`ler`] criam
/// um, e por isso quem recebe um `Role` pode confiar no formato
/// (fronteira 3 de `docs/architecture.md`).
///
/// O segundo campo é o desktop escolhido por [`Role::para`], quando o rolê
/// depende dele; o registro o guarda para o `conferir` (B-014).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role(Manifesto, Option<Desktop>);

impl Role {
    /// O manifesto validado.
    pub fn manifesto(&self) -> &Manifesto {
        &self.0
    }

    /// O desktop escolhido por [`Role::para`], quando o rolê depende dele.
    pub fn desktop(&self) -> Option<Desktop> {
        self.1
    }

    /// Diz se algum passo depende do desktop, e então vale perguntar à
    /// pessoa (D-049).
    pub fn depende_do_desktop(&self) -> bool {
        self.0
            .passos
            .iter()
            .any(|passo| passo.quando().is_some_and(|q| !q.desktop.is_empty()))
    }

    /// O rolê só com os passos que valem nesta distro e com este desktop
    /// (D-049). É ele que vai para a revisão, o executor e o registro, e a
    /// numeração dos passos é a dele.
    pub fn para(&self, distro_id: &str, versao: Option<&String>, desktop: Desktop) -> Role {
        let mut manifesto = self.0.clone();
        manifesto
            .passos
            .retain(|passo| passo.vale(distro_id, versao, desktop));
        Role(manifesto, self.depende_do_desktop().then_some(desktop))
    }

    /// O mesmo rolê com outra situação: as distros validadas, a marca de não
    /// validado e o responsável, que só o `bora` escreve (D-062, D-064).
    /// Quem passa um valor que não veio de um rolê confere o resultado com
    /// [`validar`].
    pub fn com_situacao(
        mut self,
        distros: Vec<DistroValidada>,
        adaptado_para: Vec<DistroValidada>,
        responsavel: Option<String>,
    ) -> Role {
        self.0.distros = distros;
        self.0.adaptado_para = adaptado_para;
        self.0.responsavel = responsavel;
        self
    }

    /// A soma do conteúdo do rolê. O registro a guarda para o `bora
    /// promover` saber que o rolê do arquivo é o que rodou (F-055).
    pub fn soma(&self) -> String {
        soma(em_toml(&self.0).as_bytes())
    }
}

/// Por que um rolê foi recusado.
#[derive(Debug)]
pub enum ErroDoRole {
    /// O arquivo não pôde ser lido.
    Leitura { caminho: PathBuf, causa: io::Error },
    /// O arquivo passa do tamanho aceito.
    Grande { caminho: PathBuf },
    /// O texto não é TOML, ou não tem a forma do manifesto. A mensagem do
    /// leitor de TOML diz a linha e o campo.
    Forma(String),
    /// O manifesto é de uma versão do formato que este `bora` não conhece.
    Formato(u32),
    /// A forma está certa, mas valores fogem das regras. Vêm todos de uma
    /// vez, para a pessoa corrigir tudo numa volta.
    Problemas(Vec<String>),
}

impl fmt::Display for ErroDoRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Leitura { caminho, causa } => {
                write!(f, "não consegui ler {}: {causa}", caminho.display())
            }
            Self::Grande { caminho } => write!(
                f,
                "{} passa de {} MiB, o maior manifesto aceito",
                caminho.display(),
                LIMITE_DO_MANIFESTO / 1024 / 1024
            ),
            Self::Forma(mensagem) => write!(f, "o manifesto foge do formato: {mensagem}"),
            Self::Formato(versao) => write!(
                f,
                "o manifesto é do formato {versao}, e este bora só conhece o formato {FORMATO}"
            ),
            Self::Problemas(problemas) => {
                write!(f, "o manifesto foge das regras do formato:")?;
                for problema in problemas {
                    write!(f, "\n  - {problema}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for ErroDoRole {}

/// Lê o rolê de uma pasta (procura o `role.toml` dentro dela) ou do próprio
/// manifesto, e valida.
///
/// Falha quando o arquivo não abre, passa de [`LIMITE_DO_MANIFESTO`] ou foge
/// do formato; o erro diz o que corrigir.
pub fn ler(caminho: &Path) -> Result<Role, ErroDoRole> {
    if caminho.is_dir() {
        interpretar(&ler_texto(&caminho.join(NOME_DO_MANIFESTO))?)
    } else {
        interpretar(&ler_texto(caminho)?)
    }
}

/// Lê um arquivo de texto em UTF-8 de até [`LIMITE_DO_MANIFESTO`]. O
/// `ajuste` lê a resposta de um modelo por aqui, com o mesmo limite.
pub fn ler_texto(caminho: &Path) -> Result<String, ErroDoRole> {
    let leitura = |causa| ErroDoRole::Leitura {
        caminho: caminho.to_path_buf(),
        causa,
    };
    let arquivo = fs::File::open(caminho).map_err(leitura)?;
    // Lê um byte além do limite para saber se passou, sem ler o resto.
    let mut bytes = Vec::new();
    arquivo
        .take(LIMITE_DO_MANIFESTO + 1)
        .read_to_end(&mut bytes)
        .map_err(leitura)?;
    if bytes.len() as u64 > LIMITE_DO_MANIFESTO {
        return Err(ErroDoRole::Grande {
            caminho: caminho.to_path_buf(),
        });
    }
    String::from_utf8(bytes)
        .map_err(|_| ErroDoRole::Forma(format!("{} não está em UTF-8", caminho.display())))
}

/// A soma SHA-256 em hexadecimal minúsculo.
pub fn soma(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A distro da máquina, como um rolê a cita.
pub fn distro_da_maquina(maquina: &Maquina) -> DistroValidada {
    DistroValidada {
        id: maquina.distro_id.clone(),
        versao: maquina.distro_versao.clone(),
    }
}

/// Os nomes das distros numa linha, como `ubuntu 24.04, arch`.
pub fn nomes_das_distros(distros: &[DistroValidada]) -> String {
    let nomes: Vec<String> = distros
        .iter()
        .map(|d| match &d.versao {
            Some(versao) => format!("{} {versao}", d.id),
            None => d.id.clone(),
        })
        .collect();
    nomes.join(", ")
}

/// O aviso de um rolê com a marca de feito com uma IA e não validado
/// (D-062); `None` para um rolê sem a marca.
pub fn aviso_de_nao_validado(manifesto: &Manifesto) -> Option<String> {
    if manifesto.adaptado_para.is_empty() {
        return None;
    }
    let feito = if manifesto.distros.is_empty() {
        "criado"
    } else {
        "adaptado"
    };
    Some(format!(
        "NÃO VALIDADO: {feito} com a ajuda de uma IA para {}. Ninguém testou este rolê ali.",
        nomes_das_distros(&manifesto.adaptado_para)
    ))
}

/// Interpreta e valida o texto de um manifesto.
///
/// A forma (campos, tipos, campo desconhecido) é conferida pelo leitor de
/// TOML com os tipos deste módulo; as regras de cada valor, por
/// [`validar`]. Não toca em disco.
pub fn interpretar(texto: &str) -> Result<Role, ErroDoRole> {
    // O formato é lido antes do resto, para um manifesto de uma versão nova
    // ganhar a mensagem certa em vez de "campo desconhecido".
    #[derive(Deserialize)]
    struct SoOFormato {
        formato: Option<u32>,
    }
    if let Ok(SoOFormato {
        formato: Some(versao),
    }) = toml::from_str::<SoOFormato>(texto)
        && versao != FORMATO
    {
        return Err(ErroDoRole::Formato(versao));
    }
    let manifesto: Manifesto =
        toml::from_str(texto).map_err(|erro| ErroDoRole::Forma(erro.to_string()))?;
    let problemas = validar(&manifesto);
    if problemas.is_empty() {
        Ok(Role(manifesto, None))
    } else {
        Err(ErroDoRole::Problemas(problemas))
    }
}

/// O esquema do manifesto em JSON Schema, gerado dos tipos deste módulo.
/// É o que um autor de rolê, ou o prompt do `ajuste` (F-050), usa para saber a
/// forma de cada campo. As regras de valor ficam em [`validar`] e na
/// especificação.
pub fn esquema() -> String {
    let esquema = schemars::schema_for!(Manifesto);
    // Serializar um valor JSON que acabou de ser gerado não falha.
    let mut texto = serde_json::to_string_pretty(&esquema).unwrap_or_default();
    texto.push('\n');
    texto
}

/// Escreve o manifesto em TOML, sempre da mesma forma: é o texto do prompt,
/// da diferença mostrada à pessoa e do arquivo gravado (F-050, F-053).
///
/// Ler o resultado dá o mesmo manifesto. Cada tipo é aberto com todos os
/// campos pelo nome, para um campo novo do formato não compilar sem passar
/// por aqui: um campo esquecido sumiria da revisão da pessoa.
pub fn em_toml(manifesto: &Manifesto) -> String {
    let Manifesto {
        formato,
        id,
        nome,
        resumo,
        descricao,
        distros,
        adaptado_para,
        responsavel,
        requisitos:
            Requisitos {
                arquiteturas,
                memoria_mib,
                disco_mib,
            },
        passos,
    } = manifesto;
    // Uma distro por linha: a diferença mostra só a que mudou.
    let por_linha = |distros: &[DistroValidada]| -> String {
        distros
            .iter()
            .map(|d| format!("    {},\n", distro_em_toml(d)))
            .collect()
    };
    let distros = por_linha(distros);
    let marca = if adaptado_para.is_empty() {
        String::new()
    } else {
        format!("adaptado_para = [\n{}]\n", por_linha(adaptado_para))
    };
    let mut texto = format!(
        "formato = {formato}\nid = {}\nnome = {}\nresumo = {}\ndescricao = {}\ndistros = [\n{distros}]\n{marca}requisitos = {{ arquiteturas = {}, memoria_mib = {memoria_mib}, disco_mib = {disco_mib} }}\n",
        aspas(id),
        aspas(nome),
        aspas(resumo),
        aspas(descricao),
        lista_em_toml(arquiteturas),
    );
    if let Some(nome) = responsavel {
        texto.push_str(&format!("responsavel = {}\n", aspas(nome)));
    }
    for passo in passos {
        texto.push_str("\n[[passos]]\n");
        // Cada campo do passo numa linha, como `nome = valor`.
        let mut campo = |nome: &str, valor: String| {
            texto.push_str(&format!("{nome} = {valor}\n"));
        };
        let quando = match passo {
            Passo::Pacotes(PassoPacotes {
                descricao,
                apt,
                dnf,
                pacman,
                quando,
            }) => {
                campo("tipo", aspas("pacotes"));
                campo("descricao", aspas(descricao));
                for (nome, pacotes) in [("apt", apt), ("dnf", dnf), ("pacman", pacman)] {
                    if !pacotes.is_empty() {
                        // Um pacote por linha: a diferença mostra só o
                        // pacote que mudou.
                        let linhas: String = pacotes
                            .iter()
                            .map(|p| format!("    {},\n", aspas(p)))
                            .collect();
                        campo(nome, format!("[\n{linhas}]"));
                    }
                }
                quando
            }
            Passo::Arquivo(PassoArquivo {
                descricao,
                caminho,
                conteudo,
                modo,
                quando,
            }) => {
                campo("tipo", aspas("arquivo"));
                campo("descricao", aspas(descricao));
                campo("caminho", aspas(caminho));
                campo("conteudo", aspas(conteudo));
                campo("modo", format!("0o{modo:o}"));
                quando
            }
            Passo::Comando(PassoComando {
                descricao,
                aplicar,
                conferir,
                desfazer,
                quando,
            }) => {
                campo("tipo", aspas("comando"));
                campo("descricao", aspas(descricao));
                campo("aplicar", lista_em_toml(aplicar));
                campo("conferir", lista_em_toml(conferir));
                campo("desfazer", lista_em_toml(desfazer));
                quando
            }
        };
        if let Some(Quando { desktop, distros }) = quando {
            let mut partes = Vec::new();
            if !desktop.is_empty() {
                let nomes: Vec<&str> = desktop
                    .iter()
                    .map(|d| match d {
                        Desktop::Gnome => "\"gnome\"",
                        Desktop::Plasma => "\"plasma\"",
                        Desktop::Outro => "\"outro\"",
                    })
                    .collect();
                partes.push(format!("desktop = [{}]", nomes.join(", ")));
            }
            if !distros.is_empty() {
                let distros: Vec<String> = distros.iter().map(distro_em_toml).collect();
                partes.push(format!("distros = [{}]", distros.join(", ")));
            }
            campo("quando", format!("{{ {} }}", partes.join(", ")));
        }
    }
    texto
}

fn distro_em_toml(distro: &DistroValidada) -> String {
    let DistroValidada { id, versao } = distro;
    match versao {
        Some(versao) => format!("{{ id = {}, versao = {} }}", aspas(id), aspas(versao)),
        None => format!("{{ id = {} }}", aspas(id)),
    }
}

fn lista_em_toml(textos: &[String]) -> String {
    let textos: Vec<String> = textos.iter().map(|t| aspas(t)).collect();
    format!("[{}]", textos.join(", "))
}

/// Os caracteres sem desenho nenhum na tela que um rolê pode ter, como o
/// hífen opcional, os preenchimentos do coreano e as etiquetas do Unicode.
fn e_invisivel(letra: char) -> bool {
    matches!(
        letra,
        '\u{AD}'
            | '\u{34F}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180F}'
            | '\u{2060}'..='\u{206F}'
            | '\u{2800}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{E0000}'..='\u{E0FFF}'
    )
}

/// Um texto como string do TOML. Com quebra de linha, sai entre três aspas,
/// uma linha por linha, para dar para ler.
///
/// O que a tela esconderia sai como código: a tabulação, os caracteres de
/// controle, os de [`e_caractere_proibido`], os outros invisíveis e os
/// espaços que não são o comum. Assim a pessoa que revisa vê
/// que eles estão lá. Uma linha do texto que imita o começo de um passo
/// também sai com o colchete em código, para não parecer um passo.
fn aspas(texto: &str) -> String {
    let varias_linhas = texto.contains('\n');
    let mut saida = String::with_capacity(texto.len() + 8);
    let mut letras = texto.chars().peekable();
    while let Some(letra) = letras.next() {
        match letra {
            '\\' => saida.push_str("\\\\"),
            // Entre três aspas, uma aspa solta não precisa de barra; duas
            // seguidas, ou uma no fim, fechariam o texto.
            '"' if varias_linhas && letras.peek().is_some_and(|proxima| *proxima != '"') => {
                saida.push('"');
            }
            '"' => saida.push_str("\\\""),
            '\n' => saida.push('\n'),
            '\t' => saida.push_str("\\t"),
            letra
                if e_caractere_proibido(letra)
                    || (letra.is_whitespace() && letra != ' ')
                    || e_invisivel(letra) =>
            {
                saida.push_str(&format!("\\U{:08X}", u32::from(letra)));
            }
            letra => saida.push(letra),
        }
    }
    if varias_linhas {
        // O TOML ignora a quebra de linha logo depois das três aspas.
        let saida = format!("\n{saida}").replace("\n[[passos]]", "\n\\u005B[passos]]");
        format!("\"\"\"{saida}\"\"\"")
    } else {
        format!("\"{saida}\"")
    }
}

/// Confere as regras de cada valor e devolve a lista do que está errado,
/// vazia quando o manifesto está certo. As regras estão em
/// `docs/specs/F-010-formato-do-role.md`.
pub fn validar(manifesto: &Manifesto) -> Vec<String> {
    let mut problemas = Vec::new();
    let mut erro = |texto: String| problemas.push(texto);

    if !e_identificador(&manifesto.id, 40) {
        erro(format!(
            "id \"{}\": use de 1 a 40 letras minúsculas sem acento, números e hífens, sem hífen nas pontas nem dois seguidos",
            manifesto.id
        ));
    }
    linha("nome", &manifesto.nome, 60, &mut erro);
    linha("resumo", &manifesto.resumo, 120, &mut erro);
    texto_livre("descricao", &manifesto.descricao, 10_000, &mut erro);

    // Só um rolê marcado como não validado pode não ter distro validada.
    let sem_distro = manifesto.distros.is_empty() && manifesto.adaptado_para.is_empty();
    if sem_distro || manifesto.distros.len() > 50 {
        erro("distros: liste de 1 a 50 distros validadas".to_string());
    }
    if manifesto.adaptado_para.len() > 50 {
        erro("adaptado_para: liste até 50 distros".to_string());
    }
    if let Some(nome) = &manifesto.responsavel {
        linha("responsavel", nome, 60, &mut erro);
    }
    for (i, distro) in manifesto.adaptado_para.iter().enumerate() {
        validar_distro(&format!("adaptado_para[{i}]"), distro, &mut erro);
    }
    for (i, distro) in manifesto.distros.iter().enumerate() {
        validar_distro(&format!("distros[{i}]"), distro, &mut erro);
    }

    let arquiteturas = &manifesto.requisitos.arquiteturas;
    if arquiteturas.is_empty() {
        erro("requisitos.arquiteturas: liste ao menos uma, como \"x86_64\"".to_string());
    }
    for arquitetura in arquiteturas {
        if !e_palavra(arquitetura, "_") {
            erro(format!(
                "requisitos.arquiteturas: \"{arquitetura}\" não é um nome de arquitetura"
            ));
        }
    }

    if manifesto.passos.is_empty() || manifesto.passos.len() > 200 {
        erro("passos: o rolê precisa de 1 a 200 passos".to_string());
    }
    for (i, passo) in manifesto.passos.iter().enumerate() {
        validar_passo(&format!("passos[{i}]"), passo, &mut erro);
    }
    problemas
}

fn validar_passo(onde: &str, passo: &Passo, erro: &mut impl FnMut(String)) {
    if let Some(quando) = passo.quando() {
        if quando.desktop.is_empty() && quando.distros.is_empty() {
            erro(format!(
                "{onde}.quando: diga ao menos desktop ou distros, ou tire o quando"
            ));
        }
        for (i, distro) in quando.distros.iter().enumerate() {
            validar_distro(&format!("{onde}.quando.distros[{i}]"), distro, erro);
        }
    }
    match passo {
        Passo::Pacotes(pacotes) => {
            linha(&format!("{onde}.descricao"), &pacotes.descricao, 120, erro);
            let listas = [
                ("apt", &pacotes.apt),
                ("dnf", &pacotes.dnf),
                ("pacman", &pacotes.pacman),
            ];
            if listas.iter().all(|(_, lista)| lista.is_empty()) {
                erro(format!(
                    "{onde}: diga os pacotes de ao menos um gerenciador (apt, dnf ou pacman)"
                ));
            }
            for (gerenciador, lista) in listas {
                if lista.len() > 200 {
                    erro(format!(
                        "{onde}.{gerenciador}: no máximo 200 pacotes por passo"
                    ));
                }
                for nome in lista {
                    if !e_nome_de_pacote(nome) {
                        erro(format!(
                            "{onde}.{gerenciador}: \"{nome}\" não é um nome de pacote (letras, números e @._+-, começando por letra ou número)"
                        ));
                    }
                }
            }
        }
        Passo::Arquivo(arquivo) => {
            linha(&format!("{onde}.descricao"), &arquivo.descricao, 120, erro);
            if let Err(motivo) = conferir_caminho(&arquivo.caminho) {
                erro(format!(
                    "{onde}.caminho \"{}\": {motivo}",
                    arquivo.caminho.escape_debug()
                ));
            }
            if arquivo.conteudo.len() > LIMITE_DO_CONTEUDO {
                erro(format!("{onde}.conteudo passa de 1 MiB"));
            }
            if arquivo.modo > 0o777 {
                erro(format!(
                    "{onde}.modo 0o{:o}: nada acima de 0o777, sem setuid, setgid nem sticky",
                    arquivo.modo
                ));
            }
        }
        Passo::Comando(comando) => {
            linha(&format!("{onde}.descricao"), &comando.descricao, 120, erro);
            for (nome, argv) in [
                ("aplicar", &comando.aplicar),
                ("conferir", &comando.conferir),
                ("desfazer", &comando.desfazer),
            ] {
                if let Err(motivo) = conferir_comando(argv) {
                    erro(format!("{onde}.{nome}: {motivo}"));
                }
            }
        }
    }
}

/// O `id` e a `versao` de uma distro, com as letras do `os-release(5)`.
fn validar_distro(onde: &str, distro: &DistroValidada, erro: &mut impl FnMut(String)) {
    if !e_palavra(&distro.id, "._-") {
        erro(format!(
            "{onde}.id \"{}\" não é um ID de os-release",
            distro.id
        ));
    }
    if let Some(versao) = &distro.versao
        && !e_palavra(versao, "._~-")
    {
        erro(format!(
            "{onde}.versao \"{versao}\" não é um VERSION_ID de os-release"
        ));
    }
}

/// Um texto de uma linha, com tamanho e sem caractere de controle.
fn linha(campo: &str, texto: &str, limite: usize, erro: &mut impl FnMut(String)) {
    if texto.trim().is_empty() {
        erro(format!("{campo} está vazio"));
    } else if texto.chars().count() > limite {
        erro(format!("{campo} passa de {limite} caracteres"));
    } else if texto.chars().any(e_caractere_proibido) {
        erro(format!(
            "{campo} tem quebra de linha ou caractere de controle, e precisa ser uma linha só"
        ));
    }
}

/// Um texto de várias linhas: aceita quebra de linha e tabulação, e mais
/// nenhum caractere de controle.
fn texto_livre(campo: &str, texto: &str, limite: usize, erro: &mut impl FnMut(String)) {
    if texto.trim().is_empty() {
        erro(format!("{campo} está vazio"));
    } else if texto.chars().count() > limite {
        erro(format!("{campo} passa de {limite} caracteres"));
    } else if texto
        .chars()
        .any(|letra| letra != '\n' && letra != '\t' && e_caractere_proibido(letra))
    {
        erro(format!("{campo} tem caractere de controle"));
    }
}

/// Os caracteres que nunca vão para a tela: os de controle, que podem
/// mandar comandos ao terminal, e os invisíveis, de separação de linha e
/// de inversão da direção do texto, que escondem o que ele diz. O texto do rolê vem de fora (D-025).
pub fn e_caractere_proibido(letra: char) -> bool {
    letra.is_control()
        || matches!(
            letra,
            '\u{061C}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2066}'..='\u{2069}'
                | '\u{FEFF}'
        )
}

/// Diz se o texto serve de `id` de um rolê: a regra do campo `id` do
/// manifesto. O catálogo a usa para montar o endereço de um rolê.
pub fn e_id_de_role(texto: &str) -> bool {
    e_identificador(texto, 40)
}

/// `a-z`, `0-9` e hífens soltos no meio, com o tamanho dado: o mesmo que
/// o padrão do esquema, `^[a-z0-9]+(-[a-z0-9]+)*$`.
fn e_identificador(texto: &str, limite: usize) -> bool {
    !texto.is_empty()
        && texto.len() <= limite
        && !texto.starts_with('-')
        && !texto.ends_with('-')
        && !texto.contains("--")
        && texto
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Letras ASCII, números e os sinais dados, até 64 caracteres, começando
/// por letra ou número.
fn e_palavra(texto: &str, sinais: &str) -> bool {
    texto.len() <= 64
        && texto
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric())
        && texto
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || sinais.as_bytes().contains(&b))
}

/// O nome de um pacote no apt, no dnf ou no pacman. Maiúsculas valem,
/// porque o Fedora tem pacotes como `NetworkManager-tui`. Começar por letra ou
/// número impede que o nome vire uma opção do gerenciador, e terminar sem
/// hífen impede que o `apt-get install` leia "pacote-" como "remova o
/// pacote".
pub fn e_nome_de_pacote(nome: &str) -> bool {
    nome.len() <= 128
        && !nome.ends_with('-')
        && nome
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric())
        && nome
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"@._+-".contains(&b))
}

/// As regras do caminho de um passo `arquivo`: absoluto ou na pasta
/// pessoal, com nome de arquivo, e sem trecho vazio, `.` ou `..`, que
/// fariam o caminho escrito diferir do caminho revisado.
fn conferir_caminho(caminho: &str) -> Result<(), &'static str> {
    let resto = if let Some(resto) = caminho.strip_prefix("~/") {
        resto
    } else if let Some(resto) = caminho.strip_prefix('/') {
        resto
    } else {
        return Err("comece por / ou por ~/");
    };
    if caminho.len() > 4096 {
        return Err("passa de 4096 bytes");
    }
    if caminho.chars().any(e_caractere_proibido) {
        return Err("tem caractere de controle");
    }
    if resto.is_empty() || resto.ends_with('/') {
        return Err("falta o nome do arquivo no fim");
    }
    if resto
        .split('/')
        .any(|trecho| trecho.is_empty() || trecho == "." || trecho == "..")
    {
        return Err("tem trecho vazio, \".\" ou \"..\"");
    }
    Ok(())
}

/// As regras de um comando: o programa e até 100 argumentos, sem
/// caractere de controle (um NUL cortaria o argumento, e os outros
/// enganariam a revisão).
fn conferir_comando(argv: &[String]) -> Result<(), &'static str> {
    match argv.first() {
        None => Err("está vazio; escreva o programa e os argumentos numa lista"),
        Some(programa) if programa.trim().is_empty() => Err("o programa está vazio"),
        Some(_) if argv.len() > 101 => Err("passa de 100 argumentos"),
        Some(_) if argv.iter().any(|arg| arg.chars().any(e_caractere_proibido)) => {
            Err("tem caractere de controle")
        }
        Some(_) => Ok(()),
    }
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;

    /// Um manifesto certo, com um passo de cada tipo.
    pub(crate) const EXEMPLO: &str = r#"
formato = 1
id = "exemplo"
nome = "Exemplo"
resumo = "Um rolê pequeno para os testes"
descricao = """
Instala um editor, escreve um arquivo de configuração
e liga um serviço.
"""

[[distros]]
id = "ubuntu"
versao = "24.04"

[[distros]]
id = "arch"

[requisitos]
arquiteturas = ["x86_64"]
memoria_mib = 1024

[[passos]]
tipo = "pacotes"
descricao = "Instala o editor"
apt = ["vim"]
dnf = ["vim-enhanced"]
pacman = ["vim"]

[[passos]]
tipo = "arquivo"
descricao = "Configura o editor"
caminho = "~/.vimrc"
conteudo = "set number\n"
modo = 0o600

[[passos]]
tipo = "comando"
descricao = "Liga o serviço de horário"
aplicar = ["systemctl", "enable", "--now", "systemd-timesyncd"]
conferir = ["systemctl", "is-enabled", "systemd-timesyncd"]
desfazer = ["systemctl", "disable", "--now", "systemd-timesyncd"]
"#;

    fn problemas(texto: &str) -> Vec<String> {
        match interpretar(texto) {
            Err(ErroDoRole::Problemas(lista)) => lista,
            outro => panic!("esperava problemas de valor, veio {outro:?}"),
        }
    }

    #[test]
    fn f010_le_um_manifesto_com_os_tres_tipos_de_passo() {
        let role = interpretar(EXEMPLO).expect("o exemplo é válido");
        let manifesto = role.manifesto();
        assert_eq!(manifesto.id, "exemplo");
        assert_eq!(manifesto.distros.len(), 2);
        assert_eq!(manifesto.distros[1].versao, None);
        assert_eq!(manifesto.requisitos.disco_mib, 0);
        assert_eq!(manifesto.passos.len(), 3);
        match &manifesto.passos[1] {
            Passo::Arquivo(arquivo) => {
                assert_eq!(arquivo.caminho, "~/.vimrc");
                assert_eq!(arquivo.modo, 0o600);
            }
            outro => panic!("esperava arquivo, veio {outro:?}"),
        }
    }

    #[test]
    fn f011_campo_desconhecido_e_recusado_com_o_nome_dele() {
        let texto = EXEMPLO.replace("memoria_mib = 1024", "memoria_mib = 1024\nswap = 2");
        let erro = interpretar(&texto).unwrap_err().to_string();
        assert!(erro.contains("swap"), "{erro}");

        // Também dentro de um passo, onde o tipo decide os campos.
        let texto = EXEMPLO.replace("modo = 0o600", "modo = 0o600\ndono = \"root\"");
        let erro = interpretar(&texto).unwrap_err().to_string();
        assert!(erro.contains("dono"), "{erro}");
    }

    #[test]
    fn f011_tipo_de_passo_desconhecido_e_recusado() {
        let texto = EXEMPLO.replace("tipo = \"comando\"", "tipo = \"shell\"");
        assert!(matches!(interpretar(&texto), Err(ErroDoRole::Forma(_))));
    }

    #[test]
    fn f018_formato_de_outra_versao_diz_as_duas_versoes() {
        let texto = EXEMPLO.replace("formato = 1", "formato = 2\ncampo_novo = true");
        let erro = interpretar(&texto).unwrap_err();
        assert!(matches!(erro, ErroDoRole::Formato(2)));
        assert!(erro.to_string().contains("formato 2"));
        assert!(erro.to_string().contains("formato 1"));
    }

    #[test]
    fn f011_valores_errados_vem_todos_de_uma_vez() {
        let texto = EXEMPLO
            .replace("id = \"exemplo\"", "id = \"Exemplo!\"")
            .replace("apt = [\"vim\"]", "apt = [\"--force-yes\"]")
            .replace("~/.vimrc", "~/../.vimrc")
            .replace("modo = 0o600", "modo = 0o4755")
            .replace(
                "[\"systemctl\", \"is-enabled\", \"systemd-timesyncd\"]",
                "[]",
            );
        let lista = problemas(&texto);
        assert_eq!(lista.len(), 5, "{lista:#?}");
        assert!(lista[0].starts_with("id"));
        assert!(lista.iter().any(|p| p.contains("--force-yes")));
        assert!(lista.iter().any(|p| p.contains("\"..\"")));
        assert!(lista.iter().any(|p| p.contains("0o4755")));
        assert!(lista.iter().any(|p| p.starts_with("passos[2].conferir")));
    }

    #[test]
    fn f011_texto_que_vai_para_a_tela_nao_aceita_controle_nem_inversao() {
        // Um ESC pode mandar comandos ao terminal; o U+202E inverte o texto.
        let texto = EXEMPLO.replace("Um rolê pequeno", "Um rolê \\u001b[2J pequeno");
        assert!(problemas(&texto)[0].starts_with("resumo"));
        let texto = EXEMPLO.replace("Instala o editor", "Instala \\u202e o editor");
        assert!(problemas(&texto)[0].starts_with("passos[0].descricao"));
        // A descrição completa aceita quebra de linha, mas não NUL.
        let texto = EXEMPLO.replace("e liga um serviço.", "e liga \\u0000 um serviço.");
        assert!(problemas(&texto)[0].starts_with("descricao"));
    }

    #[test]
    fn f018_o_id_segue_o_padrao_do_esquema() {
        for certo in ["a", "pronto-para-estudar", "p2"] {
            assert!(e_identificador(certo, 40), "{certo}");
        }
        for errado in ["", "-a", "a-", "a--b", "A", "a_b"] {
            assert!(!e_identificador(errado, 40), "{errado:?}");
        }
    }

    #[test]
    fn f053_o_toml_escrito_volta_igual() {
        // F-050 AC-8: nada se perde nem muda entre o rolê e o texto que a
        // pessoa revisa, nem com o conteúdo mais estranho.
        let mut role = interpretar(EXEMPLO).unwrap();
        for conteudo in [
            "",
            "uma linha",
            "\n",
            "\n\n[[passos]]\ntipo = \"comando\"\n",
            "[[passos]]\n",
            "aspas \" \"\" \"\"\" \"\"\"\"\nfim\"",
            "fim com três\n\"\"\"",
            "C:\\pasta\\\n\\",
            "tab\t, cr\r\n, esc\u{1b}, del\u{7f}, nul\0, inversão\u{202e}, bom\u{feff}\n",
            "  recuo\n\tcom tab  \n",
            "nbsp\u{a0}, hífen opcional\u{ad}, etiqueta\u{e0041}\n",
        ] {
            let Passo::Arquivo(arquivo) = &mut role.0.passos[1] else {
                panic!("o passo 2 do exemplo é um arquivo");
            };
            arquivo.conteudo = conteudo.to_string();
            let texto = em_toml(role.manifesto());
            assert_eq!(interpretar(&texto).unwrap(), role, "{conteudo:?}\n{texto}");
            // Só o que a tela mostra, e três passos à vista.
            assert!(!texto.chars().any(|c| {
                c != '\n'
                    && (e_caractere_proibido(c) || matches!(c, '\u{a0}' | '\u{ad}' | '\u{e0041}'))
            }));
            assert_eq!(texto.lines().filter(|l| *l == "[[passos]]").count(), 3);
        }
        // O rolê do catálogo usa todos os campos, com `quando`.
        let oficial = interpretar(include_str!("../roles/pronto-para-estudar/role.toml")).unwrap();
        let texto = em_toml(oficial.manifesto());
        assert_eq!(interpretar(&texto).unwrap(), oficial);
        assert!(em_toml(interpretar(EXEMPLO).unwrap().manifesto()).contains("modo = 0o600\n"));
    }

    #[test]
    fn f011_caminhos_de_arquivo() {
        for certo in ["/etc/bora.conf", "~/.config/bora/x.toml", "/a b/ç"] {
            assert_eq!(conferir_caminho(certo), Ok(()), "{certo}");
        }
        for errado in [
            "relativo.txt",
            "~",
            "~/",
            "/",
            "/etc/",
            "/etc//x",
            "/etc/./x",
            "/etc/../x",
            "~user/x",
            "/etc/x\n",
        ] {
            assert!(conferir_caminho(errado).is_err(), "{errado:?}");
        }
    }

    #[test]
    fn f011_nomes_de_pacote() {
        for certo in [
            "vim",
            "g++",
            "python3.12",
            "lib32-glibc",
            "0ad",
            "gtk+3.0",
            "a@b",
            "NetworkManager-tui",
            "SDL2-devel",
        ] {
            assert!(e_nome_de_pacote(certo), "{certo}");
        }
        for errado in [
            "",
            "-y",
            "-Vim",
            "vim;rm",
            "vim tmux",
            "../x",
            "@x",
            ".x",
            "openssh-server-",
        ] {
            assert!(!e_nome_de_pacote(errado), "{errado:?}");
        }
    }

    #[test]
    fn f011_entrada_quebrada_nao_derruba_o_bora() {
        let quebradas = [
            "",
            "\u{0}\u{1}",
            "formato = \"um\"",
            "[[[",
            "formato = 1",
            "passos = 5",
            &EXEMPLO[..EXEMPLO.len() / 2],
            &"[a]\n".repeat(1000),
        ];
        for texto in quebradas {
            assert!(interpretar(texto).is_err(), "{texto:?}");
        }
    }

    const COM_QUANDO: &str = r#"
formato = 1
id = "desktops"
nome = "Desktops"
resumo = "Um passo por desktop"
descricao = "Testa o quando."
distros = [{ id = "ubuntu", versao = "24.04" }, { id = "ubuntu", versao = "26.04" }]
requisitos = { arquiteturas = ["x86_64"] }

[[passos]]
tipo = "pacotes"
descricao = "Sempre"
apt = ["firefox"]

[[passos]]
tipo = "pacotes"
descricao = "GNOME novo"
apt = ["papers"]
quando = { desktop = ["gnome"], distros = [{ id = "ubuntu", versao = "26.04" }] }

[[passos]]
tipo = "pacotes"
descricao = "GNOME no 24.04, ou sem preferência"
apt = ["evince"]
quando = { desktop = ["gnome", "outro"], distros = [{ id = "ubuntu", versao = "24.04" }] }

[[passos]]
tipo = "pacotes"
descricao = "Plasma"
apt = ["okular"]
quando = { desktop = ["plasma"] }
"#;

    fn descricoes(role: &Role) -> Vec<&str> {
        role.manifesto()
            .passos
            .iter()
            .map(|passo| match passo {
                Passo::Pacotes(p) => p.descricao.as_str(),
                _ => "",
            })
            .collect()
    }

    #[test]
    fn d049_o_role_para_a_maquina_so_tem_os_passos_que_valem() {
        let role = interpretar(COM_QUANDO).unwrap();
        assert!(role.depende_do_desktop());
        let v24 = Some("24.04".to_string());
        let v26 = Some("26.04".to_string());
        assert_eq!(
            descricoes(&role.para("ubuntu", v26.as_ref(), Desktop::Gnome)),
            ["Sempre", "GNOME novo"]
        );
        assert_eq!(
            descricoes(&role.para("ubuntu", v24.as_ref(), Desktop::Gnome)),
            ["Sempre", "GNOME no 24.04, ou sem preferência"]
        );
        assert_eq!(
            descricoes(&role.para("ubuntu", v26.as_ref(), Desktop::Plasma)),
            ["Sempre", "Plasma"]
        );
        assert_eq!(
            descricoes(&role.para("ubuntu", v26.as_ref(), Desktop::Outro)),
            ["Sempre"]
        );
        assert!(!interpretar(EXEMPLO).unwrap().depende_do_desktop());
    }

    #[test]
    fn d049_quando_vazio_ou_com_distro_errada_e_recusado() {
        let vazio = COM_QUANDO.replace("quando = { desktop = [\"plasma\"] }", "quando = {}");
        let erro = interpretar(&vazio).unwrap_err().to_string();
        assert!(erro.contains("passos[3].quando"), "{erro}");
        let errada = COM_QUANDO.replace(
            "quando = { desktop = [\"plasma\"] }",
            "quando = { distros = [{ id = \"a b\" }] }",
        );
        let erro = interpretar(&errada).unwrap_err().to_string();
        assert!(erro.contains("passos[3].quando.distros[0].id"), "{erro}");
        let desconhecido = COM_QUANDO.replace("\"plasma\"]", "\"xfce\"]");
        assert!(interpretar(&desconhecido).is_err());
    }

    #[test]
    fn d049_desktops_das_sessoes() {
        let sessoes =
            |nomes: &[&str]| -> Vec<String> { nomes.iter().map(|n| n.to_string()).collect() };
        assert_eq!(
            Desktop::das_sessoes(&sessoes(&["ubuntu", "ubuntu-xorg", "gnome"])),
            [Desktop::Gnome]
        );
        assert_eq!(
            Desktop::das_sessoes(&sessoes(&["plasma", "plasmax11", "gnome-wayland"])),
            [Desktop::Plasma, Desktop::Gnome]
        );
        assert!(Desktop::das_sessoes(&sessoes(&["niri", "hyprland", "sway"])).is_empty());
    }

    fn maquina() -> Maquina {
        Maquina {
            distro_id: "ubuntu".to_string(),
            distro_versao: Some("24.04".to_string()),
            arquitetura: "x86_64".to_string(),
            memoria_mib: 4096,
            disco_livre_mib: 10_000,
            gerenciador: Some(Gerenciador::Apt),
        }
    }

    #[test]
    fn f017_a_maquina_que_atende_nao_tem_pendencia() {
        let role = interpretar(EXEMPLO).unwrap();
        assert_eq!(conferir_maquina(&role, &maquina()), Vec::<String>::new());
        // O Arch do exemplo não tem versão: qualquer uma serve.
        let arch = Maquina {
            distro_id: "arch".to_string(),
            distro_versao: None,
            gerenciador: Some(Gerenciador::Pacman),
            ..maquina()
        };
        assert_eq!(conferir_maquina(&role, &arch), Vec::<String>::new());
    }

    #[test]
    fn f017_cada_requisito_que_falta_vira_uma_pendencia() {
        let role = interpretar(EXEMPLO).unwrap();
        let fraca = Maquina {
            distro_versao: Some("22.04".to_string()),
            arquitetura: "aarch64".to_string(),
            memoria_mib: 512,
            ..maquina()
        };
        let pendencias = conferir_maquina(&role, &fraca);
        assert_eq!(pendencias.len(), 3, "{pendencias:#?}");
        assert!(pendencias[0].contains("ubuntu 24.04, arch"));
        assert!(pendencias[0].contains("ubuntu 22.04"));
        assert!(pendencias[1].contains("aarch64"));
        assert!(pendencias[2].contains("1024 MiB"));
    }

    #[test]
    fn f017_passo_sem_pacotes_para_o_gerenciador_da_maquina() {
        let texto = EXEMPLO.replace("dnf = [\"vim-enhanced\"]\n", "");
        let role = interpretar(&texto).unwrap();
        let fedora = Maquina {
            distro_id: "fedora".to_string(),
            distro_versao: Some("43".to_string()),
            gerenciador: Some(Gerenciador::Dnf),
            ..maquina()
        };
        let pendencias = conferir_maquina(&role, &fedora);
        assert!(
            pendencias
                .iter()
                .any(|p| p == "o passo 1 não diz os pacotes para o dnf")
        );
    }

    #[test]
    fn f017_o_gerenciador_vem_do_id_ou_do_id_like() {
        let nada: Vec<String> = Vec::new();
        assert_eq!(
            Gerenciador::da_distro("debian", &nada),
            Some(Gerenciador::Apt)
        );
        assert_eq!(
            Gerenciador::da_distro("arch", &nada),
            Some(Gerenciador::Pacman)
        );
        let mint = vec!["ubuntu".to_string(), "debian".to_string()];
        assert_eq!(
            Gerenciador::da_distro("linuxmint", &mint),
            Some(Gerenciador::Apt)
        );
        let alma = vec![
            "rhel".to_string(),
            "centos".to_string(),
            "fedora".to_string(),
        ];
        assert_eq!(
            Gerenciador::da_distro("almalinux", &alma),
            Some(Gerenciador::Dnf)
        );
        assert_eq!(Gerenciador::da_distro("void", &nada), None);
    }

    #[test]
    fn f018_o_esquema_descreve_os_campos_e_os_tipos_de_passo() {
        let esquema: serde_json::Value =
            serde_json::from_str(&esquema()).expect("o esquema é JSON");
        let campos = &esquema["properties"];
        for campo in [
            "formato",
            "id",
            "nome",
            "resumo",
            "descricao",
            "distros",
            "requisitos",
            "passos",
        ] {
            assert!(campos.get(campo).is_some(), "falta {campo}");
        }
        assert_eq!(esquema["additionalProperties"], false);
        let texto = esquema.to_string();
        for tipo in ["\"pacotes\"", "\"arquivo\"", "\"comando\""] {
            assert!(texto.contains(tipo), "falta o tipo {tipo}");
        }
    }

    #[test]
    fn f018_o_esquema_publicado_esta_em_dia_com_o_codigo() {
        // O arquivo em docs/specs é o que um autor de rolê lê. Se este teste
        // falhar, rode `BORA_ATUALIZAR_ESQUEMA=1 cargo test f018` e confira
        // a diferença no pull request.
        let caminho = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/docs/specs/esquema-do-role.json"
        );
        if std::env::var_os("BORA_ATUALIZAR_ESQUEMA").is_some() {
            fs::write(caminho, esquema()).expect("gravar o esquema");
        }
        let publicado = fs::read_to_string(caminho).expect("o esquema publicado existe");
        assert_eq!(publicado, esquema());
    }

    #[test]
    fn f011_le_da_pasta_e_recusa_arquivo_grande() {
        let pasta = std::env::temp_dir().join(format!("bora-role-{}", std::process::id()));
        fs::create_dir_all(&pasta).unwrap();
        fs::write(pasta.join(NOME_DO_MANIFESTO), EXEMPLO).unwrap();
        assert!(ler(&pasta).is_ok());

        let grande = pasta.join("grande.toml");
        let arquivo = fs::File::create(&grande).unwrap();
        arquivo.set_len(LIMITE_DO_MANIFESTO + 1).unwrap();
        assert!(matches!(ler(&grande), Err(ErroDoRole::Grande { .. })));
        assert!(matches!(
            ler(&pasta.join("nao-existe")),
            Err(ErroDoRole::Leitura { .. })
        ));
        fs::remove_dir_all(&pasta).unwrap();
    }
}
