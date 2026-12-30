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
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::agente::{self, Agente};
use crate::ajuste;
use crate::arquivos::Dono;
use crate::atualizacao::{self, Versao};
use crate::catalogo::{self, ErroDoCatalogo};
use crate::executor::{self, Contexto, Evento, SistemaReal};
use crate::inventario::{self, Completo, Resumo};
use crate::mcp::{self, Pedido};
use crate::menus;
use crate::role::{self, Desktop, Gerenciador, Maquina, Role};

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
    /// Mostra o inventário completo, grava-o num arquivo ou mostra o
    /// resumo que vai para a IA (F-040 a F-046, D-058).
    Inventario(ModoDoInventario),
    /// Mostra o esquema do rolê em JSON Schema (F-018).
    Esquema,
    /// Aplica o rolê (F-012): sem barra, o id de um rolê do catálogo; com
    /// barra, uma pasta ou um manifesto. `sim` pula a confirmação.
    Aplicar {
        caminho: PathBuf,
        sim: bool,
    },
    /// Confere o rolê do catálogo, da pasta ou do manifesto (F-013).
    Conferir {
        caminho: PathBuf,
    },
    /// Lista os rolês do catálogo (F-020, F-021).
    Lista,
    /// Mostra a descrição completa de um rolê do catálogo e se ele serve
    /// nesta máquina (F-021, F-023).
    Ver {
        id: String,
    },
    /// Verifica se existe versão nova do `bora` (F-025) e, sem
    /// `so_verificar`, troca o binário por ela, ou pela `versao` pedida
    /// (F-026).
    Atualizar {
        versao: Option<Versao>,
        so_verificar: bool,
    },
    /// Mostra o prompt que pede a uma IA o ajuste do rolê a esta máquina
    /// (F-050, F-052) ou, com a resposta num arquivo ou de um agente,
    /// valida, mostra a diferença e grava o rolê ajustado (F-051, F-053).
    Ajustar {
        caminho: PathBuf,
        modo: ModoDeAjustar,
    },
    /// Cria um rolê novo com a ajuda de uma IA (F-054).
    Criar(ModoDeCriar),
    /// Abre o servidor MCP para um agente de IA (F-060) ou, com o nome de
    /// um agente, mostra como ligá-lo ao servidor (F-062).
    Mcp {
        configurar: Option<String>,
    },
    /// Declara validado nesta distro um rolê feito com uma IA que rodou
    /// aqui, com quem o promove como responsável (F-055).
    Promover {
        caminho: PathBuf,
    },
    /// Desfaz a aplicação mais recente (F-014).
    Desfazer {
        sim: bool,
    },
    /// Abre o menu dos rolês de uma pasta, ou do catálogo quando não vem
    /// pasta (F-016, F-021).
    Menu {
        pasta: Option<PathBuf>,
    },
}

/// O que fazer com o inventário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModoDoInventario {
    /// Mostrar em texto, no terminal.
    Texto,
    /// Gravar em JSON no arquivo dado (F-045).
    Gravar(PathBuf),
    /// Mostrar em JSON o resumo sem dados sensíveis (F-046).
    Resumo,
}

/// De onde vem o rolê ajustado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModoDeAjustar {
    /// Só mostrar o prompt.
    Prompt,
    /// Ler a resposta do modelo deste arquivo.
    Resposta(PathBuf),
    /// Mandar o prompt ao agente com este nome (F-061).
    Agente(String),
}

/// Os lados da criação de um rolê.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModoDeCriar {
    /// Mostrar o prompt com o que a pessoa quer do rolê.
    Prompt(String),
    /// Ler a resposta do modelo deste arquivo.
    Resposta(PathBuf),
    /// Mandar o pedido ao agente com este nome (F-061).
    Agente { pedido: String, agente: String },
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
    /// O `bora atualizar` recebeu uma versão fora do formato das tags.
    VersaoInvalida(String),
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
            Self::VersaoInvalida(texto) => write!(
                f,
                "\"{texto}\" não é uma versão; use uma tag como v0.1.0 ou v0.1.0-teste.1"
            ),
        }
    }
}

impl std::error::Error for ErroDeUso {}

