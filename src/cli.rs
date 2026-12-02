// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! A linha de comando do `bora`: interpreta os argumentos, chama a parte que
//! faz o trabalho e escreve o resultado. Quem chama é o `main.rs`.
//!
//! É a única parte que lê argumentos e escreve na tela (fronteira 1 de
//! `docs/architecture.md`). As outras devolvem dados, e é aqui que eles
//! viram texto para uma pessoa.

use std::fmt;
use std::io::{self, Write};
use std::process::ExitCode;

use crate::inventario::{self, Inventario};

const VERSAO: &str = env!("CARGO_PKG_VERSION");
const SITE: &str = "https://brahm.github.io/linux-para-todos-os-roles/";

/// O código de saída de um comando mal escrito. É o mesmo que o shell e a
/// maioria das ferramentas usam, para um script saber separar "usei errado"
/// de "deu errado".
const SAIDA_DE_USO: u8 = 2;

/// O que a pessoa pediu ao `bora`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comando {
    Ajuda,
    Versao,
    Inventario,
}

/// Um pedido que o `bora` não entendeu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDeUso {
    ComandoDesconhecido(String),
    /// Nenhum comando recebe argumentos ainda.
    ArgumentoSobrando {
        comando: String,
        argumento: String,
    },
}

impl fmt::Display for ErroDeUso {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ComandoDesconhecido(comando) => {
                write!(f, "não conheço o comando \"{comando}\"")
            }
            Self::ArgumentoSobrando { comando, argumento } => {
                write!(
                    f,
                    "o comando \"{comando}\" não recebe argumentos, e veio \"{argumento}\""
                )
            }
        }
    }
}

impl std::error::Error for ErroDeUso {}

/// Descobre o comando a partir dos argumentos, sem o nome do programa.
///
/// Sem argumento nenhum, o comando é a ajuda. Os comandos aceitam o nome com
/// e sem acento, e a ajuda e a versão aceitam também as opções de costume
/// (`--help`, `-h`, `--version`, `-V`).
pub fn interpretar(args: impl IntoIterator<Item = String>) -> Result<Comando, ErroDeUso> {
    let mut args = args.into_iter();
    let Some(nome) = args.next() else {
        return Ok(Comando::Ajuda);
    };
    let comando = match nome.as_str() {
        "ajuda" | "--help" | "-h" => Comando::Ajuda,
        "versao" | "versão" | "--version" | "-V" => Comando::Versao,
        "inventario" | "inventário" => Comando::Inventario,
        _ => return Err(ErroDeUso::ComandoDesconhecido(nome)),
    };
    match args.next() {
        Some(argumento) => Err(ErroDeUso::ArgumentoSobrando {
            comando: nome,
            argumento,
        }),
        None => Ok(comando),
    }
}

/// Roda o `bora` com os argumentos dados e devolve o código de saída: 0
/// quando deu certo, 1 quando o comando falhou e 2 quando o pedido não foi
/// entendido. Escreve o resultado na saída padrão e os erros na de erro.
pub fn executar(args: impl IntoIterator<Item = String>) -> ExitCode {
    match interpretar(args) {
        Ok(Comando::Ajuda) => escrever(&ajuda()),
        Ok(Comando::Versao) => escrever(&format!("bora {VERSAO}\n")),
        Ok(Comando::Inventario) => match inventario::ler() {
            Ok(inventario) => escrever(&texto_do_inventario(&inventario)),
            Err(erro) => {
                avisar(&format!("o inventário não saiu: {erro}"));
                ExitCode::FAILURE
            }
        },
        Err(erro) => {
            avisar(&format!(
                "{erro}\nRode \"bora ajuda\" para ver os comandos."
            ));
            ExitCode::from(SAIDA_DE_USO)
        }
    }
}

