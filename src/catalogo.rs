// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! O catálogo oficial de rolês (F-020 a F-022, D-004, D-026, D-046): baixa a
//! lista de `roles/lista.toml` deste repositório e o rolê pedido, e só
//! entrega um rolê cuja soma SHA-256 confere com a da lista.
//!
//! É a única parte do `bora` que fala com a rede (fronteira 5 de
//! `docs/architecture.md`), e fala pelo `curl` do sistema, só por HTTPS e
//! com limite de tamanho e de tempo (D-045). Os testes usam uma rede falsa
//! no lugar do `curl`, pela interface [`Rede`].

use std::fmt;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde::Deserialize;

pub use crate::role::soma;
use crate::role::{self, ErroDoRole, Role};

/// Onde mora o catálogo: a pasta `roles/` da `main` deste repositório
/// (D-026, D-046). Só muda junto com o repositório oficial.
pub const ENDERECO: &str =
    "https://raw.githubusercontent.com/brahm/linux-para-todos-os-roles/main/roles/";

/// O nome da lista dentro da pasta do catálogo.
pub const NOME_DA_LISTA: &str = "lista.toml";

/// A versão do formato da lista que este `bora` lê.
pub const FORMATO_DA_LISTA: u32 = 1;

/// O maior tamanho aceito para a lista.
const LIMITE_DA_LISTA: u64 = 1024 * 1024;

/// Quantos segundos um download pode ficar abaixo de [`VELOCIDADE_MINIMA`]
/// antes de parar. Uma conexão que trava não pode deixar o `bora` parado
/// para sempre, mas uma conexão lenta tem de terminar: o cosign da
/// atualização tem uns 140 MB, e um tempo máximo total cortaria o download
/// em qualquer conexão abaixo de uns 20 Mbit/s.
const TEMPO_PARADO: &str = "60";

/// A velocidade, em bytes por segundo, abaixo da qual o download conta
/// como parado.
const VELOCIDADE_MINIMA: &str = "1024";

/// O que baixa um endereço. Na máquina é [`Curl`]; nos testes, uma rede
/// falsa.
pub trait Rede {
    /// Baixa o endereço inteiro, recusando o que passar de `limite` bytes.
    fn baixar(&mut self, endereco: &str, limite: u64) -> Result<Vec<u8>, ErroDoCatalogo>;
}

/// Baixa pelo `curl` do sistema (D-045). `Curl::default()` roda o `curl`
/// do PATH; os testes trocam o programa por um `curl` falso.
pub struct Curl {
    programa: PathBuf,
}

impl Default for Curl {
    fn default() -> Self {
        Self {
            programa: PathBuf::from("curl"),
        }
    }
}

impl Rede for Curl {
    fn baixar(&mut self, endereco: &str, limite: u64) -> Result<Vec<u8>, ErroDoCatalogo> {
        let mut filho = Command::new(&self.programa)
            // O -q vem primeiro, ou não vale: o curl não lê o ~/.curlrc,
            // que com sudo pode ser o de outra conta e mudar as opções.
            .args(["-q", "--proto", "=https", "--proto-redir", "=https"])
            .args([
                "--tlsv1.2",
                "--fail",
                "--silent",
                "--show-error",
                "--location",
            ])
            .args(["--connect-timeout", TEMPO_PARADO])
            .args([
                "--speed-limit",
                VELOCIDADE_MINIMA,
                "--speed-time",
                TEMPO_PARADO,
            ])
            .arg("--max-filesize")
            .arg(limite.to_string())
            .arg("--")
            .arg(endereco)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|causa| match causa.kind() {
                io::ErrorKind::NotFound => ErroDoCatalogo::SemCurl,
                _ => ErroDoCatalogo::Rede(format!("não consegui rodar o curl: {causa}")),
            })?;
        // O --max-filesize não vale quando o servidor não diz o tamanho:
        // lê um byte além do limite e para.
        let mut bytes = Vec::new();
        let leitura = filho
            .stdout
            .take()
            .map(|saida| saida.take(limite + 1).read_to_end(&mut bytes));
        if bytes.len() as u64 > limite {
            let _ = filho.kill();
            let _ = filho.wait();
            return Err(ErroDoCatalogo::Grande {
                endereco: endereco.to_string(),
            });
        }
        let mut erro = String::new();
        if let Some(saida) = filho.stderr.take() {
            let _ = saida.take(4096).read_to_string(&mut erro);
        }
        let status = filho
            .wait()
            .map_err(|causa| ErroDoCatalogo::Rede(format!("o curl sumiu: {causa}")))?;
        match leitura {
            Some(Ok(_)) if status.success() => Ok(bytes),
            Some(Err(causa)) => Err(ErroDoCatalogo::Rede(format!(
                "não consegui ler o que o curl baixou: {causa}"
            ))),
            _ => Err(ErroDoCatalogo::Rede(format!(
                "não consegui baixar {endereco}: {}",
                erro.trim()
            ))),
        }
    }
}

