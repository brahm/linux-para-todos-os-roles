// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! Ponto de entrada do `bora`. Só entrega os argumentos do terminal a
//! [`bora::cli`] e devolve ao sistema o código de saída que ele escolher.

use std::process::ExitCode;

fn main() -> ExitCode {
    // O primeiro argumento é o nome do programa, que não interessa ao `cli`.
    // O `args_os` existe porque o `args` entra em pânico quando um argumento
    // não é Unicode válido, e nada que a pessoa digite pode derrubar o bora.
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned());
    bora::cli::executar(args)
}
