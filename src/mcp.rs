// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! O protocolo do servidor MCP do `bora` (F-060): recebe uma mensagem
//! JSON-RPC em texto e devolve a resposta em texto. Quem lê a entrada,
//! escreve na saída e faz o trabalho de cada ferramenta é o `cli`. A
//! especificação está em `docs/specs/F-060-mcp-e-agentes.md`.
//!
//! O MCP tem duas eras. Até a versão 2025-11-25, o cliente abre a conversa
//! com `initialize`. A partir da 2026-07-28 não há conversa: cada pedido
//! traz a versão dele no `_meta`. O servidor fala as duas, porque os
//! agentes ainda estão mudando de uma para a outra. As mensagens são
//! poucas, e por isso são escritas aqui, sem uma biblioteca de MCP.
//!
//! O que chega vem de um agente, e é dado não confiável (D-025).

use serde_json::{Value, json};

/// A versão sem sessão do protocolo.
const VERSAO_MODERNA: &str = "2026-07-28";

/// As versões com `initialize`, da mais nova para a mais velha.
const VERSOES_ANTIGAS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// O campo do `_meta` com a versão de um pedido moderno.
const CAMPO_DA_VERSAO: &str = "io.modelcontextprotocol/protocolVersion";

/// Os códigos de erro do JSON-RPC e, no último, o do MCP.
const JSON_QUEBRADO: i64 = -32700;
const PEDIDO_INVALIDO: i64 = -32600;
const METODO_DESCONHECIDO: i64 = -32601;
const PARAMETRO_INVALIDO: i64 = -32602;
const VERSAO_DESCONHECIDA: i64 = -32022;

/// O que o agente pediu ao `bora` por uma ferramenta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pedido {
    /// O prompt que ajusta um rolê a esta máquina.
    PedirAjuste { role: String },
    /// A resposta do modelo ao prompt do ajuste.
    EntregarAjuste { role: String, resposta: String },
    /// O prompt que cria um rolê.
    PedirCriacao { pedido: String },
    /// A resposta do modelo ao prompt da criação.
    EntregarCriacao { resposta: String },
}

/// Responde a uma mensagem do cliente. `None` quando ela não pede resposta.
///
/// `usar` faz o trabalho de uma ferramenta: `Ok` é o texto para o agente, e
/// `Err` é o motivo da falha, que o agente também lê, para corrigir.
pub fn responder(
    mensagem: &str,
    usar: impl FnOnce(Pedido) -> Result<String, String>,
) -> Option<String> {
    let Ok(mensagem) = serde_json::from_str::<Value>(mensagem) else {
        return Some(erro(
            &Value::Null,
            JSON_QUEBRADO,
            "a mensagem não é JSON",
            None,
        ));
    };
    let Some(metodo) = mensagem["method"].as_str() else {
        return Some(erro(
            &Value::Null,
            PEDIDO_INVALIDO,
            "a mensagem não é um pedido do JSON-RPC",
            None,
        ));
    };
    // Sem id é uma notificação, e ela nunca tem resposta.
    let id = mensagem.get("id")?;
    let parametros = &mensagem["params"];
    let versao = parametros["_meta"][CAMPO_DA_VERSAO].as_str();
    if let Some(pedida) = versao
        && pedida != VERSAO_MODERNA
    {
        let faladas: Vec<&str> = std::iter::once(VERSAO_MODERNA)
            .chain(VERSOES_ANTIGAS)
            .collect();
        return Some(erro(
            id,
            VERSAO_DESCONHECIDA,
            "o bora não fala esta versão do MCP",
            Some(json!({ "supported": faladas, "requested": pedida })),
        ));
    }

    let mut resultado = match metodo {
        "server/discover" => json!({
            "supportedVersions": [VERSAO_MODERNA],
            "capabilities": { "tools": {} },
            "instructions": INSTRUCOES,
            // A descrição do servidor só muda com o bora, e ele reabre.
            "ttlMs": 3_600_000,
            "cacheScope": "public",
        }),
        "initialize" => {
            let pedida = parametros["protocolVersion"].as_str().unwrap_or_default();
            // Numa versão que o bora não fala, ele oferece a mais nova que
            // conhece, e o cliente decide se segue.
            let versao = VERSOES_ANTIGAS
                .into_iter()
                .find(|v| *v == pedida)
                .unwrap_or(VERSOES_ANTIGAS[0]);
            json!({
                "protocolVersion": versao,
                "capabilities": { "tools": {} },
                "serverInfo": este_servidor(),
                "instructions": INSTRUCOES,
            })
        }
        "ping" => json!({}),
        "tools/list" => {
            let mut lista = json!({ "tools": ferramentas() });
            if versao.is_some() {
                lista["ttlMs"] = json!(3_600_000);
                lista["cacheScope"] = json!("public");
            }
            lista
        }
        "tools/call" => match ler_pedido(parametros) {
            Ok(pedido) => {
                let (texto, falhou) = match pedido.and_then(usar) {
                    Ok(texto) => (texto, false),
                    Err(motivo) => (motivo, true),
                };
                json!({ "content": [{ "type": "text", "text": texto }], "isError": falhou })
            }
            Err(desconhecida) => {
                return Some(erro(id, PARAMETRO_INVALIDO, &desconhecida, None));
            }
        },
        _ => {
            return Some(erro(
                id,
                METODO_DESCONHECIDO,
                &format!("o bora não tem o método {metodo}"),
                None,
            ));
        }
    };
    // Só a era moderna pede estes dois campos em todo resultado.
    if versao.is_some() || metodo == "server/discover" {
        resultado["resultType"] = json!("complete");
        resultado["_meta"] = json!({ "io.modelcontextprotocol/serverInfo": este_servidor() });
    }
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": resultado }).to_string())
}