/// A lista de rolês do catálogo, `roles/lista.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lista {
    pub formato: u32,
    #[serde(default)]
    pub roles: Vec<Entrada>,
}

/// Um rolê da lista: o bastante para listar sem baixar cada um, e a soma
/// que o rolê baixado precisa ter.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entrada {
    pub id: String,
    pub nome: String,
    pub resumo: String,
    /// A soma SHA-256 do `role.toml`, em 64 letras hexadecimais minúsculas.
    pub sha256: String,
}

/// Por que o catálogo não entregou o que foi pedido.
#[derive(Debug)]
pub enum ErroDoCatalogo {
    /// O `curl` não está instalado (D-045).
    SemCurl,
    /// O download falhou: sem rede, endereço errado, servidor fora do ar.
    Rede(String),
    /// O que veio passa do tamanho aceito.
    Grande { endereco: String },
    /// A lista não tem a forma ou os valores esperados.
    Lista(String),
    /// A lista não tem um rolê com esse id.
    NaoExiste(String),
    /// O rolê baixado não tem a soma da lista: mudou no caminho ou a lista
    /// está velha. Não é usado.
    SomaErrada {
        id: String,
        esperada: String,
        baixada: String,
    },
    /// O rolê baixado tem a soma certa, mas foge do formato ou é de outro
    /// id.
    Role { id: String, erro: ErroDoRole },
}

impl fmt::Display for ErroDoCatalogo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SemCurl => write!(
                f,
                "o bora baixa o catálogo com o curl, e ele não está instalado"
            ),
            Self::Rede(texto) => write!(f, "{texto}"),
            Self::Grande { endereco } => write!(f, "{endereco} passa do tamanho aceito"),
            Self::Lista(texto) => write!(f, "a lista do catálogo foi recusada: {texto}"),
            Self::NaoExiste(id) => write!(
                f,
                "o catálogo não tem o rolê \"{id}\"; \"bora lista\" mostra os que existem"
            ),
            Self::SomaErrada {
                id,
                esperada,
                baixada,
            } => write!(
                f,
                "o rolê \"{id}\" chegou com a soma {baixada}, e a lista pede {esperada}; ele não foi usado"
            ),
            Self::Role { id, erro } => {
                write!(f, "o rolê \"{id}\" do catálogo foi recusado: {erro}")
            }
        }
    }
}

impl std::error::Error for ErroDoCatalogo {}

