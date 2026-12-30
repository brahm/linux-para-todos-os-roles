// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! Os agentes de IA que o `bora` conhece (F-061 a F-063): como ligar cada
//! um ao servidor MCP e como rodar um deles numa caixa de areia, com o
//! prompt na entrada e a resposta na saída. Quem chama é o `cli`. A
//! especificação está em `docs/specs/F-060-mcp-e-agentes.md`.
//!
//! O agente lê texto que não é da pessoa (o rolê) e escreve o que quiser.
//! A caixa, feita com o bubblewrap (D-068), limita o estrago se alguém o
//! enganar: ele não vê os arquivos da pessoa, não vê os processos dela, e o
//! que escreve some no fim. A resposta volta como texto e só o `ajuste` a
//! lê (fronteira 6 de `docs/architecture.md`).

use std::ffi::OsString;
use std::fmt;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::arquivos;
use crate::role;

/// Um agente de IA conhecido.
pub struct Agente {
    /// O nome na linha de comando.
    pub nome: &'static str,
    /// Como ligar o servidor MCP a ele. `{bora}` vira o caminho do binário.
    configurar: &'static str,
    /// Como rodar o agente. `None` num que só funciona pelo MCP.
    chamada: Option<Chamada>,
}

/// Como mandar um prompt a um agente e receber só a resposta.
struct Chamada {
    programa: &'static str,
    /// As opções que respondem uma vez e saem, com as ferramentas do agente
    /// desligadas (F-063 AC-14).
    argumentos: &'static [&'static str],
    /// O prompt vai no fim dos argumentos, para quem não lê a entrada.
    prompt_no_argumento: bool,
    /// O login do agente, a partir da pasta pessoal. É o único arquivo que
    /// volta da caixa, quando o agente o renova.
    login: &'static str,
    /// O resto da configuração de que ele precisa para responder.
    configuracao: &'static [&'static str],
    /// As variáveis com as chaves e os endereços dele.
    variaveis: &'static [&'static str],
    /// Variáveis que o `bora` põe.
    ambiente: &'static [(&'static str, &'static str)],
}

/// As chaves dos agentes que aceitam mais de um serviço de IA.
const CHAVES: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "OPENAI_API_KEY",
    "OPENROUTER_API_KEY",
    "GEMINI_API_KEY",
];

