// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! A biblioteca do `bora`, a ferramenta de terminal do Linux para todos os
//! rolês. O binário (`main.rs`) só chama [`cli::executar`]; tudo o que o
//! `bora` sabe fazer mora nos módulos daqui, para poder ser testado sem
//! abrir um terminal.
//!
//! As partes e as fronteiras entre elas estão em `docs/architecture.md`.
//! Hoje existem duas: [`cli`], a única que lê argumentos e escreve na tela,
//! e [`inventario`], que olha a máquina e devolve dados.

pub mod arquivos;
pub mod cli;
pub mod executor;
pub mod inventario;
pub mod menus;
pub mod role;
