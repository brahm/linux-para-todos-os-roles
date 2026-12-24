// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! Os menus de terminal (F-016, D-013): escolher numa lista numerada,
//! confirmar com sim ou não, e o texto que descreve um rolê. Quem chama é
//! o `cli`, que costura os menus com as operações.
//!
//! Os menus são texto simples, linha a linha, sem cor e sem desenhar a
//! tela: funcionam em qualquer terminal, por SSH e com leitor de tela, e
//! dá para responder por um pipe. Cada função recebe a entrada e a saída,
//! para os testes usarem texto no lugar do terminal (fronteira 1 de
//! `docs/architecture.md`).

use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use crate::role::{self, ErroDoRole, Role};

/// Mostra as opções numeradas e devolve o índice escolhido (de 0), ou
/// `None` quando a pessoa aperta Enter sem número ou a entrada acaba.
///
/// Um número fora da lista, ou um texto, pede de novo, dizendo o motivo.
pub fn escolher(
    entrada: &mut dyn BufRead,
    saida: &mut dyn Write,
    titulo: &str,
    opcoes: &[String],
) -> io::Result<Option<usize>> {
    writeln!(saida, "\n{titulo}\n")?;
    for (i, opcao) in opcoes.iter().enumerate() {
        writeln!(saida, "  {}. {opcao}", i + 1)?;
    }
    loop {
        write!(saida, "\nEscolha um número, ou aperte Enter para sair: ")?;
        saida.flush()?;
        let Some(resposta) = ler_linha(entrada)? else {
            return Ok(None);
        };
        if resposta.is_empty() {
            return Ok(None);
        }
        match resposta.parse::<usize>() {
            Ok(numero) if (1..=opcoes.len()).contains(&numero) => return Ok(Some(numero - 1)),
            _ => writeln!(
                saida,
                "Não há a opção \"{}\": escolha de 1 a {}.",
                limpar(&resposta),
                opcoes.len()
            )?,
        }
    }
}

/// Faz uma pergunta de sim ou não. Só `s` ou `sim` (com qualquer
/// maiúscula) confirmam: Enter, outra resposta ou o fim da entrada dizem
/// não, porque o que vem depois muda a máquina.
pub fn confirmar(
    entrada: &mut dyn BufRead,
    saida: &mut dyn Write,
    pergunta: &str,
) -> io::Result<bool> {
    write!(saida, "{pergunta} [s/N] ")?;
    saida.flush()?;
    Ok(ler_linha(entrada)?
        .is_some_and(|resposta| matches!(resposta.to_lowercase().as_str(), "s" | "sim")))
}

/// Pede um texto de uma linha. Enter fica com o `padrao`, e o fim da
/// entrada dá `None`.
pub fn perguntar(
    entrada: &mut dyn BufRead,
    saida: &mut dyn Write,
    pergunta: &str,
    padrao: &str,
) -> io::Result<Option<String>> {
    write!(saida, "{pergunta} [{padrao}] ")?;
    saida.flush()?;
    Ok(ler_linha(entrada)?.map(|texto| match texto.as_str() {
        "" => padrao.to_string(),
        _ => texto,
    }))
}

/// Uma linha da entrada sem o fim de linha e os espaços das pontas;
/// `None` no fim da entrada.
fn ler_linha(entrada: &mut dyn BufRead) -> io::Result<Option<String>> {
    let mut linha = String::new();
    if entrada.read_line(&mut linha)? == 0 {
        return Ok(None);
    }
    Ok(Some(linha.trim().to_string()))
}

/// Os rolês de uma pasta: cada subpasta com um `role.toml`, em ordem de
/// nome, já lido e validado. Um rolê que não passa na validação vem com o
/// erro, para o menu mostrar o motivo em vez de sumir com ele.
pub fn roles_da_pasta(pasta: &Path) -> io::Result<Vec<(PathBuf, Result<Role, ErroDoRole>)>> {
    let mut pastas: Vec<PathBuf> = std::fs::read_dir(pasta)?
        .filter_map(|entrada| Some(entrada.ok()?.path()))
        .filter(|caminho| caminho.join(role::NOME_DO_MANIFESTO).is_file())
        .collect();
    pastas.sort();
    Ok(pastas
        .into_iter()
        .map(|caminho| {
            let lido = role::ler(&caminho);
            (caminho, lido)
        })
        .collect())
}