/// Os agentes da D-006, com as opções das versões citadas em
/// `docs/specs/F-062-agentes.md`.
const AGENTES: &[Agente] = &[
    Agente {
        nome: "claude-code",
        configurar: "Rode:\n\n  claude mcp add --scope user bora -- {bora} mcp\n",
        chamada: Some(Chamada {
            programa: "claude",
            argumentos: &[
                "--print",
                "--tools",
                "",
                "--strict-mcp-config",
                "--safe-mode",
                "--no-session-persistence",
            ],
            prompt_no_argumento: false,
            login: ".claude/.credentials.json",
            configuracao: &[".claude.json", ".claude/settings.json"],
            variaveis: &[
                "ANTHROPIC_API_KEY",
                "ANTHROPIC_AUTH_TOKEN",
                "ANTHROPIC_BASE_URL",
                "CLAUDE_CODE_OAUTH_TOKEN",
            ],
            ambiente: &[],
        }),
    },
    Agente {
        nome: "claude-desktop",
        configurar: "\
No Claude Desktop, abra Settings, depois Developer, e clique em Edit Config.
O arquivo é o ~/.config/Claude/claude_desktop_config.json. Junte a ele:

  {
    \"mcpServers\": {
      \"bora\": { \"command\": \"{bora}\", \"args\": [\"mcp\"] }
    }
  }

Feche o Claude Desktop por completo e abra de novo.
",
        chamada: None,
    },
    Agente {
        nome: "chatgpt",
        configurar: "\
Rode, com o Codex, a ferramenta de terminal do ChatGPT:

  codex mcp add bora -- {bora} mcp

O aplicativo do ChatGPT para computador usa a mesma configuração. O ChatGPT
do navegador não alcança um servidor desta máquina: nele, use o copiar e
colar do bora ajustar.
",
        chamada: Some(Chamada {
            programa: "codex",
            argumentos: &[
                "exec",
                "--skip-git-repo-check",
                "--ephemeral",
                "--sandbox",
                "read-only",
                "--disable",
                "shell_tool",
                "-c",
                "web_search=\"disabled\"",
                "-",
            ],
            prompt_no_argumento: false,
            login: ".codex/auth.json",
            // Sem o config.toml: ele liga os servidores MCP da pessoa, que
            // são ferramentas, e o Codex não tem opção para pular só eles.
            configuracao: &[],
            variaveis: &["CODEX_API_KEY", "OPENAI_API_KEY"],
            ambiente: &[],
        }),
    },
    Agente {
        nome: "opencode",
        configurar: "Rode:\n\n  opencode mcp add bora -- {bora} mcp\n",
        chamada: Some(Chamada {
            programa: "opencode",
            // Um agente do bora, que nega tudo. A permissão geral não basta:
            // a de um agente da configuração da pessoa vale mais que ela.
            argumentos: &["run", "--pure", "--agent", "bora-sem-ferramentas"],
            prompt_no_argumento: false,
            login: ".local/share/opencode/auth.json",
            configuracao: &[
                ".config/opencode/opencode.json",
                ".config/opencode/opencode.jsonc",
            ],
            variaveis: CHAVES,
            ambiente: &[(
                "OPENCODE_CONFIG_CONTENT",
                r#"{"permission":{"*":"deny"},"agent":{"bora-sem-ferramentas":{"mode":"primary","permission":{"*":"deny"}}}}"#,
            )],
        }),
    },
    Agente {
        nome: "pi",
        configurar: "Rode:\n\n  pi mcp add bora --exposure direct -- {bora} mcp\n",
        chamada: Some(Chamada {
            programa: "pi",
            argumentos: &[
                "--print",
                "--no-tools",
                "--no-mcp",
                "--no-extensions",
                "--no-context-files",
                "--no-session",
            ],
            prompt_no_argumento: false,
            login: ".pi/agent/auth.json",
            configuracao: &[".pi/agent/settings.json", ".pi/agent/models.json"],
            variaveis: CHAVES,
            ambiente: &[],
        }),
    },
    Agente {
        nome: "hermes",
        configurar: "Rode:\n\n  hermes mcp add bora --command {bora} --args mcp\n",
        chamada: Some(Chamada {
            programa: "hermes",
            // O context_engine é um grupo de ferramentas vazio: o Hermes não
            // aceita uma lista vazia.
            argumentos: &[
                "--ignore-rules",
                "--toolsets",
                "context_engine",
                "--oneshot",
            ],
            prompt_no_argumento: true,
            login: ".hermes/auth.json",
            configuracao: &[".hermes/config.yaml", ".hermes/.env"],
            variaveis: CHAVES,
            ambiente: &[],
        }),
    },
];

/// Acha um agente pelo nome da linha de comando.
pub fn achar(nome: &str) -> Option<&'static Agente> {
    AGENTES.iter().find(|agente| agente.nome == nome)
}

/// Os nomes de todos os agentes, para a ajuda e os erros.
pub fn nomes() -> String {
    let nomes: Vec<&str> = AGENTES.iter().map(|agente| agente.nome).collect();
    nomes.join(", ")
}

/// Como ligar o servidor MCP deste `bora` ao agente (F-062).
pub fn como_configurar(agente: &Agente, bora: &Path) -> String {
    agente
        .configurar
        .replace("{bora}", &bora.display().to_string())
}

/// Por que o agente não respondeu.
#[derive(Debug)]
pub enum ErroDoAgente {
    /// O agente só funciona pelo MCP.
    SoPeloMcp(&'static str),
    /// O programa do agente não está no `PATH`.
    SemPrograma(&'static str),
    /// O programa está numa pasta que a caixa não mostra.
    ForaDaCaixa(PathBuf),
    SemBubblewrap,
    /// O sistema não deixou criar a caixa.
    CaixaRecusada(String),
    /// O agente rodou e falhou: o que ele disse.
    Falhou {
        programa: &'static str,
        disse: String,
    },
    Arquivo {
        caminho: PathBuf,
        causa: io::Error,
    },
    Resposta(role::ErroDoRole),
}

impl fmt::Display for ErroDoAgente {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SoPeloMcp(nome) => write!(
                f,
                "o {nome} só conversa com o bora pelo MCP. Veja como ligar: bora mcp --configurar {nome}"
            ),
            Self::SemPrograma(programa) => write!(
                f,
                "não achei o programa {programa}. Instale o agente e entre na conta dele antes"
            ),
            Self::ForaDaCaixa(caminho) => write!(
                f,
                "o agente está em {}, uma pasta que a caixa de areia não mostra. Use o agente pelo MCP: bora mcp --configurar NOME",
                caminho.display()
            ),
            Self::SemBubblewrap => write!(
                f,
                "o agente só roda numa caixa de areia, e falta o bubblewrap. Instale o pacote bubblewrap da sua distro e tente de novo"
            ),
            Self::CaixaRecusada(motivo) => write!(
                f,
                "o sistema não deixou criar a caixa de areia, e o bora não roda o agente fora dela: {motivo}\n\
                 No Ubuntu, falta liberar o bubblewrap no AppArmor:\n  \
                 sudo apt install apparmor-profiles\n  \
                 sudo cp /usr/share/apparmor/extra-profiles/bwrap-userns-restrict /etc/apparmor.d/\n  \
                 sudo apparmor_parser -r /etc/apparmor.d/bwrap-userns-restrict"
            ),
            Self::Falhou { programa, disse } => write!(f, "o {programa} falhou: {disse}"),
            Self::Arquivo { caminho, causa } => {
                write!(f, "não consegui usar {}: {causa}", caminho.display())
            }
            Self::Resposta(erro) => write!(f, "{erro}"),
        }
    }
}

