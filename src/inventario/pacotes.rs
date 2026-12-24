// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! Os pacotes instalados (F-042), de cada banco de pacotes presente na
//! máquina: o `dpkg` (Debian e Ubuntu), o `rpm` (Fedora) e o `pacman`
//! (Arch). O inventário pergunta aos três, em vez de escolher pela distro,
//! para mostrar o que está na máquina e não o que se espera dela (D-058).

use super::{Rodado, rodar};
use serde::Serialize;

/// Os pacotes de um banco.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BancoDePacotes {
    /// O banco: `dpkg`, `rpm` ou `pacman`.
    pub banco: String,
    /// Os pacotes instalados, em ordem de nome.
    pub pacotes: Vec<Pacote>,
}

/// Um pacote instalado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pacote {
    pub nome: String,
    pub versao: String,
}

/// Um banco de pacotes: o comando que lista os instalados e a função que
/// lê a saída.
struct Banco {
    nome: &'static str,
    programa: &'static str,
    argumentos: &'static [&'static str],
    interpretar: fn(&str) -> Vec<Pacote>,
}

/// Os bancos das distros do MVP. O `dpkg` lista também o que foi removido
/// e deixou configuração, e por isso escreve o estado na frente.
const BANCOS: [Banco; 3] = [
    Banco {
        nome: "dpkg",
        programa: "dpkg-query",
        argumentos: &["-W", "-f=${db:Status-Status}\\t${Package}\\t${Version}\\n"],
        interpretar: interpretar_dpkg,
    },
    Banco {
        nome: "rpm",
        programa: "rpm",
        argumentos: &["-qa", "--qf", "%{NAME}\\t%{VERSION}-%{RELEASE}\\n"],
        interpretar: interpretar_separado_por_tab,
    },
    Banco {
        nome: "pacman",
        programa: "pacman",
        argumentos: &["-Q"],
        interpretar: interpretar_pacman,
    },
];

/// Lê os pacotes de cada banco presente.
pub(super) fn ler(avisos: &mut Vec<String>) -> Vec<BancoDePacotes> {
    BANCOS
        .iter()
        .filter_map(|banco| ler_banco(banco, avisos))
        .collect()
}

/// Lê um banco. Um comando que não existe é um banco que a máquina não
/// tem; um que falha vira aviso.
fn ler_banco(banco: &Banco, avisos: &mut Vec<String>) -> Option<BancoDePacotes> {
    match rodar(banco.programa, banco.argumentos) {
        Rodado::Saida(texto) => Some(BancoDePacotes {
            banco: banco.nome.to_string(),
            pacotes: ordenados((banco.interpretar)(&texto)),
        }),
        Rodado::NaoExiste => None,
        Rodado::Falhou(motivo) => {
            avisos.push(format!(
                "não consegui listar os pacotes do {}: {motivo}",
                banco.nome
            ));
            None
        }
    }
}

fn ordenados(mut pacotes: Vec<Pacote>) -> Vec<Pacote> {
    pacotes.sort_by(|a, b| a.nome.cmp(&b.nome).then_with(|| a.versao.cmp(&b.versao)));
    pacotes.dedup();
    pacotes
}

/// A saída do `dpkg-query`: `estado<TAB>nome<TAB>versão`. Só conta o que
/// está `installed`.
pub(super) fn interpretar_dpkg(texto: &str) -> Vec<Pacote> {
    texto
        .lines()
        .filter_map(|linha| linha.strip_prefix("installed\t"))
        .filter_map(|resto| pacote(resto.split_once('\t')?))
        .collect()
}

/// Linhas `nome<TAB>versão`, como o `rpm --qf` acima escreve.
pub(super) fn interpretar_separado_por_tab(texto: &str) -> Vec<Pacote> {
    texto
        .lines()
        .filter_map(|linha| pacote(linha.split_once('\t')?))
        .collect()
}

/// A saída do `pacman -Q`: `nome versão`.
pub(super) fn interpretar_pacman(texto: &str) -> Vec<Pacote> {
    texto
        .lines()
        .filter_map(|linha| pacote(linha.split_once(' ')?))
        .collect()
}

fn pacote((nome, versao): (&str, &str)) -> Option<Pacote> {
    let (nome, versao) = (nome.trim(), versao.trim());
    (!nome.is_empty()).then(|| Pacote {
        nome: nome.to_string(),
        versao: versao.to_string(),
    })
}

#[cfg(test)]
mod testes {
    //! Os testes do F-042, pelos critérios de `docs/specs/F-040-inventario-completo.md`.

    use super::*;

    fn p(nome: &str, versao: &str) -> Pacote {
        Pacote {
            nome: nome.to_string(),
            versao: versao.to_string(),
        }
    }

    /// Um banco falso que roda `programa`.
    fn banco(programa: &'static str, argumentos: &'static [&'static str]) -> Banco {
        Banco {
            nome: "falso",
            programa,
            argumentos,
            interpretar: interpretar_pacman,
        }
    }

    // F-042 AC-1: um banco presente é lido, e o que falta sai sem aviso.
    #[test]
    fn f042_banco_que_nao_existe_fica_de_fora_sem_aviso() {
        let mut avisos = Vec::new();
        assert_eq!(ler_banco(&banco("bora-nao-existe", &[]), &mut avisos), None);
        let lido = ler_banco(&banco("echo", &["bash 5.2"]), &mut avisos).unwrap();
        assert_eq!(lido.pacotes, [p("bash", "5.2")]);
        assert!(avisos.is_empty(), "{avisos:?}");
    }

    // F-045 AC-4: um banco que existe e falha vira aviso.
    #[test]
    fn f045_banco_que_falha_vira_aviso() {
        let mut avisos = Vec::new();
        assert_eq!(ler_banco(&banco("false", &[]), &mut avisos), None);
        assert_eq!(avisos.len(), 1, "{avisos:?}");
        assert!(avisos[0].contains("pacotes do falso"));
    }

    #[test]
    fn f042_le_os_pacotes_do_dpkg_so_os_instalados() {
        let saida = "installed\tbash\t5.2.21-2ubuntu4\n\
                     config-files\tvelho\t1.0\n\
                     not-installed\tsumido\t\n\
                     installed\tvlc\t3.0.20-3build6\n";
        assert_eq!(
            interpretar_dpkg(saida),
            [p("bash", "5.2.21-2ubuntu4"), p("vlc", "3.0.20-3build6")]
        );
    }

    #[test]
    fn f042_le_os_pacotes_do_rpm_e_do_pacman() {
        assert_eq!(
            interpretar_separado_por_tab("bash\t5.2.26-3.fc40\ngpg-pubkey\t1-2\n\n"),
            [p("bash", "5.2.26-3.fc40"), p("gpg-pubkey", "1-2")]
        );
        assert_eq!(
            interpretar_pacman("bash 5.2.037-1\nlinux 6.12.4.arch1-1\nlixo\n"),
            [p("bash", "5.2.037-1"), p("linux", "6.12.4.arch1-1")]
        );
    }

    #[test]
    fn f042_os_pacotes_saem_em_ordem_e_sem_repeticao() {
        // O rpm repete um pacote instalado para duas arquiteturas.
        assert_eq!(
            ordenados(vec![p("zsh", "1"), p("bash", "2"), p("zsh", "1")]),
            [p("bash", "2"), p("zsh", "1")]
        );
    }
}