/// Escreve o resultado de um comando na saída padrão.
fn escrever(texto: &str) -> ExitCode {
    let mut saida = io::stdout().lock();
    match saida
        .write_all(texto.as_bytes())
        .and_then(|()| saida.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        // `bora ajuda | head -1` fecha a saída antes da hora. Isso não é um
        // erro do bora, e com `println!` viraria um pânico.
        Err(erro) if erro.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(erro) => {
            avisar(&format!("não consegui escrever a saída: {erro}"));
            ExitCode::FAILURE
        }
    }
}

/// Escreve uma mensagem de erro, com o nome do programa na frente.
fn avisar(mensagem: &str) {
    // Se nem a saída de erro aceita texto, não sobra onde avisar: o código
    // de saída continua dizendo que falhou.
    let _ = writeln!(io::stderr(), "bora: {mensagem}");
}

fn ajuda() -> String {
    format!(
        "bora {VERSAO}, do Linux para todos os rolês

Uso: bora <comando>

Comandos:
  inventario   mostra o que o bora já sabe ler desta máquina
  ajuda        mostra esta ajuda
  versao       mostra a versão do bora

O bora ainda está no começo: aplicar, conferir e desfazer rolês chega nas
próximas fases. O roteiro e o painel do projeto estão em
{SITE}
"
    )
}

/// O inventário como texto para o terminal.
fn texto_do_inventario(inventario: &Inventario) -> String {
    let distro = &inventario.distro;
    let identificacao = match &distro.versao {
        Some(versao) => format!("{} {versao}", distro.id),
        None => distro.id.clone(),
    };
    format!(
        "Inventário desta máquina

  Distro        {} ({identificacao})
  Arquitetura   {}
  Kernel        {}
  Memória       {}

Esta é a primeira fatia do inventário. Pacotes, serviços e rede chegam
numa fase posterior do roteiro.
",
        distro.nome,
        inventario.arquitetura,
        inventario.kernel,
        memoria_em_gib(inventario.memoria_total_kib),
    )
}

/// A memória em gibibytes, com uma casa e vírgula decimal: `15,6 GiB`.
fn memoria_em_gib(kib: u64) -> String {
    const KIB_POR_GIB: u128 = 1024 * 1024;
    // A conta é feita em décimos e com inteiros, para arredondar igual em
    // toda máquina. O u128 existe para o maior u64 não estourar na conta.
    let decimos = (u128::from(kib) * 10 + KIB_POR_GIB / 2) / KIB_POR_GIB;
    format!("{},{} GiB", decimos / 10, decimos % 10)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::inventario::Distro;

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
            assert_eq!(pedir(&[nome]), Ok(Comando::Inventario), "{nome}");
        }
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
    }

    #[test]
    fn f002_o_inventario_vira_texto_com_os_quatro_dados() {
        let texto = texto_do_inventario(&Inventario {
            distro: Distro {
                id: "ubuntu".to_string(),
                nome: "Ubuntu 24.04.1 LTS".to_string(),
                versao: Some("24.04".to_string()),
            },
            arquitetura: "x86_64".to_string(),
            kernel: "6.8.0-49-generic".to_string(),
            memoria_total_kib: 16_316_412,
        });
        assert!(texto.contains("  Distro        Ubuntu 24.04.1 LTS (ubuntu 24.04)\n"));
        assert!(texto.contains("  Arquitetura   x86_64\n"));
        assert!(texto.contains("  Kernel        6.8.0-49-generic\n"));
        assert!(texto.contains("  Memória       15,6 GiB\n"));
    }

    #[test]
    fn f002_a_memoria_e_arredondada_para_uma_casa() {
        // 16 316 412 KiB / 1 048 576 = 15,56 GiB; 1 572 864 KiB são 1,5 GiB.
        assert_eq!(memoria_em_gib(16_316_412), "15,6 GiB");
        assert_eq!(memoria_em_gib(1_572_864), "1,5 GiB");
        assert_eq!(memoria_em_gib(1_048_576), "1,0 GiB");
        assert_eq!(memoria_em_gib(0), "0,0 GiB");
        // O maior valor possível não pode estourar a conta.
        assert!(memoria_em_gib(u64::MAX).ends_with(" GiB"));
    }
}