impl std::error::Error for ErroDoAgente {}

/// O que voltou do agente.
#[derive(Debug)]
pub struct Resposta {
    pub texto: String,
    /// O login renovado que não deu para guardar, para a pessoa saber.
    pub aviso: Option<String>,
}

/// As pastas do sistema que a caixa mostra, só para leitura. As que não
/// existem são puladas. O `/etc` não entra inteiro, porque tem o nome da
/// máquina e a configuração dos serviços dela.
const DO_SISTEMA: &[&str] = &[
    "/usr",
    "/bin",
    "/sbin",
    "/lib",
    "/lib32",
    "/lib64",
    "/opt",
    "/nix/store",
    "/home/linuxbrew/.linuxbrew",
    "/etc/alternatives",
    "/etc/ca-certificates",
    "/etc/crypto-policies",
    "/etc/group",
    "/etc/ld.so.cache",
    "/etc/ld.so.conf",
    "/etc/ld.so.conf.d",
    "/etc/nsswitch.conf",
    "/etc/passwd",
    "/etc/pki",
    "/etc/resolv.conf",
    "/etc/ssl",
    // As regras que uma empresa impõe ao agente continuam valendo.
    "/etc/claude-code",
    "/etc/codex",
];

/// As pastas de programas dentro da pasta pessoal, também só para leitura.
/// É onde o instalador de cada agente, o npm e os gerenciadores de versão
/// do Node e do Python põem os programas. Nenhuma guarda login.
const PROGRAMAS_DA_PESSOA: &[&str] = &[
    ".local/bin",
    ".local/lib",
    ".local/share/claude",
    ".local/share/fnm",
    ".local/share/mise/installs",
    ".local/share/pnpm",
    ".local/share/uv/python",
    ".local/share/uv/tools",
    ".bun/bin",
    ".bun/install/global",
    ".codex/packages",
    ".hermes/hermes-agent",
    ".hermes/node",
    ".npm-global",
    ".nvm",
    ".opencode/bin",
    ".volta",
];

/// Variáveis de fora que não dizem nada sobre a pessoa e o agente usa.
const VARIAVEIS_COMUNS: &[&str] = &[
    "PATH",
    "LANG",
    "LC_ALL",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "NO_PROXY",
    "http_proxy",
    "https_proxy",
    "no_proxy",
];

/// Até quanto um arquivo de login ou de configuração pode ter.
const LIMITE_DO_LOGIN: usize = 16 * 1024 * 1024;