fn erro(id: &Value, codigo: i64, mensagem: &str, dados: Option<Value>) -> String {
    let mut erro = json!({ "code": codigo, "message": mensagem });
    if let Some(dados) = dados {
        erro["data"] = dados;
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": erro }).to_string()
}

fn este_servidor() -> Value {
    json!({
        "name": "bora",
        "title": "bora, do Linux para todos os rolês",
        "version": env!("CARGO_PKG_VERSION"),
    })
}

/// O que o agente lê sobre o servidor antes de usar as ferramentas.
const INSTRUCOES: &str = "\
O bora aplica rolês: roteiros reversíveis que deixam um computador com Linux pronto para um uso. \
Para ajustar um rolê a esta máquina, chame pedir_ajuste, siga o prompt que ele devolve e chame entregar_ajuste com a resposta inteira. \
Para criar um rolê, faça o mesmo com pedir_criacao e entregar_criacao. \
Se a entrega for recusada, corrija o que o motivo diz e entregue de novo. \
Quando for aceita, mostre à pessoa o comando devolvido e peça que ela mesma o rode no terminal. \
Não rode esse comando nem confirme por ela: a confirmação é da pessoa.";

/// As ferramentas, sempre na mesma ordem.
fn ferramentas() -> Value {
    let role = json!({
        "type": "string",
        "description": "O id de um rolê do catálogo, como pronto-para-estudar, ou o caminho inteiro da pasta de um rolê deste computador, como /home/ana/meu-role.",
    });
    let resposta = json!({
        "type": "string",
        "description": "A resposta ao prompt: a explicação e o rolê inteiro em TOML, num único bloco de código marcado como toml.",
    });
    let ferramenta = |nome: &str, titulo: &str, descricao: &str, campos: Value, so_le: bool| {
        let obrigatorios: Vec<String> = campos
            .as_object()
            .map(|campos| campos.keys().cloned().collect())
            .unwrap_or_default();
        json!({
            "name": nome,
            "title": titulo,
            "description": descricao,
            "inputSchema": {
                "type": "object",
                "properties": campos,
                "required": obrigatorios,
                "additionalProperties": false,
            },
            "annotations": {
                "readOnlyHint": so_le,
                "destructiveHint": false,
                "openWorldHint": false,
            },
        })
    };
    json!([
        ferramenta(
            "pedir_ajuste",
            "Pedir o prompt de um ajuste",
            "Devolve o prompt para ajustar um rolê a esta máquina, com o rolê, o esquema e um resumo da máquina sem dados sensíveis.",
            json!({ "role": role }),
            true,
        ),
        ferramenta(
            "entregar_ajuste",
            "Entregar um rolê ajustado",
            "Valida o rolê ajustado e o guarda à espera da pessoa. Não aplica nada. Devolve o comando que a pessoa roda para ver a mudança e confirmar, ou o motivo da recusa.",
            json!({ "role": role, "resposta": resposta }),
            false,
        ),
        ferramenta(
            "pedir_criacao",
            "Pedir o prompt de um rolê novo",
            "Devolve o prompt para criar um rolê, com o esquema e um resumo desta máquina sem dados sensíveis.",
            json!({ "pedido": {
                "type": "string",
                "description": "O que o rolê deve fazer, nas palavras da pessoa.",
            } }),
            true,
        ),
        ferramenta(
            "entregar_criacao",
            "Entregar um rolê novo",
            "Valida o rolê novo e o guarda à espera da pessoa. Não aplica nada. Devolve o comando que a pessoa roda para ler o rolê e confirmar, ou o motivo da recusa.",
            json!({ "resposta": resposta }),
            false,
        ),
    ])
}

/// Lê a ferramenta e os argumentos de um `tools/call`. O erro de fora é o de
/// uma ferramenta que não existe, do protocolo; o de dentro é o de um
/// argumento, que o agente consegue corrigir.
fn ler_pedido(parametros: &Value) -> Result<Result<Pedido, String>, String> {
    let campo = |nome: &str| match parametros["arguments"][nome].as_str() {
        Some(texto) if !texto.trim().is_empty() => Ok(texto.to_string()),
        _ => Err(format!("falta o argumento {nome}, um texto")),
    };
    Ok(match parametros["name"].as_str().unwrap_or_default() {
        "pedir_ajuste" => campo("role").map(|role| Pedido::PedirAjuste { role }),
        "entregar_ajuste" => campo("role").and_then(|role| {
            campo("resposta").map(|resposta| Pedido::EntregarAjuste { role, resposta })
        }),
        "pedir_criacao" => campo("pedido").map(|pedido| Pedido::PedirCriacao { pedido }),
        "entregar_criacao" => {
            campo("resposta").map(|resposta| Pedido::EntregarCriacao { resposta })
        }
        outra => return Err(format!("o bora não tem a ferramenta {outra:?}")),
    })
}

#[cfg(test)]
mod testes {
    //! Os testes citam os critérios de `docs/specs/F-060-mcp-e-agentes.md`.

    use super::*;

    /// Responde sem esperar que uma ferramenta seja usada.
    fn sem_usar(mensagem: Value) -> Value {
        let resposta = responder(&mensagem.to_string(), |pedido| panic!("usou {pedido:?}"));
        serde_json::from_str(&resposta.unwrap()).unwrap()
    }

    fn moderno(metodo: &str, mut parametros: Value) -> Value {
        parametros["_meta"] = json!({
            CAMPO_DA_VERSAO: "2026-07-28",
            "io.modelcontextprotocol/clientCapabilities": {},
        });
        json!({ "jsonrpc": "2.0", "id": 7, "method": metodo, "params": parametros })
    }

    // F-060 AC-1: a era com initialize, na versão pedida ou na mais nova.
    #[test]
    fn f060_abre_a_conversa_nas_versoes_antigas() {
        for (pedida, falada) in [
            ("2024-11-05", "2024-11-05"),
            ("2025-11-25", "2025-11-25"),
            ("1999-01-01", "2025-11-25"),
        ] {
            let resposta = sem_usar(json!({
                "jsonrpc": "2.0", "id": "a", "method": "initialize",
                "params": { "protocolVersion": pedida, "capabilities": {} },
            }));
            assert_eq!(resposta["id"], "a");
            assert_eq!(resposta["result"]["protocolVersion"], falada);
            assert_eq!(resposta["result"]["serverInfo"]["name"], "bora");
            assert!(resposta["result"].get("resultType").is_none());
        }
    }

    // F-060 AC-1: a era sem sessão, com os campos que a versão 2026-07-28 exige.
    #[test]
    fn f060_responde_sem_sessao_na_versao_nova() {
        let descoberta = sem_usar(moderno("server/discover", json!({})));
        assert_eq!(
            descoberta["result"]["supportedVersions"],
            json!(["2026-07-28"])
        );
        let lista = sem_usar(moderno("tools/list", json!({})));
        for resposta in [&descoberta, &lista] {
            assert_eq!(resposta["result"]["resultType"], "complete");
            assert_eq!(resposta["result"]["cacheScope"], "public");
            assert!(resposta["result"]["ttlMs"].is_u64());
        }
        let nomes: Vec<&str> = lista["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            nomes,
            [
                "pedir_ajuste",
                "entregar_ajuste",
                "pedir_criacao",
                "entregar_criacao"
            ]
        );

        let mut futura = moderno("tools/list", json!({}));
        futura["params"]["_meta"][CAMPO_DA_VERSAO] = json!("2099-01-01");
        let resposta = sem_usar(futura);
        assert_eq!(resposta["error"]["code"], -32022);
        assert_eq!(resposta["error"]["data"]["requested"], "2099-01-01");
        assert_eq!(resposta["error"]["data"]["supported"][0], "2026-07-28");
    }

    // F-060 AC-3: o que chega errado vira erro, e a notificação fica sem resposta.
    #[test]
    fn f060_mensagem_errada_vira_erro() {
        for (mensagem, codigo) in [
            ("{", -32700),
            ("[]", -32600),
            ("null", -32600),
            (r#"{"jsonrpc":"2.0","id":1,"result":{}}"#, -32600),
            (
                r#"{"jsonrpc":"2.0","id":1,"method":"resources/list"}"#,
                -32601,
            ),
            (
                r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"aplicar"}}"#,
                -32602,
            ),
            (
                r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":[]}"#,
                -32602,
            ),
        ] {
            let resposta = responder(mensagem, |pedido| panic!("usou {pedido:?}")).unwrap();
            let resposta: Value = serde_json::from_str(&resposta).unwrap();
            assert_eq!(resposta["error"]["code"], codigo, "{mensagem}");
        }
        let aviso = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        assert_eq!(responder(aviso, |_| Ok(String::new())), None);
    }

    // F-060 AC-3 e AC-7: um argumento errado e uma recusa chegam ao agente como
    // resultado da ferramenta, para ele corrigir.
    #[test]
    fn f060_a_ferramenta_recebe_os_argumentos_e_devolve_o_motivo() {
        let chamada = |argumentos: Value| {
            moderno(
                "tools/call",
                json!({ "name": "entregar_ajuste", "arguments": argumentos }),
            )
        };
        let certa = chamada(json!({ "role": "exemplo", "resposta": "duas\nlinhas" }));
        let resposta = responder(&certa.to_string(), |pedido| {
            assert_eq!(
                pedido,
                Pedido::EntregarAjuste {
                    role: "exemplo".to_string(),
                    resposta: "duas\nlinhas".to_string(),
                }
            );
            Err("o motivo\nem duas linhas".to_string())
        })
        .unwrap();
        // F-060 AC-2: uma mensagem por linha.
        assert!(!resposta.contains('\n'));
        let resposta: Value = serde_json::from_str(&resposta).unwrap();
        assert_eq!(resposta["result"]["isError"], true);
        assert_eq!(
            resposta["result"]["content"][0]["text"],
            "o motivo\nem duas linhas"
        );

        for argumentos in [json!({}), json!({ "role": "x", "resposta": 3 }), json!(4)] {
            let resposta = sem_usar(chamada(argumentos));
            assert_eq!(resposta["result"]["isError"], true);
            let texto = resposta["result"]["content"][0]["text"].as_str().unwrap();
            assert!(texto.starts_with("falta o argumento"), "{texto}");
        }
    }
}