/// Interpreta e valida o texto da lista. Não toca em rede nem em disco.
///
/// Recusa outra versão do formato, campo desconhecido, id fora da regra
/// ou repetido, nome e resumo com caractere de controle e soma que não
/// tem 64 letras hexadecimais minúsculas.
pub fn interpretar_lista(texto: &str) -> Result<Lista, ErroDoCatalogo> {
    let lista: Lista =
        toml::from_str(texto).map_err(|erro| ErroDoCatalogo::Lista(erro.to_string()))?;
    if lista.formato != FORMATO_DA_LISTA {
        return Err(ErroDoCatalogo::Lista(format!(
            "ela é do formato {}, e este bora só conhece o formato {FORMATO_DA_LISTA}; atualize o bora",
            lista.formato
        )));
    }
    let mut vistos = std::collections::BTreeSet::new();
    for entrada in &lista.roles {
        let problema = if !role::e_id_de_role(&entrada.id) {
            Some("o id foge da regra")
        } else if !vistos.insert(entrada.id.as_str()) {
            Some("o id aparece duas vezes")
        } else if !e_linha(&entrada.nome, 60) || !e_linha(&entrada.resumo, 120) {
            Some("o nome ou o resumo não é uma linha curta de texto")
        } else if entrada.sha256.len() != 64
            || !entrada
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            Some("a soma não tem 64 letras hexadecimais minúsculas")
        } else {
            None
        };
        if let Some(problema) = problema {
            // O id pode ser o problema: vai pelo Debug, entre aspas e com
            // os caracteres de controle escapados.
            return Err(ErroDoCatalogo::Lista(format!(
                "no rolê {:?}, {problema}",
                entrada.id
            )));
        }
    }
    Ok(lista)
}

/// Uma linha de até `limite` caracteres, sem caractere de controle nem de
/// inversão do texto: a mesma regra do nome e do resumo do manifesto.
fn e_linha(texto: &str, limite: usize) -> bool {
    !texto.trim().is_empty()
        && texto.chars().count() <= limite
        && !texto.chars().any(role::e_caractere_proibido)
}

/// Baixa e valida a lista do catálogo (F-020).
pub fn baixar_lista(rede: &mut dyn Rede) -> Result<Lista, ErroDoCatalogo> {
    let endereco = format!("{ENDERECO}{NOME_DA_LISTA}");
    let bytes = rede.baixar(&endereco, LIMITE_DA_LISTA)?;
    let texto = String::from_utf8(bytes)
        .map_err(|_| ErroDoCatalogo::Lista("ela não está em UTF-8".to_string()))?;
    interpretar_lista(&texto)
}

/// Acha o rolê de id `id` na lista.
pub fn procurar<'a>(lista: &'a Lista, id: &str) -> Result<&'a Entrada, ErroDoCatalogo> {
    lista
        .roles
        .iter()
        .find(|entrada| entrada.id == id)
        .ok_or_else(|| ErroDoCatalogo::NaoExiste(id.to_string()))
}

/// Baixa o rolê da entrada, confere a soma antes de qualquer outra coisa e
/// só então o interpreta e valida (F-022, fronteira 5). O manifesto
/// precisa ter o mesmo id da lista.
pub fn baixar_role(rede: &mut dyn Rede, entrada: &Entrada) -> Result<Role, ErroDoCatalogo> {
    let endereco = format!("{ENDERECO}{}/{}", entrada.id, role::NOME_DO_MANIFESTO);
    let bytes = rede.baixar(&endereco, role::LIMITE_DO_MANIFESTO)?;
    let baixada = soma(&bytes);
    if baixada != entrada.sha256 {
        return Err(ErroDoCatalogo::SomaErrada {
            id: entrada.id.clone(),
            esperada: entrada.sha256.clone(),
            baixada,
        });
    }
    let erro = |erro| ErroDoCatalogo::Role {
        id: entrada.id.clone(),
        erro,
    };
    let texto = String::from_utf8(bytes).map_err(|_| {
        erro(ErroDoRole::Forma(
            "o manifesto não está em UTF-8".to_string(),
        ))
    })?;
    let baixado = role::interpretar(&texto).map_err(erro)?;
    if baixado.manifesto().id != entrada.id {
        return Err(erro(ErroDoRole::Problemas(vec![format!(
            "o manifesto tem o id \"{}\", e a lista diz \"{}\"",
            baixado.manifesto().id,
            entrada.id
        )])));
    }
    Ok(baixado)
}