/// Manda o prompt ao agente, dentro da caixa, e devolve o que ele respondeu
/// (F-061, F-063). `casa` é a pasta pessoal, e `variavel` lê o ambiente.
pub fn pedir(
    agente: &Agente,
    prompt: &str,
    casa: &Path,
    variavel: impl Fn(&str) -> Option<OsString>,
) -> Result<Resposta, ErroDoAgente> {
    let chamada = agente
        .chamada
        .as_ref()
        .ok_or(ErroDoAgente::SoPeloMcp(agente.nome))?;
    let caminhos = variavel("PATH").unwrap_or_default();
    let programa = achar_programa(chamada.programa, &caminhos)
        .ok_or(ErroDoAgente::SemPrograma(chamada.programa))?;
    conferir_lugar(&programa, casa)?;
    let bwrap = achar_programa("bwrap", &caminhos).ok_or(ErroDoAgente::SemBubblewrap)?;

    let temporaria = Temporaria::nova(casa)?;
    let casa_falsa = temporaria.0.join("casa");
    criar_pasta(&casa_falsa)?;
    let login = copiar(casa, &casa_falsa, chamada.login)?;
    for arquivo in chamada.configuracao {
        copiar(casa, &casa_falsa, arquivo)?;
    }

    // A entrada e as saídas são arquivos fora da caixa. Assim nada trava
    // com um pipe cheio, por maior que seja o prompt ou a resposta.
    let (entrada, saida, erro) = (
        temporaria.0.join("prompt"),
        temporaria.0.join("saida"),
        temporaria.0.join("erro"),
    );
    let na_entrada = if chamada.prompt_no_argumento {
        ""
    } else {
        prompt
    };
    escrever_novo(&entrada, na_entrada.as_bytes())?;
    escrever_novo(&saida, b"")?;
    escrever_novo(&erro, b"")?;

    let mut comando = Command::new(&bwrap);
    comando
        .args(caixa(&casa_falsa, casa))
        .arg("--")
        .arg(&programa)
        .args(chamada.argumentos)
        .args(chamada.prompt_no_argumento.then_some(prompt))
        .env_clear()
        .env("HOME", casa)
        .envs(
            VARIAVEIS_COMUNS
                .iter()
                .chain(chamada.variaveis)
                .filter_map(|nome| Some((nome, variavel(nome)?))),
        )
        .envs(chamada.ambiente.iter().copied())
        .stdin(abrir(&entrada, false)?)
        .stdout(abrir(&saida, true)?)
        .stderr(abrir(&erro, true)?);
    let terminou = comando.status().map_err(|causa| ErroDoAgente::Arquivo {
        caminho: programa.clone(),
        causa,
    })?;

    // Antes de olhar se deu certo: um agente que falhou depois de renovar o
    // login já trocou o antigo no serviço.
    let aviso = login.and_then(|antes| {
        devolver_login(
            &antes,
            &casa_falsa.join(chamada.login),
            &casa.join(chamada.login),
        )
    });
    if !terminou.success() {
        let disse = final_do_texto(&erro)
            .or_else(|| final_do_texto(&saida))
            .unwrap_or_else(|| format!("{terminou}"));
        let disse = match aviso {
            Some(aviso) => format!("{disse}\n{aviso}"),
            None => disse,
        };
        return Err(if disse.starts_with("bwrap: ") {
            ErroDoAgente::CaixaRecusada(disse)
        } else {
            ErroDoAgente::Falhou {
                programa: chamada.programa,
                disse,
            }
        });
    }
    let texto = role::ler_texto(&saida).map_err(ErroDoAgente::Resposta)?;
    Ok(Resposta { texto, aviso })
}

/// Os argumentos do bubblewrap. A `casa_falsa` aparece no lugar da `casa`,
/// com o mesmo caminho, porque os programas instalados nela o guardam.
fn caixa(casa_falsa: &Path, casa: &Path) -> Vec<OsString> {
    // Tudo separado, menos a rede, que o agente usa para falar com o
    // modelo. A sessão nova impede que ele digite no terminal da pessoa.
    let mut argumentos: Vec<OsString> = [
        "--unshare-all",
        "--share-net",
        "--die-with-parent",
        "--new-session",
        "--hostname",
        "caixa",
        "--proc",
        "/proc",
        "--dev",
        "/dev",
        "--tmpfs",
        "/tmp",
    ]
    .map(OsString::from)
    .to_vec();
    let mut montar = |opcao: &str, de: &Path, em: &Path| {
        argumentos.extend([opcao.into(), de.into(), em.into()]);
    };
    for pasta in DO_SISTEMA {
        montar("--ro-bind-try", Path::new(pasta), Path::new(pasta));
    }
    montar("--bind", casa_falsa, casa);
    for pasta in PROGRAMAS_DA_PESSOA {
        let pasta = casa.join(pasta);
        montar("--ro-bind-try", &pasta, &pasta);
    }
    argumentos.extend(["--chdir".into(), casa.into()]);
    argumentos
}

/// Acha um programa nas pastas do `PATH`, só pelas de caminho inteiro.
fn achar_programa(nome: &str, caminhos: &OsString) -> Option<PathBuf> {
    std::env::split_paths(caminhos)
        .filter(|pasta| pasta.is_absolute())
        .map(|pasta| pasta.join(nome))
        .find(|caminho| caminho.is_file())
}