/// O texto completo de um rolê, para a pessoa ler antes de escolher o que
/// fazer: o nome, o resumo, a descrição, onde foi validado e o que impede
/// o rolê nesta máquina.
pub fn descrever(role: &Role, pendencias: &[String]) -> String {
    let manifesto = role.manifesto();
    // As distros de um rolê marcado são as do original, e não as dele.
    let validado = role::aviso_de_nao_validado(manifesto).unwrap_or_else(|| {
        let distros = role::nomes_das_distros(&manifesto.distros);
        let quem = match &manifesto.responsavel {
            Some(nome) => format!("\nResponsável: {nome}"),
            None => String::new(),
        };
        format!("Validado em: {distros}.{quem}")
    });
    let mut texto = format!(
        "{}\n{}\n\n{}\n\n{validado}\n",
        manifesto.nome,
        manifesto.resumo,
        manifesto.descricao.trim_end(),
    );
    if pendencias.is_empty() {
        texto.push_str("Esta máquina atende ao que o rolê pede.\n");
    } else {
        texto.push_str("Nesta máquina o rolê não pode ser aplicado:\n");
        for pendencia in pendencias {
            texto.push_str(&format!("  - {pendencia}\n"));
        }
    }
    texto
}

/// Troca por `?` o que não pode ir para a tela: caracteres de controle e de
/// inversão do texto (D-025), menos a quebra de linha. Para o que vem de
/// fora sem passar pela validação do rolê, como nomes de pasta e mensagens
/// de erro que citam o manifesto.
pub fn limpar(texto: &str) -> String {
    texto
        .chars()
        .map(|letra| {
            if letra != '\n' && role::e_caractere_proibido(letra) {
                '?'
            } else {
                letra
            }
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn escolher_com(respostas: &str, opcoes: &[&str]) -> (Option<usize>, String) {
        let opcoes: Vec<String> = opcoes.iter().map(|o| o.to_string()).collect();
        let mut saida = Vec::new();
        let escolha = escolher(&mut respostas.as_bytes(), &mut saida, "Rolês", &opcoes).unwrap();
        (escolha, String::from_utf8(saida).unwrap())
    }

    #[test]
    fn f016_escolhe_pelo_numero() {
        let (escolha, tela) = escolher_com("2\n", &["Estudar", "Jogar"]);
        assert_eq!(escolha, Some(1));
        assert!(tela.contains("  1. Estudar\n  2. Jogar\n"));
    }

    #[test]
    fn f016_numero_errado_pergunta_de_novo_e_enter_sai() {
        let (escolha, tela) = escolher_com("9\nabc\n\n", &["Estudar"]);
        assert_eq!(escolha, None);
        assert!(tela.contains("Não há a opção \"9\": escolha de 1 a 1."));
        assert!(tela.contains("Não há a opção \"abc\""));
        // O fim da entrada também sai, sem ficar em laço.
        assert_eq!(escolher_com("", &["Estudar"]).0, None);
        assert_eq!(escolher_com("0\n", &["Estudar"]).0, None);
    }

    #[test]
    fn f016_so_sim_confirma() {
        for (resposta, esperado) in [
            ("s\n", true),
            ("Sim\n", true),
            (" S \n", true),
            ("\n", false),
            ("n\n", false),
            ("yes\n", false),
            ("", false),
        ] {
            let mut saida = Vec::new();
            let confirmado = confirmar(&mut resposta.as_bytes(), &mut saida, "Aplicar?").unwrap();
            assert_eq!(confirmado, esperado, "{resposta:?}");
        }
    }

    #[test]
    fn f016_a_descricao_traz_o_texto_e_as_pendencias() {
        let role = role::interpretar(role::testes::EXEMPLO).unwrap();
        let texto = descrever(&role, &[]);
        assert!(texto.starts_with("Exemplo\nUm rolê pequeno para os testes\n\nInstala um editor"));
        assert!(texto.contains("Validado em: ubuntu 24.04, arch.\n"));
        // O total de passos somaria os de todas as distros: não aparece.
        assert!(!texto.contains("Passos"));
        assert!(texto.ends_with("Esta máquina atende ao que o rolê pede.\n"));
        let texto = descrever(&role, &["falta memória".to_string()]);
        assert!(texto.ends_with("não pode ser aplicado:\n  - falta memória\n"));
    }

    #[test]
    fn f016_limpar_tira_o_que_mandaria_comandos_ao_terminal() {
        assert_eq!(limpar("a\u{1b}[2Jb\u{202e}c\nd"), "a?[2Jb?c\nd");
    }
}