/// O texto de `roles/lista.toml` para os rolês dados, em ordem de id, como
/// o teste `r004_` o confere e o reescreve. Cada item é o texto do
/// `role.toml` de um rolê já validado. Só os testes a usam.
#[cfg(test)]
fn escrever_lista(roles: &[(Role, Vec<u8>)]) -> String {
    let mut ordenados: Vec<&(Role, Vec<u8>)> = roles.iter().collect();
    ordenados.sort_by(|a, b| a.0.manifesto().id.cmp(&b.0.manifesto().id));
    // O cabeçalho SPDX abaixo é texto do arquivo gerado, não deste. A
    // reuse 6.x leria o resto da linha (`\n\`) como parte da licença e
    // acusaria uma expressão inválida; as marcas a fazem pular o trecho.
    // REUSE-IgnoreStart
    let mut texto = String::from(
        "# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors\n\
         # SPDX-License-Identifier: 0BSD\n\
         \n\
         # A lista do catálogo oficial (R-004, D-046), gerada dos rolês desta\n\
         # pasta. Não edite à mão: rode BORA_ATUALIZAR_LISTA=1 cargo test r004\n\
         # depois de mudar um rolê, e o teste confere a cópia a cada pull request.\n\
         \n\
         formato = 1\n",
    );
    // REUSE-IgnoreEnd
    for (lido, bytes) in ordenados {
        let manifesto = lido.manifesto();
        texto.push_str(&format!(
            "\n[[roles]]\nid = {}\nnome = {}\nresumo = {}\nsha256 = \"{}\"\n",
            toml_texto(&manifesto.id),
            toml_texto(&manifesto.nome),
            toml_texto(&manifesto.resumo),
            soma(bytes)
        ));
    }
    texto
}

