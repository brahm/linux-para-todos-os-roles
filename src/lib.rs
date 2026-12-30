// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! A biblioteca do `bora`, a ferramenta de terminal do Linux para todos os
//! rolês. O binário (`main.rs`) só chama [`cli::executar`]; tudo o que o
//! `bora` sabe fazer mora nos módulos daqui, para poder ser testado sem
//! abrir um terminal.
//!
//! As partes e as fronteiras entre elas estão em `docs/architecture.md`.
//! Hoje existem onze: [`cli`] e [`menus`], as únicas que leem argumentos e
//! escrevem na tela; [`inventario`], que olha a máquina; [`role`], o formato
//! e a validação do rolê; [`catalogo`], que baixa a lista e os rolês do
//! repositório oficial; [`executor`], que aplica, confere e desfaz;
//! [`arquivos`], a escrita em disco que recusa links simbólicos;
//! [`ajuste`], que monta o prompt para uma IA e valida a resposta; [`mcp`],
//! o protocolo do servidor que um agente de IA usa; [`agente`], que roda um
//! agente numa caixa de areia; e [`atualizacao`], que troca o próprio `bora`
//! pela versão nova.

pub mod agente;
pub mod ajuste;
pub mod arquivos;
pub mod atualizacao;
pub mod catalogo;
pub mod cli;
pub mod executor;
pub mod inventario;
pub mod mcp;
pub mod menus;
pub mod role;