/// Confere que a caixa mostra o programa: o nome achado no `PATH` e o
/// arquivo de verdade, quando o primeiro é um link.
fn conferir_lugar(programa: &Path, casa: &Path) -> Result<(), ErroDoAgente> {
    let real = fs::canonicalize(programa).unwrap_or_else(|_| programa.to_path_buf());
    // A pasta pessoal também pode ser um link, como o /home do Silverblue.
    let casa_real = fs::canonicalize(casa).unwrap_or_else(|_| casa.to_path_buf());
    let a_vista = |caminho: &Path| {
        DO_SISTEMA.iter().any(|pasta| caminho.starts_with(pasta))
            || PROGRAMAS_DA_PESSOA.iter().any(|pasta| {
                caminho.starts_with(casa.join(pasta)) || caminho.starts_with(casa_real.join(pasta))
            })
    };
    match [programa, &real].into_iter().find(|c| !a_vista(c)) {
        Some(fora) => Err(ErroDoAgente::ForaDaCaixa(fora.to_path_buf())),
        None => Ok(()),
    }
}

/// A pasta de uma chamada, em `~/.cache/bora`, apagada no fim. Ela guarda
/// uma cópia do login do agente, e por isso só a pessoa a abre.
struct Temporaria(PathBuf);

impl Temporaria {
    fn nova(casa: &Path) -> Result<Self, ErroDoAgente> {
        const COMECO: &str = "agente-";
        let base = casa.join(".cache/bora");
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&base)
            .map_err(|causa| no_arquivo(&base, causa))?;
        // O caminho real, porque a leitura do login recusa qualquer link.
        let base = fs::canonicalize(&base).map_err(|causa| no_arquivo(&base, causa))?;
        // Um Ctrl+C mata o bora antes de apagar a pasta. A chamada seguinte
        // apaga as de processos que já terminaram, e a de um antigo que
        // tinha o mesmo número deste.
        let este = std::process::id().to_string();
        for entrada in fs::read_dir(&base).into_iter().flatten().flatten() {
            let nome = entrada.file_name();
            let processo = nome.to_str().and_then(|nome| nome.strip_prefix(COMECO));
            if processo.is_some_and(|pid| pid == este || !Path::new("/proc").join(pid).exists()) {
                let _ = fs::remove_dir_all(entrada.path());
            }
        }
        let pasta = base.join(format!("{COMECO}{este}"));
        criar_pasta(&pasta)?;
        Ok(Self(pasta))
    }
}

impl Drop for Temporaria {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn no_arquivo(caminho: &Path, causa: io::Error) -> ErroDoAgente {
    ErroDoAgente::Arquivo {
        caminho: caminho.to_path_buf(),
        causa,
    }
}

/// Cria uma pasta nova, com as de cima, que só a pessoa abre.
fn criar_pasta(pasta: &Path) -> Result<(), ErroDoAgente> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(pasta)
        .map_err(|causa| no_arquivo(pasta, causa))
}

/// Escreve um arquivo que ainda não existe, só para a pessoa.
fn escrever_novo(caminho: &Path, bytes: &[u8]) -> Result<(), ErroDoAgente> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(caminho)
        .and_then(|mut arquivo| arquivo.write_all(bytes))
        .map_err(|causa| no_arquivo(caminho, causa))
}

fn abrir(caminho: &Path, escrita: bool) -> Result<Stdio, ErroDoAgente> {
    OpenOptions::new()
        .read(!escrita)
        .write(escrita)
        .open(caminho)
        .map(|arquivo: File| Stdio::from(arquivo))
        .map_err(|causa| no_arquivo(caminho, causa))
}

/// Copia um arquivo da pasta pessoal para o mesmo lugar da falsa, e devolve
/// o que ele tinha. Um que não existe é pulado.
fn copiar(casa: &Path, falsa: &Path, arquivo: &str) -> Result<Option<Vec<u8>>, ErroDoAgente> {
    let origem = casa.join(arquivo);
    let bytes = match fs::read(&origem) {
        Ok(bytes) => bytes,
        Err(erro) if erro.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(causa) => return Err(no_arquivo(&origem, causa)),
    };
    let destino = falsa.join(arquivo);
    if let Some(pasta) = destino.parent() {
        criar_pasta(pasta)?;
    }
    escrever_novo(&destino, &bytes)?;
    Ok(Some(bytes))
}

