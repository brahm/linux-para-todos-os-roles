// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! Testes do `bora` como a pessoa o usa: o binário compilado, chamado com
//! argumentos, olhando o que sai na tela e o código de saída (F-001, F-002).
//! A lógica de cada parte é testada dentro do módulo dela, em `src/`.

use std::process::{Command, Output};

/// Roda o binário que o Cargo acabou de compilar para estes testes.
fn bora(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bora"))
        .args(args)
        .output()
        .expect("o binário do bora deveria rodar")
}

fn saida(resultado: &Output) -> String {
    String::from_utf8_lossy(&resultado.stdout).into_owned()
}

fn erro(resultado: &Output) -> String {
    String::from_utf8_lossy(&resultado.stderr).into_owned()
}

#[test]
fn f001_sem_argumentos_mostra_a_ajuda() {
    let resultado = bora(&[]);
    assert_eq!(resultado.status.code(), Some(0));
    assert!(saida(&resultado).contains("Uso: bora <comando>"));
    assert_eq!(erro(&resultado), "");
}

#[test]
fn f001_a_ajuda_lista_todos_os_comandos() {
    let texto = saida(&bora(&["ajuda"]));
    for comando in ["inventario", "ajuda", "versao"] {
        assert!(texto.contains(comando), "a ajuda não cita {comando}");
    }
}

#[test]
fn f001_a_versao_continua_em_zero_ponto_alguma_coisa() {
    let resultado = bora(&["versao"]);
    assert_eq!(resultado.status.code(), Some(0));
    // A versão fica em 0.x até o Brahm decidir que chegou a 1.0.0 (D-012).
    // Este teste só muda junto com essa decisão.
    let texto = saida(&resultado);
    assert!(texto.starts_with("bora 0."), "saiu: {texto}");
    assert!(texto.ends_with('\n'));
}

#[test]
fn f001_comando_desconhecido_sai_com_2_e_explica_no_erro() {
    let resultado = bora(&["formatar-tudo"]);
    assert_eq!(resultado.status.code(), Some(2));
    assert_eq!(saida(&resultado), "");
    let texto = erro(&resultado);
    assert!(texto.contains("formatar-tudo"));
    assert!(texto.contains("bora ajuda"));
}

#[test]
fn f002_o_inventario_mostra_a_maquina_em_que_roda() {
    // Roda de verdade, na máquina do teste: qualquer Linux tem os arquivos
    // que esta fatia lê. Os valores mudam de máquina para máquina, então o
    // teste confere só que as quatro linhas saíram.
    let resultado = bora(&["inventario"]);
    assert_eq!(
        resultado.status.code(),
        Some(0),
        "erro: {}",
        erro(&resultado)
    );
    let texto = saida(&resultado);
    for rotulo in ["Distro", "Arquitetura", "Kernel", "Memória"] {
        assert!(texto.contains(rotulo), "o inventário não traz {rotulo}");
    }
}