/// Descobre o comando a partir dos argumentos, sem o nome do programa.
///
/// Sem argumento nenhum, o comando é a ajuda. Os comandos aceitam o nome com
/// e sem acento, e a ajuda e a versão aceitam também as opções de costume
/// (`--help`, `-h`, `--version`, `-V`). `aplicar` e `desfazer` aceitam
/// `--sim` em qualquer posição, e `ajustar` e `criar`, `--agente NOME`.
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
    let mut agente = None;
    if matches!(nome.as_str(), "ajustar" | "criar")
        && let Some(i) = resto.iter().position(|arg| arg == "--agente")
    {
        resto.remove(i);
        if i == resto.len() {
            return Err(ErroDeUso::FaltaArgumento {
                comando: nome,
                falta: "o nome do agente depois de --agente",
            });
        }
        agente = Some(resto.remove(i));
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
        // O argumento seguinte, quando existe; a falta dele não é erro aqui.
        "inventario" | "inventário" => Comando::Inventario(match caminho("").ok() {
            None => ModoDoInventario::Texto,
            Some(arg) if arg == Path::new("--resumo") => ModoDoInventario::Resumo,
            Some(arg) if arg == Path::new("--gravar") => {
                ModoDoInventario::Gravar(caminho("o arquivo depois de --gravar")?)
            }
            Some(argumento) => {
                return Err(ErroDeUso::ArgumentoSobrando {
                    comando: nome,
                    argumento: argumento.to_string_lossy().into_owned(),
                });
            }
        }),
        "esquema" => Comando::Esquema,
        "aplicar" => Comando::Aplicar {
            caminho: caminho("o rolê")?,
            sim,
        },
        "conferir" => Comando::Conferir {
            caminho: caminho("o rolê")?,
        },
        "promover" => Comando::Promover {
            caminho: caminho("a pasta do rolê, como ./meu-role")?,
        },
        "ajustar" => Comando::Ajustar {
            caminho: caminho("o rolê")?,
            modo: match (caminho("").ok(), agente) {
                (None, None) => ModoDeAjustar::Prompt,
                (None, Some(agente)) => ModoDeAjustar::Agente(agente),
                // As duas opções juntas caem no erro de baixo.
                (Some(arg), None) if arg == Path::new("--resposta") => {
                    ModoDeAjustar::Resposta(caminho("o arquivo depois de --resposta")?)
                }
                (Some(argumento), _) => {
                    return Err(ErroDeUso::ArgumentoSobrando {
                        comando: nome,
                        argumento: argumento.to_string_lossy().into_owned(),
                    });
                }
            },
        },
        "mcp" => Comando::Mcp {
            configurar: match caminho("").ok() {
                None => None,
                Some(arg) if arg == Path::new("--configurar") => Some(
                    caminho("o nome do agente depois de --configurar")?
                        .to_string_lossy()
                        .into_owned(),
                ),
                Some(argumento) => {
                    return Err(ErroDeUso::ArgumentoSobrando {
                        comando: nome,
                        argumento: argumento.to_string_lossy().into_owned(),
                    });
                }
            },
        },
        "criar" => {
            const FALTA: &str = "o que o rolê deve fazer, como \"editar vídeo\"";
            let primeiro = caminho(FALTA)?.to_string_lossy().into_owned();
            Comando::Criar(if primeiro == "--resposta" && agente.is_none() {
                ModoDeCriar::Resposta(caminho("o arquivo depois de --resposta")?)
            } else if primeiro.starts_with('-') {
                return Err(ErroDeUso::ArgumentoSobrando {
                    comando: nome,
                    argumento: primeiro,
                });
            } else {
                // As aspas em volta do pedido são opcionais.
                let mut pedido = primeiro;
                for palavra in resto.by_ref() {
                    // Uma opção no meio é engano, e não parte do pedido.
                    if palavra.starts_with("--") {
                        return Err(ErroDeUso::ArgumentoSobrando {
                            comando: nome,
                            argumento: palavra,
                        });
                    }
                    pedido.push(' ');
                    pedido.push_str(&palavra);
                }
                if pedido.trim().is_empty() {
                    return Err(ErroDeUso::FaltaArgumento {
                        comando: nome,
                        falta: FALTA,
                    });
                }
                match agente {
                    None => ModoDeCriar::Prompt(pedido),
                    Some(agente) => ModoDeCriar::Agente { pedido, agente },
                }
            })
        }
        "desfazer" => Comando::Desfazer { sim },
        "lista" => Comando::Lista,
        "ver" => Comando::Ver {
            id: caminho("o id do rolê")?.to_string_lossy().into_owned(),
        },
        "atualizar" => match resto.next() {
            None => Comando::Atualizar {
                versao: None,
                so_verificar: false,
            },
            Some(arg) if arg == "--verificar" => Comando::Atualizar {
                versao: None,
                so_verificar: true,
            },
            Some(arg) => Comando::Atualizar {
                versao: Some(Versao::ler(&arg).ok_or(ErroDeUso::VersaoInvalida(arg))?),
                so_verificar: false,
            },
        },
        "menu" => Comando::Menu {
            pasta: resto.next().map(PathBuf::from),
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
        Comando::Ajuda
            | Comando::Versao
            | Comando::Esquema
            | Comando::Inventario(ModoDoInventario::Texto | ModoDoInventario::Resumo)
            | Comando::Lista
            | Comando::Ver { .. }
            | Comando::Ajustar {
                modo: ModoDeAjustar::Prompt,
                ..
            }
            | Comando::Mcp { .. }
            | Comando::Criar(ModoDeCriar::Prompt(_))
            | Comando::Atualizar {
                so_verificar: true,
                ..
            }
    );
    let resultado = match comando {
        Comando::Ajuda => write!(terminal.saida, "{}", ajuda()).map(|()| 0),
        Comando::Versao => writeln!(terminal.saida, "bora {VERSAO}").map(|()| 0),
        Comando::Esquema => write!(terminal.saida, "{}", role::esquema()).map(|()| 0),
        Comando::Inventario(modo) => inventario(terminal, modo),
        Comando::Aplicar { caminho, sim } => {
            lendo_o_role(terminal, &caminho, |t, role| aplicar(t, role, sim))
        }
        Comando::Conferir { caminho } => lendo_o_role(terminal, &caminho, conferir),
        Comando::Ajustar { caminho, modo } => {
            lendo_o_role(terminal, &caminho, |t, role| match modo {
                ModoDeAjustar::Prompt => prompt_de_ajuste(t, role, &caminho),
                ModoDeAjustar::Resposta(arquivo) => match ler_a_resposta(t, &arquivo) {
                    Some(ajustado) => ajustar(t, role, ajustado, CORRIGIR_NO_CHAT),
                    None => Ok(FALHOU),
                },
                ModoDeAjustar::Agente(nome) => {
                    let pedido = |m: &Maquina, r: &Resumo| texto_do_ajuste(role, m, r);
                    match perguntar_ao_agente(t, &nome, pedido)? {
                        Some(ajustado) => ajustar(t, role, ajustado, CORRIGIR_NO_AGENTE),
                        None => Ok(FALHOU),
                    }
                }
            })
        }
        Comando::Mcp { configurar: None } => servir_o_mcp(terminal),
        Comando::Mcp {
            configurar: Some(nome),
        } => configurar_o_mcp(terminal, &nome),
        Comando::Promover { caminho } => promover(terminal, &caminho),
        Comando::Criar(ModoDeCriar::Prompt(pedido)) => prompt_de_criacao(terminal, &pedido),
        Comando::Criar(ModoDeCriar::Resposta(arquivo)) => {
            match ler_a_resposta(terminal, &arquivo) {
                Some(criado) => criar(terminal, criado),
                None => Ok(FALHOU),
            }
        }
        Comando::Criar(ModoDeCriar::Agente { pedido, agente }) => {
            criar_com_agente(terminal, &pedido, &agente)
        }
        Comando::Desfazer { sim } => desfazer(terminal, sim),
        Comando::Lista => lista(terminal),
        Comando::Ver { id } => ver(terminal, &id),
        Comando::Menu { pasta: Some(pasta) } => menu_da_pasta(terminal, &pasta),
        Comando::Menu { pasta: None } => menu_do_catalogo(terminal),
        Comando::Atualizar {
            versao,
            so_verificar,
        } => atualizar(terminal, versao, so_verificar),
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

/// O id de um rolê do catálogo, quando o argumento é um: um texto sem
/// barra que segue a regra do id. Com barra (`./meu-role`, `roles/x`), o
/// argumento é uma pasta ou um manifesto. Assim uma pasta com o nome de um
/// rolê oficial nunca toma o lugar dele sem a pessoa pedir.
fn id_do_catalogo(caminho: &Path) -> Option<&str> {
    let texto = caminho.to_str()?;
    (!texto.contains('/') && role::e_id_de_role(texto)).then_some(texto)
}

/// Lê e valida o rolê, do catálogo ou do disco, e só então chama a
/// operação.
fn lendo_o_role(
    terminal: &mut Terminal,
    caminho: &Path,
    operacao: impl FnOnce(&mut Terminal, &Role) -> io::Result<u8>,
) -> io::Result<u8> {
    let lido = match id_do_catalogo(caminho) {
        Some(id) => do_catalogo(terminal, id).map_err(|erro| {
            if caminho.exists() {
                format!("{erro}\nPara usar a pasta {id} deste computador, escreva ./{id}")
            } else {
                erro
            }
        }),
        None => role::ler(caminho)
            .map_err(|erro| format!("o rolê de {} foi recusado: {erro}", caminho.display())),
    };
    match lido {
        Ok(role) => operacao(terminal, &role),
        Err(erro) => {
            terminal.avisar(&erro);
            Ok(FALHOU)
        }
    }
}

/// Baixa a lista e o rolê de id `id` do catálogo, já conferido.
fn do_catalogo(terminal: &mut Terminal, id: &str) -> Result<Role, String> {
    com_o_catalogo(terminal, |rede| {
        let lista = catalogo::baixar_lista(rede)?;
        let entrada = catalogo::procurar(&lista, id)?;
        catalogo::baixar_role(rede, entrada)
    })
}

/// Roda `operacao` com o `curl`. Se o `curl` não estiver instalado e o
/// `bora` rodar como root, instala o `curl` pelo gerenciador da distro e
/// tenta de novo (D-045); sem root, diz como resolver.
fn com_o_catalogo<T>(
    terminal: &mut Terminal,
    mut operacao: impl FnMut(&mut dyn catalogo::Rede) -> Result<T, ErroDoCatalogo>,
) -> Result<T, String> {
    match operacao(&mut catalogo::Curl::default()) {
        Err(ErroDoCatalogo::SemCurl) => {}
        outro => return outro.map_err(|erro| erro.to_string()),
    }
    let sem_curl = ErroDoCatalogo::SemCurl;
    if !inventario::e_root() {
        return Err(format!(
            "{sem_curl}. Instale o curl, ou rode o mesmo comando com sudo na frente para o bora instalá-lo"
        ));
    }
    let gerenciador = inventario::ler()
        .ok()
        .and_then(|i| Gerenciador::da_distro(&i.distro.id, &i.distro.parecida_com))
        .ok_or_else(|| format!("{sem_curl}, e o bora não sabe instalar pacotes nesta distro"))?;
    // Na saída de erro, porque a saída pode ser o prompt do `ajustar`.
    terminal.avisar(&format!(
        "o curl não está instalado. Instalando com o {}...",
        gerenciador.nome()
    ));
    // Como root e sem conta de consulta: só o gerenciador de pacotes roda.
    let mut sistema = SistemaReal {
        consultar_como: None,
    };
    executor::instalar_o_curl(&mut sistema, gerenciador)
        .map_err(|erro| format!("{sem_curl}, e a instalação falhou: {erro}"))?;
    operacao(&mut catalogo::Curl::default()).map_err(|erro| erro.to_string())
}

/// Recusa a atualização numa arquitetura que não tem binário publicado.
fn so_x86_64(arquitetura: &str) -> Result<(), &'static str> {
    match arquitetura {
        "x86_64" => Ok(()),
        _ => Err(
            "as versões publicadas do bora são só para x86_64. Nesta máquina, atualize compilando o código, como o manual mostra.",
        ),
    }
}

/// Verifica se existe versão nova (F-025) e, a pedido, instala a mais nova
/// ou a versão dada (F-026). Uma versão dada é instalada mesmo quando não é
/// mais nova: é o jeito de voltar para uma versão anterior ou de testar uma
/// pré-versão.
fn atualizar(
    terminal: &mut Terminal,
    versao: Option<Versao>,
    so_verificar: bool,
) -> io::Result<u8> {
    // As versões publicadas só têm o binário x86_64 (D-047): noutra
    // arquitetura, ele trocaria um bora que roda por um que não roda,
    // e o --verificar mandaria instalar o que não serve.
    if let Err(aviso) = so_x86_64(std::env::consts::ARCH) {
        terminal.avisar(aviso);
        return Ok(FALHOU);
    }
    let atual = atualizacao::atual();
    let mut rede = catalogo::Curl::default();
    let versao = match versao {
        Some(versao) => versao,
        None => match atualizacao::verificar(&mut rede) {
            Ok(None) => {
                writeln!(terminal.saida, "Este bora ({atual}) é a versão mais nova.")?;
                return Ok(0);
            }
            Ok(Some(nova)) if so_verificar => {
                writeln!(
                    terminal.saida,
                    "Existe uma versão nova do bora: {nova} (esta é a {atual}).\nPara instalar: sudo bora atualizar"
                )?;
                return Ok(0);
            }
            Ok(Some(nova)) => nova,
            Err(erro) => {
                terminal.avisar(&format!("não consegui ver a versão mais nova: {erro}"));
                return Ok(FALHOU);
            }
        },
    };
    if !inventario::e_root() {
        terminal.avisar("a atualização troca o binário do bora, que só o root escreve. Rode com sudo: sudo bora atualizar");
        return Ok(FALHOU);
    }
    let destino = match atualizacao::este_binario() {
        Ok(destino) => destino,
        Err(erro) => {
            terminal.avisar(&format!("não achei o binário deste bora: {erro}"));
            return Ok(FALHOU);
        }
    };
    writeln!(
        terminal.saida,
        "Baixando o bora {versao} e conferindo a soma e a atestação de origem..."
    )?;
    match atualizacao::instalar(
        &mut rede,
        &mut atualizacao::Cosign,
        &versao,
        Path::new(atualizacao::PASTA_DE_TRABALHO),
        &destino,
    ) {
        Ok(()) => {
            writeln!(
                terminal.saida,
                "Pronto: {} agora é o bora {versao} (era o {atual}).",
                destino.display()
            )?;
            Ok(0)
        }
        Err(erro) => {
            terminal.avisar(&format!("a atualização não aconteceu: {erro}"));
            Ok(FALHOU)
        }
    }
}

/// Lista os rolês do catálogo (F-020, F-021).
fn lista(terminal: &mut Terminal) -> io::Result<u8> {
    let lista = match com_o_catalogo(terminal, |rede| catalogo::baixar_lista(rede)) {
        Ok(lista) => lista,
        Err(erro) => {
            terminal.avisar(&erro);
            return Ok(FALHOU);
        }
    };
    if lista.roles.is_empty() {
        writeln!(terminal.saida, "O catálogo ainda não tem nenhum rolê.")?;
        return Ok(0);
    }
    writeln!(terminal.saida, "Rolês do catálogo:\n")?;
    for entrada in &lista.roles {
        writeln!(
            terminal.saida,
            "  {}\n      {}: {}",
            entrada.id, entrada.nome, entrada.resumo
        )?;
    }
    writeln!(
        terminal.saida,
        "\nPara ler um: bora ver <id>. Para aplicar: sudo bora aplicar <id>."
    )?;
    Ok(0)
}

/// Mostra a descrição completa de um rolê do catálogo e se ele serve nesta
/// máquina (F-021, F-023).
fn ver(terminal: &mut Terminal, id: &str) -> io::Result<u8> {
    if !role::e_id_de_role(id) {
        terminal.avisar("o id de um rolê tem só letras minúsculas, números e hífens; \"bora lista\" mostra os que existem");
        return Ok(SAIDA_DE_USO);
    }
    match do_catalogo(terminal, id) {
        Ok(role) => {
            let pendencias = pendencias_da_maquina(&role);
            writeln!(terminal.saida, "{}", menus::descrever(&role, &pendencias))?;
            if !pendencias.is_empty() {
                writeln!(
                    terminal.saida,
                    "Para adaptá-lo com a ajuda de uma IA: bora ajustar {id}"
                )?;
            }
            Ok(0)
        }
        Err(erro) => {
            terminal.avisar(&erro);
            Ok(FALHOU)
        }
    }
}

/// Por que a máquina não serve para o rolê, vazio quando serve. Sem o
/// inventário, a descrição não pode dizer que a máquina serve.
fn pendencias_da_maquina(role: &Role) -> Vec<String> {
    match a_maquina() {
        Ok((maquina, _)) => role::conferir_maquina(role, &maquina),
        Err(erro) => vec![format!("não consegui olhar a máquina: {erro}")],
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

/// O rolê desta máquina, só com os passos que valem na distro e no desktop
/// escolhido (D-049). Um rolê que não depende do desktop não pergunta nada.
fn para_esta_maquina(
    terminal: &mut Terminal,
    role: &Role,
    maquina: &Maquina,
    sim: bool,
    sessoes: &[String],
) -> io::Result<Role> {
    let desktop = if role.depende_do_desktop() {
        escolher_desktop(terminal, sim, sessoes)?
    } else {
        Desktop::Outro
    };
    Ok(role.para(&maquina.distro_id, maquina.distro_versao.as_ref(), desktop))
}

/// Descobre o desktop pelas sessões instaladas e pergunta se a pessoa
/// prefere aplicativos feitos para ele (D-049). Sem GNOME nem Plasma, ou
/// quando a pessoa não prefere, fica `outro`, com os aplicativos mais
/// populares. Com `--sim`, um desktop só é aceito sem perguntar; com dois,
/// fica `outro`, porque não há como saber qual a pessoa usa.
/// `sessoes` são os nomes das sessões instaladas, de [`inventario::sessoes`].
fn escolher_desktop(terminal: &mut Terminal, sim: bool, sessoes: &[String]) -> io::Result<Desktop> {
    let achados = Desktop::das_sessoes(sessoes);
    let escolhido = match achados.as_slice() {
        [] => Desktop::Outro,
        [um] if sim => *um,
        [um] => {
            let pergunta = format!(
                "Esta máquina tem o {}. Prefere os aplicativos feitos para ele?",
                um.nome()
            );
            if menus::confirmar(terminal.entrada, terminal.saida, &pergunta)? {
                *um
            } else {
                Desktop::Outro
            }
        }
        _ if sim => Desktop::Outro,
        varios => {
            let mut opcoes: Vec<String> = varios
                .iter()
                .map(|d| format!("Aplicativos feitos para o {}", d.nome()))
                .collect();
            opcoes.push("Os aplicativos mais populares, sem preferência".to_string());
            match menus::escolher(
                terminal.entrada,
                terminal.saida,
                "Esta máquina tem mais de um desktop. Qual você prefere?",
                &opcoes,
            )? {
                Some(i) if i < varios.len() => varios[i],
                _ => Desktop::Outro,
            }
        }
    };
    if !achados.is_empty() {
        writeln!(
            terminal.saida,
            "Aplicativos escolhidos para o desktop: {}.\n",
            escolhido.nome()
        )?;
    }
    Ok(escolhido)
}

/// Se o `conferir` avisa que não leu o registro: só quando a leitura falhou,
/// o rolê depende do desktop (a pergunta vai voltar) e quem roda não é root.
/// Para o root, uma falha é um registro estragado, e o aviso mentiria.
fn avisar_do_registro(leitura_falhou: bool, depende_do_desktop: bool, e_root: bool) -> bool {
    leitura_falhou && depende_do_desktop && !e_root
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
    aplicar_com(
        terminal,
        role,
        sim,
        inventario::e_root(),
        &inventario::sessoes(),
    )
}

/// O [`aplicar`] com o root e as sessões instaladas dados, para os testes.
fn aplicar_com(
    terminal: &mut Terminal,
    role: &Role,
    sim: bool,
    e_root: bool,
    sessoes: &[String],
) -> io::Result<u8> {
    let (maquina, contexto) = match a_maquina() {
        Ok(maquina) => maquina,
        Err(erro) => {
            terminal.avisar(&format!("não consegui olhar a máquina: {erro}"));
            return Ok(FALHOU);
        }
    };
    // O root vem antes da pergunta do desktop, para ninguém responder à
    // toa e ouvir depois que precisava do sudo.
    if !e_root {
        terminal
            .avisar("aplicar muda o sistema e precisa de root: rode de novo com sudo na frente");
        return Ok(FALHOU);
    }
    let role = &para_esta_maquina(terminal, role, &maquina, sim, sessoes)?;
    let manifesto = role.manifesto();
    let pendencias = role::conferir_maquina(role, &maquina);
    if !pendencias.is_empty() {
        let lista: Vec<String> = pendencias.iter().map(|p| format!("\n  - {p}")).collect();
        terminal.avisar(&format!(
            "o rolê \"{}\" não pode ser aplicado nesta máquina:{}\nPara adaptá-lo com a ajuda de uma IA: bora ajustar <rolê>",
            manifesto.nome,
            lista.concat()
        ));
        return Ok(FALHOU);
    }

    writeln!(terminal.saida, "{}: {}\n", manifesto.nome, manifesto.resumo)?;
    if let Some(aviso) = role::aviso_de_nao_validado(manifesto) {
        writeln!(terminal.saida, "{aviso}\n")?;
    } else if let Some(nome) = &manifesto.responsavel {
        writeln!(terminal.saida, "Responsável por este rolê: {nome}\n")?;
    }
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
                 Para conferir: bora conferir <rolê>\n\
                 Para desfazer: sudo bora desfazer",
                manifesto.nome
            )?;
            if !manifesto.adaptado_para.is_empty() {
                writeln!(
                    terminal.saida,
                    "Se ele funcionar bem aqui, promova: sudo bora promover <rolê>"
                )?;
            }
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
    let (role, contexto) = match a_maquina() {
        Ok((maquina, contexto)) => {
            // O desktop da aplicação deste rolê que o desfazer voltaria,
            // para conferir o que foi aplicado sem perguntar de novo
            // (B-014). Sem aplicação, ou de outro rolê, pergunta.
            let pendente = executor::pendente(&contexto);
            if avisar_do_registro(
                pendente.is_err(),
                role.depende_do_desktop(),
                inventario::e_root(),
            ) {
                // Sem sudo, o registro (só do root) não abre: dizer por que
                // a pergunta volta, em vez de engolir o erro.
                writeln!(
                    terminal.saida,
                    "Não consegui ler o registro, que só o root lê. Com sudo bora conferir, o desktop vem da aplicação.\n"
                )?;
            }
            let aplicado = pendente
                .ok()
                .flatten()
                .filter(|(_, registro)| registro.role_id == role.manifesto().id)
                .and_then(|(_, registro)| registro.desktop);
            let role = match aplicado {
                Some(desktop) if role.depende_do_desktop() => {
                    writeln!(
                        terminal.saida,
                        "Aplicativos do desktop escolhido ao aplicar: {}.\n",
                        desktop.nome()
                    )?;
                    role.para(&maquina.distro_id, maquina.distro_versao.as_ref(), desktop)
                }
                _ => para_esta_maquina(terminal, role, &maquina, false, &inventario::sessoes())?,
            };
            (role, contexto)
        }
        Err(erro) => {
            terminal.avisar(&format!("não consegui olhar a máquina: {erro}"));
            return Ok(FALHOU);
        }
    };
    let conferencias = executor::conferir(&role, &contexto, &mut sistema(&contexto));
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
fn menu_da_pasta(terminal: &mut Terminal, pasta: &Path) -> io::Result<u8> {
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
    menu(terminal, &opcoes, |_, escolha| {
        let (caminho, lido) = &roles[escolha];
        match lido {
            Ok(role) => Ok(role.clone()),
            Err(erro) => Err(format!(
                "O rolê de {} foi recusado: {erro}",
                caminho.display()
            )),
        }
    })
}

/// O menu dos rolês do catálogo (F-016, F-021): a lista vem do catálogo, e
/// cada rolê é baixado e conferido quando a pessoa o escolhe.
fn menu_do_catalogo(terminal: &mut Terminal) -> io::Result<u8> {
    let lista = match com_o_catalogo(terminal, |rede| catalogo::baixar_lista(rede)) {
        Ok(lista) if lista.roles.is_empty() => {
            terminal.avisar("o catálogo ainda não tem nenhum rolê");
            return Ok(FALHOU);
        }
        Ok(lista) => lista,
        Err(erro) => {
            terminal.avisar(&erro);
            return Ok(FALHOU);
        }
    };
    let opcoes: Vec<String> = lista
        .roles
        .iter()
        .map(|entrada| format!("{}: {}", entrada.nome, entrada.resumo))
        .collect();
    menu(terminal, &opcoes, |terminal, escolha| {
        com_o_catalogo(terminal, |rede| {
            catalogo::baixar_role(rede, &lista.roles[escolha])
        })
    })
}

/// O laço dos menus: mostra as opções, obtém o rolê escolhido por `obter`,
/// mostra a descrição e oferece aplicar ou conferir.
fn menu(
    terminal: &mut Terminal,
    opcoes: &[String],
    mut obter: impl FnMut(&mut Terminal, usize) -> Result<Role, String>,
) -> io::Result<u8> {
    let mut ultimo = 0;
    while let Some(escolha) = menus::escolher(
        terminal.entrada,
        terminal.saida,
        "Rolês disponíveis:",
        opcoes,
    )? {
        let role = match obter(terminal, escolha) {
            Ok(role) => role,
            Err(erro) => {
                writeln!(terminal.saida, "\n{}", menus::limpar(&erro))?;
                continue;
            }
        };
        let pendencias = pendencias_da_maquina(&role);
        writeln!(terminal.saida, "\n{}", menus::descrever(&role, &pendencias))?;
        let acoes = ["Aplicar".to_string(), "Conferir".to_string()];
        ultimo = match menus::escolher(terminal.entrada, terminal.saida, "O que fazer?", &acoes)? {
            Some(0) => aplicar(terminal, &role, false)?,
            Some(_) => conferir(terminal, &role)?,
            None => ultimo,
        };
    }
    Ok(ultimo)
}

/// Mostra o prompt do ajuste, para a pessoa levar a um chat de IA (F-050,
/// F-052). `caminho` é o rolê como a pessoa o escreveu.
fn prompt_de_ajuste(terminal: &mut Terminal, role: &Role, caminho: &Path) -> io::Result<u8> {
    let passo_seguinte = format!("bora ajustar {} --resposta resposta.txt", caminho.display());
    let do_role = "\nLeva também o rolê inteiro, com o texto dos arquivos dele.";
    mostrar_prompt(terminal, &passo_seguinte, do_role, |maquina, resumo| {
        texto_do_ajuste(role, maquina, resumo)
    })
}

/// O prompt do ajuste de um rolê a esta máquina.
fn texto_do_ajuste(role: &Role, maquina: &Maquina, resumo: &Resumo) -> String {
    let pendencias = role::conferir_maquina(role, maquina);
    ajuste::prompt_de_ajuste(role, resumo, maquina.gerenciador, &pendencias)
}

/// O prompt da criação de um rolê para esta máquina.
fn texto_da_criacao(pedido: &str, maquina: &Maquina, resumo: &Resumo) -> String {
    ajuste::prompt_de_criacao(pedido, resumo, maquina.gerenciador)
}

/// Mostra o prompt da criação de um rolê novo (F-054).
fn prompt_de_criacao(terminal: &mut Terminal, pedido: &str) -> io::Result<u8> {
    mostrar_prompt(
        terminal,
        "bora criar --resposta resposta.txt",
        "",
        |maquina, resumo| texto_da_criacao(pedido, maquina, resumo),
    )
}

/// Olha a máquina e monta o prompt. O que o inventário não leu vira aviso.
fn montar_prompt(
    terminal: &mut Terminal,
    montar: impl FnOnce(&Maquina, &Resumo) -> String,
) -> Result<String, String> {
    let (maquina, completo) = a_maquina()
        .and_then(|(maquina, _)| Ok((maquina, inventario::completo()?)))
        .map_err(|erro| format!("não consegui olhar a máquina: {erro}"))?;
    avisar_do_inventario(terminal, &completo);
    Ok(menus::limpar(&montar(&maquina, &Resumo::de(&completo))))
}

/// Monta o prompt e o escreve. O prompt vai sozinho para a
/// saída, para `> prompt.txt` funcionar; o que é para a pessoa vai para a
/// saída de erro.
fn mostrar_prompt(
    terminal: &mut Terminal,
    passo_seguinte: &str,
    do_role: &str,
    montar: impl FnOnce(&Maquina, &Resumo) -> String,
) -> io::Result<u8> {
    let prompt = match montar_prompt(terminal, montar) {
        Ok(prompt) => prompt,
        Err(erro) => {
            terminal.avisar(&erro);
            return Ok(FALHOU);
        }
    };
    write!(terminal.saida, "{prompt}")?;
    terminal.saida.flush()?;
    terminal.avisar(&format!(
        "este é o prompt. Leia, copie para um chat de IA e salve a resposta num arquivo de texto.\n\
         Para guardar o prompt num arquivo, ponha > prompt.txt no fim do comando.\n\
         Ele leva um resumo desta máquina, sem o nome, os endereços e a lista de pacotes.{do_role}\n\
         Depois: {passo_seguinte}"
    ));
    Ok(0)
}

/// Lê e valida a resposta de um modelo (F-051). Uma recusa diz o que
/// fazer: o motivo serve para a própria IA corrigir.
fn ler_a_resposta(terminal: &mut Terminal, arquivo: &Path) -> Option<Role> {
    match ajuste::ler_resposta(arquivo) {
        Ok(role) => Some(role),
        // Um arquivo que não abriu não é culpa da resposta.
        Err(erro @ role::ErroDoRole::Leitura { .. }) => {
            terminal.avisar(&erro.to_string());
            None
        }
        Err(erro) => {
            recusar_a_resposta(terminal, &erro.to_string(), CORRIGIR_NO_CHAT);
            None
        }
    }
}

/// O que fazer com uma resposta recusada, conforme de onde ela veio.
const CORRIGIR_NO_CHAT: &str =
    "Copie esta mensagem no chat, peça a correção e salve a resposta nova.";
const CORRIGIR_NO_AGENTE: &str = "Rode o comando de novo para o agente tentar outra vez.";

fn recusar_a_resposta(terminal: &mut Terminal, motivo: &str, o_que_fazer: &str) {
    terminal.avisar(&format!("a resposta foi recusada: {motivo}\n{o_que_fazer}"));
}

/// Manda o prompt a um agente, dentro da caixa de areia, e valida o que ele
/// respondeu (F-061, F-063). `None` quando algo falhou, já com o aviso.
fn perguntar_ao_agente(
    terminal: &mut Terminal,
    nome: &str,
    montar: impl FnOnce(&Maquina, &Resumo) -> String,
) -> io::Result<Option<Role>> {
    let Some(agente) = achar_agente(terminal, nome) else {
        return Ok(None);
    };
    if let Err(erro) = sem_root("um agente de IA") {
        terminal.avisar(&erro);
        return Ok(None);
    }
    let respondido = montar_prompt(terminal, montar).and_then(|prompt| {
        let casa = pasta_pessoal()?;
        terminal.avisar(&format!(
            "mandando o prompt ao {nome}, numa caixa de areia. Ele leva o rolê ou o seu pedido, e um resumo desta máquina sem o nome, os endereços e a lista de pacotes. Pode levar alguns minutos..."
        ));
        agente::pedir(agente, &prompt, &casa, |nome| std::env::var_os(nome))
            .map_err(|erro| erro.to_string())
    });
    let resposta = match respondido {
        Ok(resposta) => resposta,
        Err(erro) => {
            terminal.avisar(&erro);
            return Ok(None);
        }
    };
    if let Some(aviso) = &resposta.aviso {
        terminal.avisar(aviso);
    }
    match ajuste::interpretar_resposta(&resposta.texto) {
        Ok(role) => Ok(Some(role)),
        Err(erro) => {
            // O texto do agente pode dizer por que ele não escreveu o rolê.
            writeln!(
                terminal.saida,
                "O {nome} respondeu:\n\n{}\n",
                menus::limpar(resposta.texto.trim())
            )?;
            recusar_a_resposta(terminal, &erro.to_string(), CORRIGIR_NO_AGENTE);
            Ok(None)
        }
    }
}

fn achar_agente(terminal: &mut Terminal, nome: &str) -> Option<&'static Agente> {
    let achado = agente::achar(nome);
    if achado.is_none() {
        terminal.avisar(&format!(
            "não conheço o agente \"{nome}\". Os que o bora conhece: {}",
            agente::nomes()
        ));
    }
    achado
}

/// Recusa o root no que envolve um agente (F-063 AC-17): ele roda na conta
/// da pessoa, e nada ali precisa de mais.
fn sem_root(quem: &str) -> Result<(), String> {
    if inventario::e_root() {
        return Err(format!(
            "{quem} não roda como root. Rode o mesmo comando sem sudo, na sua conta"
        ));
    }
    Ok(())
}

/// A pasta pessoal de quem roda, pelo `HOME`, que é por onde os agentes a
/// acham, ou pela conta.
fn pasta_pessoal() -> Result<PathBuf, String> {
    match std::env::var_os("HOME").map(PathBuf::from) {
        Some(casa) if casa.is_absolute() => Ok(casa),
        _ => inventario::quem_chamou()
            .map(|pessoa| pessoa.pasta)
            .map_err(|erro| erro.to_string()),
    }
}

/// Pede um rolê novo a um agente e segue como o `--resposta` (F-061).
fn criar_com_agente(terminal: &mut Terminal, pedido: &str, nome: &str) -> io::Result<u8> {
    let texto = |m: &Maquina, r: &Resumo| texto_da_criacao(pedido, m, r);
    match perguntar_ao_agente(terminal, nome, texto)? {
        Some(criado) => criar(terminal, criado),
        None => Ok(FALHOU),
    }
}

/// Mostra como ligar o servidor MCP a um agente (F-062). Não muda arquivo
/// nenhum.
fn configurar_o_mcp(terminal: &mut Terminal, nome: &str) -> io::Result<u8> {
    let Some(agente) = achar_agente(terminal, nome) else {
        return Ok(SAIDA_DE_USO);
    };
    let bora = match std::env::current_exe() {
        Ok(bora) => bora,
        Err(erro) => {
            terminal.avisar(&format!("não achei o binário deste bora: {erro}"));
            return Ok(FALHOU);
        }
    };
    write!(
        terminal.saida,
        "{}\nDepois, peça ao agente: \"use o bora para ajustar o rolê pronto-para-estudar a esta máquina\".\n",
        agente::como_configurar(agente, &bora)
    )?;
    Ok(0)
}

/// O servidor MCP (F-060): lê uma mensagem por linha e responde até a
/// entrada fechar. A saída é só do protocolo; o resto vai para a de erro.
fn servir_o_mcp(terminal: &mut Terminal) -> io::Result<u8> {
    /// Cabe a maior resposta aceita, 2 MiB, com cada byte escapado no JSON.
    const LIMITE_DA_LINHA: u64 = 16 * 1024 * 1024;
    if let Err(erro) = sem_root("o servidor MCP") {
        terminal.avisar(&erro);
        return Ok(FALHOU);
    }
    loop {
        let mut linha = Vec::new();
        let lidos = (&mut *terminal.entrada)
            .take(LIMITE_DA_LINHA + 1)
            .read_until(b'\n', &mut linha)?;
        if lidos == 0 {
            return Ok(0);
        }
        if lidos as u64 > LIMITE_DA_LINHA {
            terminal.avisar("o agente mandou uma mensagem de mais de 16 MiB, e o servidor parou");
            return Ok(FALHOU);
        }
        // Uma linha vazia não é mensagem nenhuma.
        if linha.trim_ascii().is_empty() {
            continue;
        }
        // Um texto fora do UTF-8 vira um JSON com o caractere de troca, e a
        // validação do rolê segue valendo.
        let mensagem = String::from_utf8_lossy(&linha);
        if let Some(resposta) = mcp::responder(&mensagem, |pedido| atender(terminal, pedido)) {
            writeln!(terminal.saida, "{resposta}")?;
            terminal.saida.flush()?;
        }
    }
}

/// Faz o trabalho de uma ferramenta do MCP (F-061). Só lê, menos a entrega,
/// que guarda a resposta aceita para a pessoa confirmar no terminal.
fn atender(terminal: &mut Terminal, pedido: Pedido) -> Result<String, String> {
    // Vem antes do prompt, que termina no esquema.
    let entregue_por = |ferramenta: &str| {
        format!(
            "Siga o prompt abaixo. Entregue a resposta inteira pela ferramenta {ferramenta}, e não no texto da conversa.\n\n"
        )
    };
    match pedido {
        Pedido::PedirAjuste { role } => {
            let role = role_do_agente(terminal, &role)?;
            let prompt = montar_prompt(terminal, |m, r| texto_do_ajuste(&role, m, r))?;
            Ok(entregue_por("entregar_ajuste") + &prompt)
        }
        Pedido::PedirCriacao { pedido } => {
            let prompt = montar_prompt(terminal, |m, r| texto_da_criacao(&pedido, m, r))?;
            Ok(entregue_por("entregar_criacao") + &prompt)
        }
        Pedido::EntregarAjuste { role, resposta } => {
            let original = role_do_agente(terminal, &role)?;
            let ajustado = ajuste::interpretar_resposta(&resposta).map_err(|e| e.to_string())?;
            let (maquina, _) =
                a_maquina().map_err(|erro| format!("não consegui olhar a máquina: {erro}"))?;
            if marcar_e_conferir(&original, ajustado.clone(), &maquina)?.is_none() {
                return Ok(NADA_MUDA.to_string());
            }
            let guardada = guardar_resposta("ajuste", &ajustado)?;
            Ok(para_a_pessoa(&format!(
                "bora ajustar {} --resposta {}",
                entre_aspas(&role),
                entre_aspas(&guardada.to_string_lossy())
            )))
        }
        Pedido::EntregarCriacao { resposta } => {
            let criado = ajuste::interpretar_resposta(&resposta).map_err(|e| e.to_string())?;
            let guardada = guardar_resposta("criacao", &criado)?;
            Ok(para_a_pessoa(&format!(
                "bora criar --resposta {}",
                entre_aspas(&guardada.to_string_lossy())
            )))
        }
    }
}

/// O rolê que o agente citou: um id do catálogo ou uma pasta (F-060 AC-5).
/// De uma pasta, só o `role.toml` é aberto. O erro de um TOML mostra a linha
/// com problema, e com outro nome de arquivo isso leria uma senha. Um link
/// com o nome certo, que um projeto baixado pode trazer, daria no mesmo.
fn role_do_agente(terminal: &mut Terminal, nome: &str) -> Result<Role, String> {
    if let Some(id) = id_do_catalogo(Path::new(nome)) {
        return do_catalogo(terminal, id);
    }
    if !Path::new(nome).is_absolute() {
        return Err(format!(
            "\"{nome}\" não é o id de um rolê do catálogo nem o caminho inteiro da pasta de um rolê, que começa com barra"
        ));
    }
    let recusado = |erro: String| format!("o rolê de {nome} foi recusado: {erro}");
    // O caminho real da pasta, porque a leitura recusa link em todo ele.
    let pasta = Path::new(nome)
        .canonicalize()
        .map_err(|erro| recusado(erro.to_string()))?;
    let lido = crate::arquivos::ler(
        &pasta.join(role::NOME_DO_MANIFESTO),
        role::LIMITE_DO_MANIFESTO as usize,
    );
    let texto = match lido {
        Ok(Some((bytes, _))) => String::from_utf8(bytes)
            .map_err(|_| recusado(format!("o {} não está em UTF-8", role::NOME_DO_MANIFESTO)))?,
        Ok(None) => {
            return Err(recusado(format!(
                "não há um {} nessa pasta",
                role::NOME_DO_MANIFESTO
            )));
        }
        Err(erro) => return Err(recusado(erro.to_string())),
    };
    role::interpretar(&texto).map_err(|erro| recusado(erro.to_string()))
}

/// Guarda uma resposta já validada para a pessoa confirmar (F-060 AC-4). A
/// mais nova do mesmo rolê fica no lugar da anterior.
fn guardar_resposta(tipo: &str, role: &Role) -> Result<PathBuf, String> {
    // O caminho real: a `arquivos` recusa link, e o /home pode ser um.
    let casa = pasta_pessoal()?
        .canonicalize()
        .map_err(|erro| format!("não achei a pasta pessoal: {erro}"))?;
    let caminho = casa.join(format!(
        ".local/state/bora/respostas/{tipo}-{}.toml",
        role.manifesto().id
    ));
    let texto = role::em_toml(role.manifesto());
    crate::arquivos::escrever(&caminho, texto.as_bytes(), 0o600, None)
        .map_err(|erro| format!("não consegui guardar a resposta: {erro}"))?;
    Ok(caminho)
}

fn para_a_pessoa(comando: &str) -> String {
    format!(
        "O rolê foi aceito e está guardado. Nada foi gravado na pasta da pessoa nem aplicado.\n\
         Peça à pessoa que rode este comando no terminal, na pasta onde quer o rolê, para ler a mudança e confirmar:\n\n  {comando}\n\n\
         Não rode o comando por ela."
    )
}

/// O texto como um argumento do shell. Entre aspas simples só a própria
/// aspa simples tem significado.
fn entre_aspas(texto: &str) -> String {
    let simples = |letra: char| letra.is_ascii_alphanumeric() || "/._-".contains(letra);
    if !texto.is_empty() && texto.chars().all(simples) {
        return texto.to_string();
    }
    format!("'{}'", texto.replace('\'', "'\\''"))
}

const NADA_MUDA: &str = "A resposta não muda nada no rolê. Não há o que gravar.";

/// Põe a marca de adaptado no rolê da resposta e confere se ele serve no
/// lugar do original (F-053). `None` quando não há o que gravar.
fn marcar_e_conferir(
    original: &Role,
    ajustado: Role,
    maquina: &Maquina,
) -> Result<Option<Role>, String> {
    // Sem mudança nenhuma ainda há o que gravar quando o original não serve
    // aqui: a marca de adaptado, que é o que deixa aplicar (D-062).
    if !ajuste::muda_o_role(original, &ajustado)
        && role::conferir_maquina(original, maquina).is_empty()
    {
        return Ok(None);
    }
    let ajustado = ajuste::marcar_ajuste(original, ajustado, maquina);
    let problemas = ajuste::conferir_ajuste(original, &ajustado, maquina);
    if problemas.is_empty() {
        return Ok(Some(ajustado));
    }
    let lista: Vec<String> = problemas.iter().map(|p| format!("\n  - {p}")).collect();
    Err(format!("o rolê ajustado não serve:{}", lista.concat()))
}

/// Confere o rolê da resposta, mostra a diferença para o rolê original e,
/// com a confirmação, grava o rolê ajustado (F-051, F-053, D-025). Não
/// aplica nada. `o_que_fazer` acompanha uma recusa.
fn ajustar(
    terminal: &mut Terminal,
    original: &Role,
    ajustado: Role,
    o_que_fazer: &str,
) -> io::Result<u8> {
    let maquina = match a_maquina() {
        Ok((maquina, _)) => maquina,
        Err(erro) => {
            terminal.avisar(&format!("não consegui olhar a máquina: {erro}"));
            return Ok(FALHOU);
        }
    };
    let ajustado = match marcar_e_conferir(original, ajustado, &maquina) {
        Ok(Some(ajustado)) => ajustado,
        Ok(None) => {
            writeln!(terminal.saida, "{NADA_MUDA}")?;
            return Ok(0);
        }
        Err(motivo) => {
            recusar_a_resposta(terminal, &motivo, o_que_fazer);
            return Ok(FALHOU);
        }
    };
    let diferenca = ajuste::diferenca(original, &ajustado);
    writeln!(
        terminal.saida,
        "O que muda no rolê \"{}\" (- saiu, + entrou):\n\n{}\n",
        original.manifesto().nome,
        diferenca.trim_end()
    )?;
    gravar_role(
        terminal,
        &ajustado,
        "Rolê ajustado com a ajuda de uma IA, e ainda não validado.",
    )
}

/// Mostra inteiro o rolê novo que veio na resposta do modelo e, com a
/// confirmação, grava (F-054). Não aplica nada.
fn criar(terminal: &mut Terminal, criado: Role) -> io::Result<u8> {
    let role = ajuste::marcar_criacao(criado);
    writeln!(
        terminal.saida,
        "O rolê que a IA escreveu:\n\n{}",
        role::em_toml(role.manifesto())
    )?;
    // Um rolê novo pode ser para outra máquina: a pendência só avisa.
    let pendencias = pendencias_da_maquina(&role);
    if !pendencias.is_empty() {
        writeln!(
            terminal.saida,
            "Nesta máquina o rolê não pode ser aplicado:"
        )?;
        for pendencia in pendencias {
            writeln!(terminal.saida, "  - {pendencia}")?;
        }
        writeln!(terminal.saida)?;
    }
    gravar_role(
        terminal,
        &role,
        "Rolê criado com a ajuda de uma IA, e ainda não validado.",
    )
}

/// Pede a confirmação e grava o rolê em `<id>/role.toml` na pasta atual. O
/// `id` já passou pela validação: é um nome de pasta simples. `origem` vai
/// num comentário no começo do arquivo. Uma pasta que já existe fica como
/// está.
fn gravar_role(terminal: &mut Terminal, role: &Role, origem: &str) -> io::Result<u8> {
    let id = &role.manifesto().id;
    let pasta = match std::env::current_dir() {
        Ok(atual) => atual.join(id),
        Err(erro) => {
            terminal.avisar(&format!("não sei a pasta atual: {erro}"));
            return Ok(FALHOU);
        }
    };
    // O `symlink_metadata` enxerga também um link quebrado.
    if pasta.symlink_metadata().is_ok() {
        terminal.avisar(&format!(
            "{} já existe, e o bora não escreve por cima. Mude o nome dela ou rode o comando em outra pasta",
            pasta.display()
        ));
        return Ok(FALHOU);
    }
    writeln!(
        terminal.saida,
        "Leia com calma: ao aplicar, estes passos rodam como root."
    )?;
    let pergunta = format!("Gravar o rolê em {}?", pasta.display());
    if !menus::confirmar(terminal.entrada, terminal.saida, &menus::limpar(&pergunta))? {
        writeln!(terminal.saida, "Nada foi gravado.")?;
        return Ok(0);
    }
    let texto = format!("# {origem}\n{}", role::em_toml(role.manifesto()));
    let gravado = dono_dos_arquivos().and_then(|dono| {
        let arquivo = pasta.join(role::NOME_DO_MANIFESTO);
        // A pasta nasce aqui, e falha se apareceu durante a pergunta: numa
        // pasta de outra conta, o dono trocaria o rolê já revisado.
        crate::arquivos::criar_pasta_nova(&pasta, dono)
            .and_then(|()| crate::arquivos::escrever(&arquivo, texto.as_bytes(), 0o644, dono))
            .map_err(|erro| erro.to_string())
    });
    match gravado {
        Ok(()) => {
            writeln!(
                terminal.saida,
                "\nRolê gravado. Nada foi aplicado ainda.\nPara aplicar: sudo bora aplicar ./{id}"
            )?;
            Ok(0)
        }
        Err(erro) => {
            // A pasta pode ter nascido antes de a escrita falhar, e a próxima
            // tentativa pararia nela.
            let vazia = if pasta.is_dir() {
                "\nSe a pasta ficou vazia, apague-a antes de tentar de novo."
            } else {
                ""
            };
            terminal.avisar(&format!("não consegui gravar o rolê: {erro}{vazia}"));
            Ok(FALHOU)
        }
    }
}

/// Promove um rolê feito com uma IA: depois que ele rodou nesta máquina, a
/// pessoa o declara validado na distro dela e fica como responsável (F-055,
/// D-064). Não aplica nada.
fn promover(terminal: &mut Terminal, caminho: &Path) -> io::Result<u8> {
    if id_do_catalogo(caminho).is_some() {
        terminal.avisar(&format!(
            "promover é para um rolê gravado neste computador: escreva a pasta com barra, como ./{}",
            caminho.display()
        ));
        return Ok(FALHOU);
    }
    // O `absolute` não segue link, e a escrita recusa os que achar.
    let arquivo = std::path::absolute(caminho).map(|caminho| {
        let caminho = sem_voltas(&caminho);
        if caminho.is_dir() {
            caminho.join(role::NOME_DO_MANIFESTO)
        } else {
            caminho
        }
    });
    let lido = arquivo
        .map_err(|erro| erro.to_string())
        .and_then(|arquivo| match role::ler(&arquivo) {
            Ok(role) => Ok((arquivo, role)),
            Err(erro) => Err(format!(
                "o rolê de {} foi recusado: {erro}",
                caminho.display()
            )),
        });
    let (arquivo, role) = match lido {
        Ok(lido) => lido,
        Err(erro) => {
            terminal.avisar(&erro);
            return Ok(FALHOU);
        }
    };
    if role.manifesto().adaptado_para.is_empty() {
        terminal.avisar(
            "este rolê não tem a marca de adaptado ou criado com uma IA, e não há o que promover",
        );
        return Ok(FALHOU);
    }
    if !inventario::e_root() {
        terminal.avisar(
            "o registro do que rodou nesta máquina só abre para o root: rode de novo com sudo na frente",
        );
        return Ok(FALHOU);
    }
    match a_maquina().and_then(|dados| Ok((dados, inventario::quem_chamou()?.nome))) {
        Ok(((maquina, contexto), conta)) => {
            promover_em(terminal, &role, &arquivo, &maquina, &contexto, &conta)
        }
        Err(erro) => {
            terminal.avisar(&format!("não consegui olhar a máquina: {erro}"));
            Ok(FALHOU)
        }
    }
}

/// Resolve cada `..` pelo texto do caminho: a escrita recusa um caminho com
/// `..`, e `../meu-role` é um jeito comum de citar a pasta. A leitura usa o
/// mesmo caminho, e então as duas olham o mesmo arquivo.
fn sem_voltas(caminho: &Path) -> PathBuf {
    let mut direto = PathBuf::new();
    for parte in caminho.components() {
        match parte {
            std::path::Component::ParentDir => {
                direto.pop();
            }
            parte => direto.push(parte),
        }
    }
    direto
}

/// O [`promover`] com a máquina e a conta dadas, para os testes.
fn promover_em(
    terminal: &mut Terminal,
    role: &Role,
    arquivo: &Path,
    maquina: &Maquina,
    contexto: &Contexto,
    conta: &str,
) -> io::Result<u8> {
    let (id, versao) = (&maquina.distro_id, maquina.distro_versao.as_ref());
    // Os passos que valem aqui, com o desktop escolhido naquela aplicação.
    let daqui = |registro: &executor::Registro| {
        role.para(id, versao, registro.desktop.unwrap_or(Desktop::Outro))
    };
    // A soma garante que o rolê do arquivo é o que rodou, sem edição depois.
    let achada = executor::achar_aplicacao(contexto, |registro| {
        registro.estado == executor::Estado::Aplicado
            && registro.soma.as_ref() == Some(&daqui(registro).soma())
    });
    let registro = match achada {
        Ok(Some((_, registro))) if role::aceita_a_distro(role.manifesto(), maquina) => registro,
        Ok(_) => {
            terminal.avisar(
                "não achei uma aplicação completa deste rolê nesta máquina, igual ao arquivo de agora e sem ter sido desfeita.\n\
                 Aplique com sudo bora aplicar <rolê>, use por um tempo e promova depois",
            );
            return Ok(FALHOU);
        }
        Err(erro) => {
            terminal.avisar(&erro.to_string());
            return Ok(FALHOU);
        }
    };
    let faltam: String = executor::conferir(&daqui(&registro), contexto, &mut sistema(contexto))
        .iter()
        .filter(|conferencia| !conferencia.certo)
        .map(|conferencia| format!("\n  - {}", conferencia.descricao))
        .collect();
    if !faltam.is_empty() {
        terminal.avisar(&format!(
            "o rolê rodou aqui, mas estes passos não conferem mais, e ele não pode ser promovido:{faltam}"
        ));
        return Ok(FALHOU);
    }

    let aqui = role::distro_da_maquina(maquina);
    let distro = menus::limpar(&role::nomes_das_distros(std::slice::from_ref(&aqui)));
    writeln!(
        terminal.saida,
        "O rolê \"{}\" rodou em {distro}, e todos os passos conferem.\n\
         Promover diz, a quem receber o arquivo, que você o testou nesta distro e responde por ele.\n\
         O nome abaixo fica escrito no rolê. Pode ser um apelido.\n",
        role.manifesto().nome
    )?;
    let nome = menus::perguntar(
        terminal.entrada,
        terminal.saida,
        "Nome do responsável:",
        &menus::limpar(conta),
    )?;
    let Some(nome) = nome else {
        writeln!(terminal.saida, "\nNada foi mudado.")?;
        return Ok(0);
    };
    // Só esta distro: o rolê mudou desde que as outras foram validadas.
    let promovido = role
        .clone()
        .com_situacao(vec![aqui], Vec::new(), Some(nome.clone()));
    let problemas = role::validar(promovido.manifesto());
    if !problemas.is_empty() {
        terminal.avisar(&problemas.join("\n"));
        return Ok(FALHOU);
    }
    let pergunta = format!("Promover em {distro}, com {nome} como responsável?");
    if !menus::confirmar(terminal.entrada, terminal.saida, &pergunta)? {
        writeln!(terminal.saida, "Nada foi mudado.")?;
        return Ok(0);
    }
    let texto = format!(
        "# Rolê feito com a ajuda de uma IA e testado pelo responsável.\n{}",
        role::em_toml(promovido.manifesto())
    );
    let gravado = dono_dos_arquivos().and_then(|dono| {
        crate::arquivos::escrever(arquivo, texto.as_bytes(), 0o644, dono)
            .map_err(|erro| erro.to_string())
    });
    if let Err(erro) = gravado {
        terminal.avisar(&format!("não consegui gravar o rolê: {erro}"));
        return Ok(FALHOU);
    }
    writeln!(
        terminal.saida,
        "\nPronto: o rolê foi promovido em {distro}."
    )?;
    Ok(0)
}

/// Escreve na saída de erro o que o inventário não conseguiu ler.
fn avisar_do_inventario(terminal: &mut Terminal, completo: &Completo) {
    for aviso in &completo.avisos {
        terminal.avisar(&format!("aviso: {aviso}"));
    }
}

/// `bora inventario`, nos três modos (F-040 a F-046).
fn inventario(terminal: &mut Terminal, modo: ModoDoInventario) -> io::Result<u8> {
    let completo = match inventario::completo() {
        Ok(completo) => completo,
        Err(erro) => {
            terminal.avisar(&format!("o inventário não saiu: {erro}"));
            return Ok(FALHOU);
        }
    };
    match modo {
        ModoDoInventario::Texto => {
            write!(terminal.saida, "{}", texto_do_inventario(&completo)).map(|()| 0)
        }
        ModoDoInventario::Resumo => {
            // Sem o aviso, uma parte que falhou parece uma que não existe
            // (achado 5 de docs/audits/2026-12-23-p4.md).
            avisar_do_inventario(terminal, &completo);
            writeln!(terminal.saida, "{}", em_json(&Resumo::de(&completo))).map(|()| 0)
        }
        ModoDoInventario::Gravar(caminho) => match gravar_inventario(&completo, &caminho) {
            Ok(caminho) => {
                writeln!(
                    terminal.saida,
                    "Inventário gravado em {}.",
                    caminho.display()
                )?;
                avisar_do_inventario(terminal, &completo);
                Ok(0)
            }
            Err(erro) => {
                terminal.avisar(&format!(
                    "não consegui gravar o inventário em {}: {erro}",
                    caminho.display()
                ));
                Ok(FALHOU)
            }
        },
    }
}

/// Um valor em JSON indentado. Os tipos do inventário sempre viram JSON:
/// só têm textos, números, listas e campos com nome.
fn em_json(valor: &impl serde::Serialize) -> String {
    serde_json::to_string_pretty(valor).expect("o inventário sempre vira JSON")
}

/// O dono de um arquivo que o `bora` grava para a pessoa: com sudo, quem
/// chamou o sudo, e não o root; sem root, quem roda (`None`).
fn dono_dos_arquivos() -> Result<Option<Dono>, String> {
    if !inventario::e_root() {
        return Ok(None);
    }
    let pessoa = inventario::quem_chamou().map_err(|erro| erro.to_string())?;
    Ok(Some(Dono {
        uid: pessoa.uid,
        gid: pessoa.gid,
    }))
}

/// Grava o inventário em JSON, com o modo `0600` (F-045). O caminho
/// relativo parte da pasta atual. Com sudo, o dono do arquivo é quem
/// chamou o sudo, e não o root; a `arquivos` recusa link simbólico em
/// qualquer trecho do caminho, porque o root pode estar escrevendo numa
/// pasta da pessoa (fronteira 4). Devolve o caminho absoluto gravado.
fn gravar_inventario(completo: &Completo, caminho: &Path) -> Result<PathBuf, String> {
    let caminho = std::env::current_dir()
        .map_err(|erro| format!("não sei a pasta atual: {erro}"))?
        .join(caminho);
    let dono = dono_dos_arquivos()?;
    // Um inventário antigo é trocado pelo novo; qualquer outro arquivo
    // fica como está. Um `~/.bashrc` digitado por engano não pode virar
    // JSON. A leitura também recusa link simbólico.
    const LIMITE_DO_ANTIGO: usize = 64 * 1024 * 1024;
    let antigo =
        crate::arquivos::ler(&caminho, LIMITE_DO_ANTIGO).map_err(|erro| erro.to_string())?;
    if let Some((antigo, _)) = antigo
        && !inventario::e_um_inventario(&antigo)
    {
        return Err(
            "o arquivo já existe e não é um inventário do bora; escolha outro nome".to_string(),
        );
    }
    let mut json = em_json(completo);
    json.push('\n');
    crate::arquivos::escrever(&caminho, json.as_bytes(), 0o600, dono)
        .map_err(|erro| erro.to_string())?;
    Ok(caminho)
}

fn ajuda() -> String {
    format!(
        "bora {VERSAO}, do Linux para todos os rolês

Uso: bora <comando>

Comandos:
  lista                 lista os rolês do catálogo oficial
  ver <id>              mostra o que um rolê do catálogo faz e se serve aqui
  menu [pasta]          escolhe um rolê do catálogo, ou da pasta, e aplica ou confere
  aplicar <rolê>        aplica o rolê, depois de mostrar o que muda
  conferir <rolê>       confere, passo a passo, se o rolê está aplicado
  desfazer              desfaz a aplicação de rolê mais recente
  ajustar <rolê> [--resposta <arquivo> | --agente <nome>]
                        mostra o prompt que pede a uma IA para adaptar o
                        rolê a esta máquina; --resposta lê o que ela
                        respondeu, mostra a diferença e grava o rolê ajustado;
                        --agente faz tudo com um agente de IA deste
                        computador, numa caixa de areia
  criar <pedido> [--agente <nome>] | --resposta <arquivo>
                        o mesmo para um rolê novo, como: criar editar vídeo
  mcp [--configurar <nome>]
                        o servidor MCP, que o agente de IA abre sozinho;
                        --configurar mostra como ligá-lo a um agente
  promover <pasta>      declara validado nesta distro um rolê feito com uma
                        IA, depois que ele rodou bem aqui, com o seu nome
                        como responsável
  inventario [--gravar <arquivo> | --resumo]
                        mostra o que o bora sabe desta máquina; --gravar
                        grava tudo em JSON, com os pacotes e os serviços;
                        --resumo mostra o que vai para a IA, sem dados
                        sensíveis
  esquema               mostra o esquema do rolê, em JSON Schema
  ajuda                 mostra esta ajuda
  versao                mostra a versão do bora
  atualizar [--verificar | <versão>]
                        troca o bora pela versão mais nova, ou pela pedida;
                        --verificar só diz se existe versão nova

Um <rolê> é o id de um rolê do catálogo, como pronto-para-estudar, ou uma
pasta com um role.toml, escrita com barra: ./meu-role. O bora baixa o
catálogo com o curl e confere a soma de cada rolê antes de usá-lo.

Os agentes de IA são {agentes}.
O claude-desktop só funciona pelo MCP.

Aplicar, desfazer e atualizar mudam o sistema: rode com sudo. Aplicar e
desfazer mostram o que vai mudar e pedem confirmação; --sim responde que
sim sem perguntar.

O roteiro e o painel do projeto estão em {SITE}
",
        agentes = agente::nomes()
    )
}

/// O inventário completo como texto para o terminal. As listas inteiras
/// de pacotes e de serviços ficam para o arquivo: aqui saem as contagens.
fn texto_do_inventario(completo: &Completo) -> String {
    use std::fmt::Write as _;
    let sistema = &completo.sistema;
    let hardware = &completo.hardware;
    let distro = &sistema.distro;
    let ou_nao_sei =
        |valor: &Option<String>| valor.clone().unwrap_or_else(|| "não sei".to_string());
    let identificacao = match &distro.versao {
        Some(versao) => format!("{} {versao}", distro.id),
        None => distro.id.clone(),
    };
    let processador = &hardware.processador;
    let nucleos = match processador.nucleos {
        Some(nucleos) => format!("{nucleos} núcleos, {} threads", processador.threads),
        None => format!("{} threads", processador.threads),
    };
    let sessoes = if sistema.sessoes.is_empty() {
        "nenhuma".to_string()
    } else {
        sistema.sessoes.join(", ")
    };

    // `write!` numa String não falha; o resultado é ignorado por isso.
    let mut texto = String::from("Inventário desta máquina\n\nSistema\n");
    let _ = writeln!(texto, "  Distro        {} ({identificacao})", distro.nome);
    let _ = writeln!(texto, "  Arquitetura   {}", sistema.arquitetura);
    let _ = writeln!(texto, "  Kernel        {}", sistema.kernel);
    let _ = writeln!(
        texto,
        "  Início        {}, {}",
        ou_nao_sei(&sistema.inicio),
        if sistema.uefi { "UEFI" } else { "BIOS" }
    );
    let _ = writeln!(texto, "  Sessões       {sessoes}");
    let _ = writeln!(texto, "  Idioma        {}", ou_nao_sei(&sistema.idioma));
    let _ = writeln!(
        texto,
        "  Fuso          {}",
        ou_nao_sei(&sistema.fuso_horario)
    );
    let _ = writeln!(
        texto,
        "  Nome          {}",
        ou_nao_sei(&sistema.nome_da_maquina)
    );

    texto.push_str("\nHardware\n");
    let _ = writeln!(
        texto,
        "  Processador   {} ({nucleos})",
        ou_nao_sei(&processador.modelo)
    );
    let _ = writeln!(
        texto,
        "  Memória       {}, e {} de swap",
        em_gib(hardware.memoria_total_kib),
        em_gib(hardware.swap_total_kib)
    );
    let _ = writeln!(
        texto,
        "  Disco livre   {} em /",
        em_gib(hardware.disco_livre_kib)
    );
    for disco in &hardware.discos {
        let tipo = if disco.rotacional { "HD" } else { "SSD" };
        let removivel = if disco.removivel { ", removível" } else { "" };
        let modelo = disco
            .modelo
            .as_deref()
            .map(|m| format!(", {m}"))
            .unwrap_or_default();
        let _ = writeln!(
            texto,
            "  Disco         {}: {tipo} de {}{removivel}{modelo}",
            disco.nome,
            em_gib(disco.tamanho_kib)
        );
    }
    for placa in &hardware.placas_de_video {
        let driver = placa.driver.as_deref().unwrap_or("sem driver");
        let _ = writeln!(texto, "  Vídeo         {} ({driver})", placa.fabricante);
    }

    texto.push_str("\nPacotes e serviços\n");
    if completo.pacotes.is_empty() {
        texto.push_str("  Pacotes       nenhum banco de pacotes conhecido\n");
    }
    for banco in &completo.pacotes {
        let _ = writeln!(
            texto,
            "  Pacotes       {} no {}",
            banco.pacotes.len(),
            banco.banco
        );
    }
    match &completo.servicos {
        Some(servicos) => {
            let contar = |ativo: &str| servicos.iter().filter(|s| s.ativo == ativo).count();
            let _ = writeln!(
                texto,
                "  Serviços      {} instalados, {} ativos, {} com falha",
                servicos.len(),
                contar("active"),
                contar("failed")
            );
            for servico in servicos.iter().filter(|s| s.ativo == "failed") {
                let _ = writeln!(texto, "                com falha: {}", servico.nome);
            }
        }
        None => texto.push_str("  Serviços      sem systemd\n"),
    }

    texto.push_str("\nRede\n");
    for interface in &completo.rede.interfaces {
        let enderecos = if interface.enderecos.is_empty() {
            String::new()
        } else {
            format!(", {}", interface.enderecos.join(" "))
        };
        let _ = writeln!(
            texto,
            "  {:<13} {}, {}{enderecos}",
            interface.nome, interface.tipo, interface.estado
        );
    }
    match &completo.rede.rota_padrao {
        Some(rota) => {
            let gateway = rota
                .gateway
                .as_deref()
                .map(|g| format!(" por {g}"))
                .unwrap_or_default();
            let _ = writeln!(texto, "  Rota padrão   {}{gateway}", rota.interface);
        }
        None => texto.push_str("  Rota padrão   nenhuma\n"),
    }
    if !completo.rede.dns.is_empty() {
        let _ = writeln!(texto, "  DNS           {}", completo.rede.dns.join(" "));
    }

    if !completo.avisos.is_empty() {
        texto.push_str("\nO que não consegui ler\n");
        for aviso in &completo.avisos {
            let _ = writeln!(texto, "  {aviso}");
        }
    }
    texto.push_str(
        "\nPara guardar tudo, com a lista dos pacotes e dos serviços:
  bora inventario --gravar inventario.json
Para ver o resumo que vai para a IA, sem dados sensíveis:
  bora inventario --resumo
",
    );
    // O texto traz nomes que vêm da máquina (o modelo do disco, o nome das
    // interfaces): nada deles pode mandar comandos ao terminal.
    menus::limpar(&texto)
}

/// Kibibytes em gibibytes, com uma casa e vírgula decimal: `15,6 GiB`.
/// Abaixo de 1 GiB sai em mebibytes, para um disco pequeno não virar
/// `0,0 GiB` (achado 6 de docs/audits/2026-12-23-p4.md).
fn em_gib(kib: u64) -> String {
    const KIB_POR_GIB: u128 = 1024 * 1024;
    if (1024..1024 * 1024).contains(&kib) {
        return format!("{} MiB", kib / 1024);
    }
    // A conta é feita em décimos e com inteiros, para arredondar igual em
    // toda máquina. O u128 existe para o maior u64 não estourar na conta.
    let decimos = (u128::from(kib) * 10 + KIB_POR_GIB / 2) / KIB_POR_GIB;
    format!("{},{} GiB", decimos / 10, decimos % 10)
}

#[cfg(test)]
mod testes {

    /// O desktop que `escolher_desktop` devolve com estas sessões e esta
    /// entrada no terminal.
    fn desktop(sessoes: &[&str], sim: bool, entrada: &str) -> Desktop {
        let sessoes: Vec<String> = sessoes.iter().map(|s| s.to_string()).collect();
        let mut terminal = Terminal {
            entrada: &mut entrada.as_bytes(),
            saida: &mut Vec::new(),
            erro: &mut Vec::new(),
        };
        escolher_desktop(&mut terminal, sim, &sessoes).unwrap()
    }

    #[test]
    fn d049_a_escolha_do_desktop_em_cada_caso() {
        use Desktop::*;
        // Sem GNOME nem Plasma (niri, Hyprland): os mais populares.
        assert_eq!(desktop(&["niri"], false, ""), Outro);
        // Um desktop: pergunta, e só "sim" fica com ele.
        assert_eq!(desktop(&["ubuntu", "ubuntu-xorg"], false, "s\n"), Gnome);
        assert_eq!(desktop(&["plasma"], false, "n\n"), Outro);
        assert_eq!(desktop(&["plasma"], false, ""), Outro);
        assert_eq!(desktop(&["plasma"], true, ""), Plasma);
        // Dois: o menu escolhe; com --sim não há como saber qual a pessoa usa.
        let dois = ["gnome", "plasma"];
        assert_eq!(desktop(&dois, false, "2\n"), Plasma);
        assert_eq!(desktop(&dois, false, "3\n"), Outro);
        assert_eq!(desktop(&dois, false, "\n"), Outro);
        assert_eq!(desktop(&dois, true, ""), Outro);
    }

    #[test]
    fn f025_a_atualizacao_so_vale_para_x86_64() {
        assert!(so_x86_64("x86_64").is_ok());
        assert!(so_x86_64("aarch64").is_err());
        assert!(so_x86_64("riscv64").is_err());
    }

    #[test]
    fn f012_sem_root_o_aplicar_recusa_antes_de_perguntar_o_desktop() {
        let role = role::interpretar(
            r#"
formato = 1
id = "teste"
nome = "Teste"
resumo = "Rolê com um passo só do GNOME"
descricao = "Usado pelo teste da ordem do aplicar."
distros = [{ id = "ubuntu" }]
requisitos = { arquiteturas = ["x86_64"] }

[[passos]]
tipo = "comando"
descricao = "Só no GNOME"
aplicar = ["true"]
conferir = ["true"]
desfazer = ["true"]
quando = { desktop = ["gnome"] }
"#,
        )
        .unwrap();
        assert!(role.depende_do_desktop());
        let mut saida = Vec::new();
        let mut erro = Vec::new();
        let mut terminal = Terminal {
            entrada: &mut "s\n".as_bytes(),
            saida: &mut saida,
            erro: &mut erro,
        };
        let sessoes = vec!["gnome".to_string()];
        let codigo = aplicar_com(&mut terminal, &role, false, false, &sessoes).unwrap();
        assert_eq!(codigo, FALHOU);
        let saida = String::from_utf8(saida).unwrap();
        assert!(!saida.contains("Prefere"), "{saida}");
        assert!(String::from_utf8(erro).unwrap().contains("precisa de root"));
    }

    // F-055 AC-7: a pasta citada com `..` chega à escrita sem ele.
    #[test]
    fn f055_o_caminho_com_volta_vira_direto() {
        for (caminho, direto) in [
            ("/casa/ana/../bia/role", "/casa/bia/role"),
            ("/../role", "/role"),
            ("/casa/role", "/casa/role"),
        ] {
            assert_eq!(sem_voltas(Path::new(caminho)), Path::new(direto));
        }
    }

    // F-055 AC-2 (o rolê que rodou aqui, igual ao arquivo), F-055 AC-3 (os
    // passos conferem), F-055 AC-4 (o nome e a confirmação), F-055 AC-5 (o
    // que muda no rolê) e F-055 AC-7 (o link recusado).
    #[test]
    fn f055_promove_so_o_que_rodou_aqui() {
        use std::os::unix::fs::MetadataExt;
        let pasta = crate::arquivos::testes::Pasta::na_vez("promover");
        let eu = std::fs::metadata(&pasta.0).unwrap();
        let arquivo = pasta.0.join(role::NOME_DO_MANIFESTO);
        let maquina = Maquina {
            distro_id: "linuxmint".to_string(),
            distro_versao: Some("23".to_string()),
            arquitetura: "x86_64".to_string(),
            memoria_mib: 8192,
            disco_livre_mib: 50_000,
            gerenciador: Some(Gerenciador::Apt),
        };
        let contexto = Contexto {
            gerenciador: maquina.gerenciador,
            pasta_pessoal: pasta.0.clone(),
            dono_pessoal: Dono {
                uid: eu.uid(),
                gid: eu.gid(),
            },
            registro: pasta.0.join("registro"),
        };
        let marca = pasta.0.join("marca");
        std::fs::write(&marca, "").unwrap();
        let texto = r#"
formato = 1
id = "teste"
nome = "Teste"
resumo = "Um comando que não muda nada"
descricao = "Usado pelo teste do promover."
distros = [{ id = "ubuntu" }]
adaptado_para = [{ id = "linuxmint", versao = "23" }]
requisitos = { arquiteturas = ["x86_64"], disco_mib = 60000 }

[[passos]]
tipo = "comando"
descricao = "Um passo que confere"
aplicar = ["true"]
conferir = ["test", "-e", "MARCA"]
desfazer = ["true"]
"#
        .replace("MARCA", marca.to_str().unwrap());
        // O rolê pede mais disco do que há livre agora: ele já usou o dele.
        let role = role::interpretar(&texto).unwrap();
        std::fs::write(&arquivo, role::em_toml(role.manifesto())).unwrap();
        let promover = |role: &Role, contexto: &Contexto, entrada: &str| {
            let (mut saida, mut erro) = (Vec::new(), Vec::new());
            let mut terminal = Terminal {
                entrada: &mut entrada.as_bytes(),
                saida: &mut saida,
                erro: &mut erro,
            };
            let codigo =
                promover_em(&mut terminal, role, &arquivo, &maquina, contexto, "ana").unwrap();
            let tela = String::from_utf8([saida, erro].concat()).unwrap();
            (codigo, tela, role::ler(&arquivo).unwrap())
        };

        // Nunca rodou aqui.
        let (codigo, tela, _) = promover(&role, &contexto, "\ns\n");
        assert_eq!(codigo, FALHOU);
        assert!(tela.contains("não achei uma aplicação completa"), "{tela}");

        executor::aplicar(&role, &contexto, &mut sistema(&contexto), &mut |_| {}).unwrap();

        // Editado depois de rodar: o que rodou foi outro.
        let editado = role::em_toml(role.manifesto()).replace(
            "aplicar = [\"true\"]",
            "aplicar = [\"true\", \"nunca-rodou\"]",
        );
        let editado = role::interpretar(&editado).unwrap();
        assert_eq!(promover(&editado, &contexto, "\ns\n").0, FALHOU);

        // Um passo que deixou de conferir.
        std::fs::remove_file(&marca).unwrap();
        let (codigo, tela, lido) = promover(&role, &contexto, "\ns\n");
        assert_eq!(codigo, FALHOU);
        assert!(tela.contains("\n  - Um passo que confere"), "{tela}");
        assert_eq!(lido, role);
        std::fs::write(&marca, "").unwrap();

        // Sem o sim, com um nome ruim ou no fim da entrada, nada muda.
        for (entrada, codigo) in [("", 0), ("\n", 0), ("\nn\n", 0), ("a\u{1b}b\ns\n", FALHOU)] {
            let (obtido, _, lido) = promover(&role, &contexto, entrada);
            assert_eq!(obtido, codigo, "{entrada:?}");
            assert_eq!(lido, role);
        }

        let (codigo, tela, promovido) = promover(&role, &contexto, "Ana M.\ns\n");
        assert_eq!(codigo, 0, "{tela}");
        let manifesto = promovido.manifesto();
        assert_eq!(role::nomes_das_distros(&manifesto.distros), "linuxmint 23");
        assert!(manifesto.adaptado_para.is_empty());
        assert_eq!(manifesto.responsavel.as_deref(), Some("Ana M."));
        assert!(role::aceita_a_distro(manifesto, &maquina));
        let texto = menus::descrever(&promovido, &[]);
        assert!(
            texto.contains("Validado em: linuxmint 23.\nResponsável: Ana M.\n"),
            "{texto}"
        );

        // Enter fica com o nome da conta.
        let (_, _, promovido) = promover(&role, &contexto, "\ns\n");
        assert_eq!(promovido.manifesto().responsavel.as_deref(), Some("ana"));

        // Um link no lugar do arquivo não leva a escrita para outro.
        let alvo = pasta.0.join("alvo.toml");
        std::fs::rename(&arquivo, &alvo).unwrap();
        std::os::unix::fs::symlink(&alvo, &arquivo).unwrap();
        let antes = std::fs::read(&alvo).unwrap();
        assert_eq!(promover(&role, &contexto, "Outra\ns\n").0, FALHOU);
        assert_eq!(std::fs::read(&alvo).unwrap(), antes);

        // Depois de desfeito, a aplicação não conta mais.
        executor::desfazer(&contexto, None, &mut sistema(&contexto), &mut |_| {}).unwrap();
        assert_eq!(promover(&role, &contexto, "\ns\n").0, FALHOU);
    }

    #[test]
    fn f013_o_aviso_do_registro_so_para_quem_roda_sem_sudo() {
        assert!(avisar_do_registro(true, true, false));
        // Para o root, a falha é um registro estragado, e não falta de sudo.
        assert!(!avisar_do_registro(true, true, true));
        // Sem pergunta de desktop, ou com o registro lido, não há o que avisar.
        assert!(!avisar_do_registro(true, false, false));
        assert!(!avisar_do_registro(false, true, false));
    }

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
            nome: "ana".to_string(),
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
            assert_eq!(
                pedir(&[nome]),
                Ok(Comando::Inventario(ModoDoInventario::Texto)),
                "{nome}"
            );
        }
    }

    #[test]
    fn f045_f046_inventario_le_o_modo() {
        assert_eq!(
            pedir(&["inventario", "--resumo"]),
            Ok(Comando::Inventario(ModoDoInventario::Resumo))
        );
        assert_eq!(
            pedir(&["inventario", "--gravar", "maquina.json"]),
            Ok(Comando::Inventario(ModoDoInventario::Gravar(
                PathBuf::from("maquina.json")
            )))
        );
        assert!(matches!(
            pedir(&["inventario", "--gravar"]),
            Err(ErroDeUso::FaltaArgumento { .. })
        ));
        assert!(matches!(
            pedir(&["inventario", "--outro"]),
            Err(ErroDeUso::ArgumentoSobrando { .. })
        ));
        assert!(matches!(
            pedir(&["inventario", "--resumo", "a"]),
            Err(ErroDeUso::ArgumentoSobrando { .. })
        ));
    }

    #[test]
    fn f025_f026_atualizar_le_a_versao_ou_o_verificar() {
        assert_eq!(
            pedir(&["atualizar"]),
            Ok(Comando::Atualizar {
                versao: None,
                so_verificar: false
            })
        );
        assert_eq!(
            pedir(&["atualizar", "--verificar"]),
            Ok(Comando::Atualizar {
                versao: None,
                so_verificar: true
            })
        );
        assert_eq!(
            pedir(&["atualizar", "v0.1.0-teste.1"]),
            Ok(Comando::Atualizar {
                versao: Versao::ler("v0.1.0-teste.1"),
                so_verificar: false
            })
        );
        assert_eq!(
            pedir(&["atualizar", "../x"]),
            Err(ErroDeUso::VersaoInvalida("../x".to_string()))
        );
        assert!(matches!(
            pedir(&["atualizar", "--verificar", "v1.0.0"]),
            Err(ErroDeUso::ArgumentoSobrando { .. })
        ));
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
                pasta: Some(PathBuf::from("roles"))
            })
        );
        assert_eq!(
            pedir(&["aplicar"]),
            Err(ErroDeUso::FaltaArgumento {
                comando: "aplicar".to_string(),
                falta: "o rolê",
            })
        );
    }

    #[test]
    fn f050_f054_ajustar_e_criar_leem_o_modo() {
        assert_eq!(
            pedir(&["ajustar", "x"]),
            Ok(Comando::Ajustar {
                caminho: PathBuf::from("x"),
                modo: ModoDeAjustar::Prompt,
            })
        );
        assert_eq!(
            pedir(&["ajustar", "x", "--resposta", "r.txt"]),
            Ok(Comando::Ajustar {
                caminho: PathBuf::from("x"),
                modo: ModoDeAjustar::Resposta(PathBuf::from("r.txt")),
            })
        );
        assert_eq!(
            pedir(&["criar", "editar", "vídeo"]),
            Ok(Comando::Criar(ModoDeCriar::Prompt(
                "editar vídeo".to_string()
            )))
        );
        assert_eq!(
            pedir(&["criar", "--resposta", "r.txt"]),
            Ok(Comando::Criar(ModoDeCriar::Resposta(PathBuf::from(
                "r.txt"
            ))))
        );
        // F-061: o agente vale em qualquer posição, como o --sim.
        for args in [
            &["ajustar", "x", "--agente", "pi"][..],
            &["ajustar", "--agente", "pi", "x"],
        ] {
            assert_eq!(
                pedir(args),
                Ok(Comando::Ajustar {
                    caminho: PathBuf::from("x"),
                    modo: ModoDeAjustar::Agente("pi".to_string()),
                })
            );
        }
        assert_eq!(
            pedir(&["criar", "editar", "vídeo", "--agente", "pi"]),
            Ok(Comando::Criar(ModoDeCriar::Agente {
                pedido: "editar vídeo".to_string(),
                agente: "pi".to_string(),
            }))
        );
        assert_eq!(pedir(&["mcp"]), Ok(Comando::Mcp { configurar: None }));
        assert_eq!(
            pedir(&["mcp", "--configurar", "pi"]),
            Ok(Comando::Mcp {
                configurar: Some("pi".to_string())
            })
        );
        for falta in [
            &["ajustar"][..],
            &["ajustar", "x", "--agente"],
            &["criar", "--agente", "pi"],
            &["mcp", "--configurar"],
            &["ajustar", "x", "--resposta"],
            &["criar"],
            &["criar", " "],
            &["criar", "--resposta"],
        ] {
            assert!(
                matches!(pedir(falta), Err(ErroDeUso::FaltaArgumento { .. })),
                "{falta:?}"
            );
        }
        // A confirmação do ajuste não tem atalho (D-025).
        for sobra in [
            &["ajustar", "x", "--sim"][..],
            &["ajustar", "x", "--resposta", "r", "--sim"],
            &["criar", "--sim"],
            &["criar", "vídeo", "--resposta", "r"],
            &["criar", "--resposta", "r", "--sim"],
            &["ajustar", "x", "--agente", "pi", "--sim"],
            &["ajustar", "x", "--agente", "pi", "--resposta", "r"],
            &["criar", "--resposta", "r", "--agente", "pi"],
            &["mcp", "pi"],
        ] {
            assert!(
                matches!(pedir(sobra), Err(ErroDeUso::ArgumentoSobrando { .. })),
                "{sobra:?}"
            );
        }
    }

    // F-060 AC-8: o comando que a pessoa copia não quebra nem roda outra coisa.
    #[test]
    fn f061_o_comando_devolvido_protege_o_caminho() {
        assert_eq!(entre_aspas("/home/ana/meu-role"), "/home/ana/meu-role");
        assert_eq!(entre_aspas("/a b; rm $x"), "'/a b; rm $x'");
        assert_eq!(entre_aspas("/d'ana"), r"'/d'\''ana'");
    }

    #[test]
    fn f021_lista_ver_e_o_menu_do_catalogo() {
        assert_eq!(pedir(&["lista"]), Ok(Comando::Lista));
        assert_eq!(
            pedir(&["ver", "pronto-para-estudar"]),
            Ok(Comando::Ver {
                id: "pronto-para-estudar".to_string()
            })
        );
        assert_eq!(pedir(&["menu"]), Ok(Comando::Menu { pasta: None }));
    }

    #[test]
    fn f022_sem_barra_e_id_do_catalogo_com_barra_e_pasta() {
        assert_eq!(
            id_do_catalogo(Path::new("pronto-para-estudar")),
            Some("pronto-para-estudar")
        );
        assert_eq!(id_do_catalogo(Path::new("./pronto-para-estudar")), None);
        assert_eq!(id_do_catalogo(Path::new("roles/estudar")), None);
        assert_eq!(id_do_catalogo(Path::new("/tmp/x")), None);
        // Fora da regra do id, o argumento é tratado como um caminho.
        assert_eq!(id_do_catalogo(Path::new("Meu.Role")), None);
        assert_eq!(id_do_catalogo(Path::new("..")), None);
    }

    #[test]
    fn f040_f044_o_inventario_vira_texto_com_cada_parte() {
        let texto = texto_do_inventario(&crate::inventario::testes::inventario_sensivel());
        for linha in [
            "  Distro        Ubuntu 24.04.1 LTS (ubuntu 24.04)\n",
            "  Arquitetura   x86_64\n",
            "  Kernel        6.8.0-49-generic\n",
            "  Início        systemd, UEFI\n",
            "  Idioma        pt_BR.UTF-8\n",
            "  Processador   Intel(R) Core(TM) i5 (4 núcleos, 8 threads)\n",
            "  Memória       16,0 GiB, e 2,0 GiB de swap\n",
            "  Disco livre   100,0 GiB em /\n",
            "  Disco         nvme0n1: SSD de 500,0 GiB, MODELO-SERIE-123\n",
            "  Vídeo         Intel (i915)\n",
            "  Pacotes       1 no dpkg\n",
            "  Serviços      4 instalados, 2 ativos, 1 com falha\n",
            "                com falha: backup@pessoa-secreta.service\n",
            "  enp3s0        cabo, up, 192.168.77.10/24\n",
            "  Rota padrão   enp3s0 por 192.168.77.1\n",
            "  DNS           9.9.9.9\n",
            "  aviso-secreto\n",
            "  bora inventario --resumo\n",
        ] {
            assert!(texto.contains(linha), "falta {linha:?} em:\n{texto}");
        }
    }

    #[test]
    fn f040_o_texto_do_inventario_nao_manda_comandos_ao_terminal() {
        let mut completo = crate::inventario::testes::inventario_sensivel();
        completo.hardware.discos[0].modelo = Some("disco\u{1b}[2Jlimpa".to_string());
        assert!(!texto_do_inventario(&completo).contains('\u{1b}'));
    }

    #[test]
    fn f002_a_memoria_e_arredondada_para_uma_casa() {
        // 16 316 412 KiB / 1 048 576 = 15,56 GiB; 1 572 864 KiB são 1,5 GiB.
        assert_eq!(em_gib(16_316_412), "15,6 GiB");
        assert_eq!(em_gib(1_572_864), "1,5 GiB");
        assert_eq!(em_gib(1_048_576), "1,0 GiB");
        assert_eq!(em_gib(0), "0,0 GiB");
        // Menos de 1 GiB sai em MiB: um disco de 40 MiB não é "0,0 GiB".
        assert_eq!(em_gib(40 * 1024), "40 MiB");
        assert_eq!(em_gib(1_048_575), "1023 MiB");
        // O maior valor possível não pode estourar a conta.
        assert!(em_gib(u64::MAX).ends_with(" GiB"));
    }
}