/// Guarda o login que o agente renovou dentro da caixa (F-063 AC-15).
/// Devolve um aviso quando havia um novo e ele não pôde ser guardado.
///
/// O arquivo da caixa é escrito pelo agente. Ele é lido sem seguir link, que
/// poderia apontar para outro arquivo da pessoa, e precisa ser um objeto
/// JSON, a forma do login dos cinco.
fn devolver_login(antes: &[u8], da_caixa: &Path, original: &Path) -> Option<String> {
    let aviso = |motivo: String| {
        Some(format!(
            "o agente renovou o login dele, e não consegui guardar o novo em {}: {motivo}. Se ele pedir, entre na conta de novo",
            original.display()
        ))
    };
    let novo = match arquivos::ler(da_caixa, LIMITE_DO_LOGIN) {
        Ok(Some((novo, _))) => novo,
        // Apagado ou trocado por outra coisa: fica o login que a pessoa tem.
        _ => return None,
    };
    if novo == antes {
        return None;
    }
    if !serde_json::from_slice::<serde_json::Value>(&novo).is_ok_and(|json| json.is_object()) {
        return aviso("ele não é um JSON".to_string());
    }
    // O arquivo da pessoa, sim, pode ser um link para outra pasta dela.
    let original_real = match fs::canonicalize(original) {
        Ok(caminho) => caminho,
        Err(erro) => return aviso(erro.to_string()),
    };
    // Outra janela do agente pode ter renovado antes: a dela fica.
    if fs::read(&original_real).ok().as_deref() != Some(antes) {
        return None;
    }
    match arquivos::escrever(&original_real, &novo, 0o600, None) {
        Ok(()) => None,
        Err(erro) => aviso(erro.to_string()),
    }
}

/// As últimas linhas de um arquivo de saída; `None` quando está vazio.
fn final_do_texto(caminho: &Path) -> Option<String> {
    const LINHAS: usize = 10;
    let texto = String::from_utf8_lossy(&fs::read(caminho).ok()?).into_owned();
    let linhas: Vec<&str> = texto.trim().lines().collect();
    let fim = linhas[linhas.len().saturating_sub(LINHAS)..].join("\n");
    (!fim.is_empty()).then_some(fim)
}

#[cfg(test)]
mod testes {
    //! Os testes citam os critérios de `docs/specs/F-060-mcp-e-agentes.md`.
    //! Os da caixa precisam do bubblewrap instalado.

    use super::*;
    use crate::arquivos::testes::Pasta;
    use std::os::unix::fs::{PermissionsExt, symlink};