/// Um texto em TOML, entre aspas e com os escapes certos. Os escapes de
/// um texto em JSON (`\"`, `\\`, `\n`, `\u0000`) valem igual em TOML.
#[cfg(test)]
fn toml_texto(texto: &str) -> String {
    serde_json::Value::String(texto.to_string()).to_string()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::arquivos::testes::Pasta;
    use std::collections::BTreeMap;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    /// Um `curl` falso: um script que anota os argumentos em `args` e roda
    /// `corpo` (o que ele escreve e com que código sai).
    fn curl_falso(pasta: &Pasta, corpo: &str) -> Curl {
        let programa = pasta.0.join("curl");
        let args = pasta.0.join("args");
        std::fs::write(
            &programa,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\n{corpo}\n",
                args.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&programa, std::fs::Permissions::from_mode(0o755)).unwrap();
        Curl { programa }
    }

    #[test]
    fn d045_o_curl_recebe_as_travas_na_ordem_certa() {
        let pasta = Pasta::na_vez("curl-args");
        let mut curl = curl_falso(&pasta, "printf ola");
        assert_eq!(curl.baixar("https://x/y", 10).unwrap(), b"ola");
        let args = std::fs::read_to_string(pasta.0.join("args")).unwrap();
        let args: Vec<&str> = args.lines().collect();
        // O -q só vale como primeiro argumento; o endereço vem depois do --.
        assert_eq!(args[0], "-q");
        assert_eq!(
            &args[1..5],
            ["--proto", "=https", "--proto-redir", "=https"]
        );
        let limite = args.iter().position(|a| *a == "--max-filesize").unwrap();
        assert_eq!(args[limite + 1], "10");
        assert_eq!(&args[args.len() - 2..], ["--", "https://x/y"]);
        // Um tempo total cortaria o cosign (uns 140 MB) numa conexão lenta:
        // só um download parado é interrompido.
        assert!(!args.contains(&"--max-time"));
        let parado = args.iter().position(|a| *a == "--speed-time").unwrap();
        assert_eq!(args[parado + 1], "60");
    }

    #[test]
    fn d045_o_curl_para_um_byte_depois_do_limite() {
        let pasta = Pasta::na_vez("curl-grande");
        // Um servidor que não diz o tamanho: o curl não barra, o bora barra.
        let mut curl = curl_falso(&pasta, "head -c 100000 /dev/zero");
        let erro = curl.baixar("https://x/y", 10).unwrap_err();
        assert!(matches!(erro, ErroDoCatalogo::Grande { .. }), "{erro}");
        let mut exato = curl_falso(&pasta, "printf 0123456789");
        assert_eq!(exato.baixar("https://x/y", 10).unwrap().len(), 10);
    }

    #[test]
    fn d045_sem_curl_e_com_falha_do_curl() {
        let pasta = Pasta::na_vez("curl-falha");
        let mut sumido = Curl {
            programa: pasta.0.join("nao-existe"),
        };
        assert!(matches!(
            sumido.baixar("https://x/y", 10),
            Err(ErroDoCatalogo::SemCurl)
        ));
        let mut falha = curl_falso(&pasta, "echo 'curl: (22) 404' >&2; exit 22");
        let erro = falha.baixar("https://x/y", 10).unwrap_err().to_string();
        assert!(erro.contains("404"), "{erro}");
    }

    /// Uma rede falsa: responde com o que estiver no mapa, pelo endereço.
    #[derive(Default)]
    struct Falsa(BTreeMap<String, Vec<u8>>);

    impl Rede for Falsa {
        fn baixar(&mut self, endereco: &str, limite: u64) -> Result<Vec<u8>, ErroDoCatalogo> {
            let bytes = self
                .0
                .get(endereco)
                .cloned()
                .ok_or_else(|| ErroDoCatalogo::Rede(format!("404 em {endereco}")))?;
            if bytes.len() as u64 > limite {
                return Err(ErroDoCatalogo::Grande {
                    endereco: endereco.to_string(),
                });
            }
            Ok(bytes)
        }
    }

    const ROLE: &str = r#"
formato = 1
id = "teste"
nome = "Teste"
resumo = "Um rolê do catálogo dos testes"
descricao = "Só um comando."
distros = [{ id = "ubuntu" }]
requisitos = { arquiteturas = ["x86_64"] }

[[passos]]
tipo = "comando"
descricao = "Não faz nada"
aplicar = ["true"]
conferir = ["true"]
desfazer = ["true"]
"#;

    fn catalogo(role: &str, soma_da_lista: &str) -> Falsa {
        let lista = format!(
            "formato = 1\n[[roles]]\nid = \"teste\"\nnome = \"Teste\"\nresumo = \"Um rolê\"\nsha256 = \"{soma_da_lista}\"\n"
        );
        let mut rede = Falsa::default();
        rede.0
            .insert(format!("{ENDERECO}lista.toml"), lista.into_bytes());
        rede.0.insert(
            format!("{ENDERECO}teste/role.toml"),
            role.as_bytes().to_vec(),
        );
        rede
    }

    #[test]
    fn f022_soma_conhecida() {
        assert_eq!(
            soma(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn f020_baixa_a_lista_e_f022_o_role_com_a_soma_certa() {
        let mut rede = catalogo(ROLE, &soma(ROLE.as_bytes()));
        let lista = baixar_lista(&mut rede).unwrap();
        assert_eq!(lista.roles.len(), 1);
        let entrada = procurar(&lista, "teste").unwrap();
        let baixado = baixar_role(&mut rede, entrada).unwrap();
        assert_eq!(baixado.manifesto().nome, "Teste");
        assert!(matches!(
            procurar(&lista, "outro"),
            Err(ErroDoCatalogo::NaoExiste(_))
        ));
    }

    #[test]
    fn f022_role_com_outra_soma_nao_e_usado() {
        let mut rede = catalogo(ROLE, &soma(b"outro texto"));
        let lista = baixar_lista(&mut rede).unwrap();
        let erro = baixar_role(&mut rede, &lista.roles[0]).unwrap_err();
        assert!(matches!(erro, ErroDoCatalogo::SomaErrada { .. }), "{erro}");
    }

    #[test]
    fn f022_role_de_outro_id_e_recusado() {
        let outro = ROLE.replace("id = \"teste\"", "id = \"outro\"");
        let mut rede = catalogo(&outro, &soma(outro.as_bytes()));
        let lista = baixar_lista(&mut rede).unwrap();
        let erro = baixar_role(&mut rede, &lista.roles[0]).unwrap_err();
        assert!(erro.to_string().contains("a lista diz \"teste\""), "{erro}");
    }

    #[test]
    fn f020_lista_fora_das_regras_e_recusada() {
        let boa = soma(b"x");
        let casos = [
            ("formato = 2\n", "formato 2"),
            ("formato = 1\nnovo = 1\n", "unknown field"),
            (
                &format!(
                    "formato = 1\n[[roles]]\nid = \"../x\"\nnome = \"a\"\nresumo = \"b\"\nsha256 = \"{boa}\"\n"
                ) as &str,
                "o id foge da regra",
            ),
            (
                &format!(
                    "formato = 1\n[[roles]]\nid = \"a\"\nnome = \"a\\u001b[2J\"\nresumo = \"b\"\nsha256 = \"{boa}\"\n"
                ),
                "linha curta",
            ),
            (
                "formato = 1\n[[roles]]\nid = \"a\"\nnome = \"a\"\nresumo = \"b\"\nsha256 = \"ABC\"\n",
                "64 letras",
            ),
            (
                &format!(
                    "formato = 1\n[[roles]]\nid = \"a\"\nnome = \"a\"\nresumo = \"b\"\nsha256 = \"{boa}\"\n[[roles]]\nid = \"a\"\nnome = \"a\"\nresumo = \"b\"\nsha256 = \"{boa}\"\n"
                ),
                "duas vezes",
            ),
        ];
        for (texto, motivo) in casos {
            let erro = interpretar_lista(texto).unwrap_err().to_string();
            assert!(erro.contains(motivo), "{texto:?}: {erro}");
        }
    }

    #[test]
    fn f020_lista_grande_ou_fora_do_utf8_e_recusada() {
        let mut rede = Falsa::default();
        rede.0.insert(
            format!("{ENDERECO}lista.toml"),
            vec![b'#'; LIMITE_DA_LISTA as usize + 1],
        );
        assert!(matches!(
            baixar_lista(&mut rede),
            Err(ErroDoCatalogo::Grande { .. })
        ));
        rede.0
            .insert(format!("{ENDERECO}lista.toml"), vec![0xff, 0xfe]);
        assert!(baixar_lista(&mut rede).is_err());
    }

    /// A pasta `roles/` do repositório: cada rolê dela é válido, e a lista
    /// é exatamente a que [`escrever_lista`] gera deles (R-004, D-046).
    /// `BORA_ATUALIZAR_LISTA=1 cargo test r004` reescreve a lista.
    #[test]
    fn r004_a_lista_confere_com_os_roles_da_pasta() {
        let pasta = Path::new(env!("CARGO_MANIFEST_DIR")).join("roles");
        let mut roles = Vec::new();
        let mut entradas: Vec<_> = std::fs::read_dir(&pasta)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_dir())
            .collect();
        entradas.sort();
        for caminho in entradas {
            let manifesto = caminho.join(role::NOME_DO_MANIFESTO);
            let bytes = std::fs::read(&manifesto).unwrap();
            let lido = role::ler(&manifesto).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(
                caminho.file_name().unwrap().to_str().unwrap(),
                lido.manifesto().id,
                "a pasta de um rolê tem o nome do id dele"
            );
            assert!(
                lido.manifesto().adaptado_para.is_empty(),
                // F-050 AC-18.
                "o catálogo só tem rolê validado: tire a marca depois de validar (D-062)"
            );
            roles.push((lido, bytes));
        }
        let esperada = escrever_lista(&roles);
        let caminho = pasta.join(NOME_DA_LISTA);
        if std::env::var_os("BORA_ATUALIZAR_LISTA").is_some() {
            std::fs::write(&caminho, &esperada).unwrap();
        }
        let atual = std::fs::read_to_string(&caminho).unwrap_or_default();
        assert_eq!(
            atual, esperada,
            "roles/lista.toml está velha: rode BORA_ATUALIZAR_LISTA=1 cargo test r004"
        );
        interpretar_lista(&atual).unwrap();
    }
}