    /// Põe em `.local/bin` um Claude Code de mentira, com o login dele.
    fn casa_com_agente(nome: &str, script: &str) -> Pasta {
        // Estes testes criam processos: esperam a vez dos que usam a trava.
        let casa = Pasta::na_vez(nome);
        for (arquivo, texto, modo) in [
            (
                ".local/bin/claude",
                format!("#!/bin/sh\n{script}\n").as_str(),
                0o755,
            ),
            (".claude/.credentials.json", r#"{"token":"velho"}"#, 0o600),
            (".ssh/id_teste", "chave-secreta", 0o600),
        ] {
            let caminho = casa.0.join(arquivo);
            fs::create_dir_all(caminho.parent().unwrap()).unwrap();
            fs::write(&caminho, texto).unwrap();
            fs::set_permissions(&caminho, fs::Permissions::from_mode(modo)).unwrap();
        }
        casa
    }

    fn pedir_na(casa: &Path, prompt: &str) -> Result<Resposta, ErroDoAgente> {
        pedir(achar("claude-code").unwrap(), prompt, casa, |nome| {
            match nome {
                "PATH" => {
                    let sistema = std::env::var("PATH").unwrap_or_default();
                    Some(format!("{}/.local/bin:{sistema}", casa.display()).into())
                }
                "ANTHROPIC_API_KEY" => Some("chave-do-agente".into()),
                // O bora pergunta só pelo que o agente usa.
                "HTTP_PROXY" | "HTTPS_PROXY" => None,
                nome if VARIAVEIS_COMUNS.contains(&nome) => None,
                nome if nome.starts_with("ANTHROPIC_") || nome.starts_with("CLAUDE_") => None,
                nome => panic!("o bora leu a variável {nome}"),
            }
        })
    }

    fn login(casa: &Path) -> String {
        fs::read_to_string(casa.join(".claude/.credentials.json")).unwrap()
    }

    // F-063, F-060 AC-12 e AC-13: o agente lê o prompt e responde, e não vê os arquivos,
    // os processos, o nome da máquina nem o ambiente da pessoa.
    #[test]
    fn f063_a_caixa_esconde_a_pasta_pessoal_e_a_maquina() {
        let casa = casa_com_agente(
            "caixa",
            r#"
            echo "prompt: $(cat)"
            echo "chave: $ANTHROPIC_API_KEY"
            echo "ssh: $(cat "$HOME/.ssh/id_teste" 2>&1)"
            echo "nome: $(cat /proc/sys/kernel/hostname)"
            echo "etc: $(ls /etc/hostname /etc/shadow /run /var /home/outra 2>/dev/null)"
            echo "processos: $(ls -d /proc/[0-9]* | wc -l)"
            echo "ambiente: $(env | cut -d= -f1 | sort | tr '\n' ' ')"
            echo x >>"$0" || echo "programa só para leitura"
            echo x >"$HOME/lixo"
            "#,
        );
        let resposta = pedir_na(&casa.0, "olá\nmundo").unwrap();
        let texto = &resposta.texto;
        assert!(texto.contains("prompt: olá\nmundo\n"), "{texto}");
        assert!(texto.contains("chave: chave-do-agente\n"), "{texto}");
        assert!(!texto.contains("chave-secreta"), "{texto}");
        assert!(texto.contains("nome: caixa\n"), "{texto}");
        assert!(texto.contains("etc: \n"), "{texto}");
        assert!(texto.contains("programa só para leitura\n"), "{texto}");
        let processos = texto.split("processos: ").nth(1).unwrap();
        let processos: usize = processos.lines().next().unwrap().parse().unwrap();
        assert!(processos < 10, "{texto}");
        assert!(
            texto.contains("ambiente: ANTHROPIC_API_KEY HOME PATH PWD "),
            "{texto}"
        );
        assert!(resposta.aviso.is_none());
        // Nada do que ele escreveu fica, nem a pasta da chamada.
        assert!(!casa.0.join("lixo").exists());
        assert_eq!(fs::read_dir(casa.0.join(".cache/bora")).unwrap().count(), 0);
        assert_eq!(login(&casa.0), r#"{"token":"velho"}"#);
    }

    // F-063, F-060 AC-15: o login renovado volta, mesmo quando o agente falha depois; um
    // link ou um texto qualquer no lugar dele, não.
    #[test]
    fn f063_so_o_login_renovado_volta_da_caixa() {
        let caso = |nome: &str, script: &str| {
            let casa = casa_com_agente(nome, script);
            let resultado = pedir_na(&casa.0, "");
            (login(&casa.0), resultado)
        };
        let novo = r#"cd "$HOME/.claude"; echo '{"token":"novo"}' >n; mv n .credentials.json"#;
        let (login_novo, resultado) = caso("renova", &format!("{novo}; exit 1"));
        assert_eq!(login_novo, "{\"token\":\"novo\"}\n");
        assert!(resultado.is_err());

        let (ficou, resultado) = caso("lixo", r#"echo oi >"$HOME/.claude/.credentials.json""#);
        assert_eq!(ficou, r#"{"token":"velho"}"#);
        assert!(resultado.unwrap().aviso.unwrap().contains("não é um JSON"));
        // O aviso também chega quando o agente falha depois.
        let (_, resultado) = caso(
            "lixo-e-falha",
            r#"echo oi >"$HOME/.claude/.credentials.json"; exit 1"#,
        );
        let erro = resultado.unwrap_err().to_string();
        assert!(erro.contains("não é um JSON"), "{erro}");

        // O link apontaria, fora da caixa, para um arquivo da pessoa.
        let (ficou, resultado) = caso(
            "link",
            r#"cd "$HOME"; rm -r .claude; ln -s "$HOME/outra" .claude"#,
        );
        assert_eq!(ficou, r#"{"token":"velho"}"#);
        assert!(resultado.unwrap().aviso.is_none());
    }

    // F-063: a sobra de uma chamada que morreu não atrapalha a seguinte, nem
    // quando o processo novo repete o número do antigo.
    #[test]
    fn f063_a_sobra_de_outra_chamada_e_apagada() {
        let casa = casa_com_agente("sobra", "cat");
        let sobra = casa
            .0
            .join(format!(".cache/bora/agente-{}", std::process::id()));
        fs::create_dir_all(&sobra).unwrap();
        fs::write(sobra.join("prompt"), "velho").unwrap();
        assert_eq!(pedir_na(&casa.0, "novo").unwrap().texto, "novo");
        assert!(!sobra.exists());
    }

    // F-060 AC-9: a falha traz o que o agente disse.
    #[test]
    fn f061_a_falha_do_agente_mostra_o_que_ele_disse() {
        let casa = casa_com_agente("falha", "echo 'entre na sua conta' >&2; exit 3");
        let erro = pedir_na(&casa.0, "").unwrap_err().to_string();
        assert_eq!(erro, "o claude falhou: entre na sua conta");
    }

    // F-060 AC-14: cada agente é chamado com a opção dele que desliga as
    // ferramentas. O que a opção faz foi conferido com os programas de verdade
    // (docs/specs/F-062-agentes.md); aqui, que nenhuma se perde.
    #[test]
    fn f063_as_ferramentas_do_agente_ficam_desligadas() {
        for (nome, opcao) in [
            ("claude-code", &["--tools", ""][..]),
            ("claude-code", &["--strict-mcp-config"]),
            ("chatgpt", &["--disable", "shell_tool"]),
            ("chatgpt", &["-c", "web_search=\"disabled\""]),
            ("opencode", &["--agent", "bora-sem-ferramentas"]),
            ("pi", &["--no-tools"]),
            ("pi", &["--no-mcp"]),
            ("hermes", &["--toolsets", "context_engine"]),
        ] {
            let chamada = achar(nome).unwrap().chamada.as_ref().unwrap();
            assert!(
                chamada.argumentos.windows(opcao.len()).any(|a| a == opcao),
                "{nome}: {opcao:?}"
            );
        }
        // O OpenCode não tem a opção: a regra vai pelo ambiente.
        let opencode = achar("opencode").unwrap().chamada.as_ref().unwrap();
        assert!(opencode.ambiente.iter().any(|(nome, valor)| {
            *nome == "OPENCODE_CONFIG_CONTENT" && valor.contains(
                        r#""agent":{"bora-sem-ferramentas":{"mode":"primary","permission":{"*":"deny"}}}"#,
                    )
        }));
    }

    // F-060 AC-16: sem o bubblewrap, sem o programa ou com ele fora da vista da
    // caixa, nada roda.
    #[test]
    fn f063_sem_a_caixa_o_agente_nao_roda() {
        let casa = casa_com_agente("sem-caixa", "echo rodei");
        let claude = achar("claude-code").unwrap();
        let com_path = |caminhos: PathBuf| {
            pedir(claude, "", &casa.0, |nome| {
                (nome == "PATH").then(|| caminhos.clone().into())
            })
            .unwrap_err()
        };
        assert!(matches!(
            com_path(casa.0.join(".local/bin")),
            ErroDoAgente::SemBubblewrap
        ));
        assert!(matches!(
            com_path(casa.0.join("vazia")),
            ErroDoAgente::SemPrograma("claude")
        ));
        let fora = casa.0.join("projetos");
        fs::create_dir(&fora).unwrap();
        symlink(casa.0.join(".local/bin/claude"), fora.join("claude")).unwrap();
        assert!(matches!(com_path(fora), ErroDoAgente::ForaDaCaixa(_)));
        // Um bubblewrap que o sistema barra.
        let barrado = casa.0.join(".local/bin/bwrap");
        fs::write(
            &barrado,
            "#!/bin/sh\necho 'bwrap: setting up uid map: Permission denied' >&2\nexit 1\n",
        )
        .unwrap();
        fs::set_permissions(&barrado, fs::Permissions::from_mode(0o755)).unwrap();
        let erro = com_path(casa.0.join(".local/bin"));
        assert!(matches!(erro, ErroDoAgente::CaixaRecusada(_)));
        assert!(erro.to_string().contains("apparmor"), "{erro}");
    }

    // F-062, F-060 AC-10 e AC-11: cada agente da D-006 tem a configuração dele, com o
    // caminho do bora, e o Claude Desktop só vai pelo MCP.
    #[test]
    fn f062_cada_agente_tem_a_sua_configuracao() {
        for nome in [
            "claude-code",
            "claude-desktop",
            "chatgpt",
            "opencode",
            "pi",
            "hermes",
        ] {
            let agente = achar(nome).unwrap();
            let texto = como_configurar(agente, Path::new("/usr/local/bin/bora"));
            assert!(texto.contains("/usr/local/bin/bora"), "{texto}");
            assert!(texto.contains("mcp"), "{texto}");
            assert!(!texto.contains("{bora}"), "{texto}");
            assert!(nomes().contains(nome));
        }
        assert!(achar("outro").is_none());
        let erro = pedir(achar("claude-desktop").unwrap(), "", Path::new("/"), |_| {
            None
        })
        .unwrap_err();
        assert!(
            erro.to_string()
                .contains("bora mcp --configurar claude-desktop")
        );
    }
}
