// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! O resumo do inventário sem dados sensíveis (F-046), o que vai para o
//! prompt de ajuste na P5. É a fronteira 8 de `docs/architecture.md`.
//!
//! O resumo é montado campo a campo a partir do inventário completo, e não
//! copiado dele e depois limpo: um campo novo no inventário só entra no
//! resumo quando alguém o escreve aqui (D-059).

use super::Completo;
use super::servicos::modelo;
use serde::Serialize;

/// O que a IA fica sabendo da máquina.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Resumo {
    /// A versão do formato, a mesma do inventário.
    pub formato: u32,
    pub distro: DistroDoResumo,
    pub arquitetura: String,
    pub kernel: String,
    pub inicio: Option<String>,
    pub uefi: bool,
    pub sessoes: Vec<String>,
    pub idioma: Option<String>,
    pub processador: ProcessadorDoResumo,
    pub memoria_mib: u64,
    pub swap_mib: u64,
    pub disco_livre_mib: u64,
    pub discos: Vec<DiscoDoResumo>,
    pub placas_de_video: Vec<PlacaDoResumo>,
    /// Quantos pacotes tem cada banco, e não quais.
    pub pacotes: Vec<ContagemDePacotes>,
    /// Os serviços ativos e os com falha, sem o que vem depois do `@`.
    /// `None` sem systemd.
    pub servicos: Option<ServicosDoResumo>,
    pub rede: RedeDoResumo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DistroDoResumo {
    pub id: String,
    pub versao: Option<String>,
    pub parecida_com: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProcessadorDoResumo {
    pub modelo: Option<String>,
    pub nucleos: Option<u32>,
    pub threads: u32,
}

/// Um disco pelo tipo e pelo tamanho, sem o nome nem o modelo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiscoDoResumo {
    /// `ssd` ou `hd`.
    pub tipo: &'static str,
    pub removivel: bool,
    pub tamanho_mib: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlacaDoResumo {
    pub fabricante: String,
    pub driver: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContagemDePacotes {
    pub banco: String,
    pub quantos: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServicosDoResumo {
    pub ativos: Vec<String>,
    pub com_falha: Vec<String>,
}

/// A rede só pelo que ela tem, sem nome, endereço nem servidor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RedeDoResumo {
    pub interfaces_de_cabo: usize,
    pub interfaces_sem_fio: usize,
    /// Existe rota padrão: a máquina alcança fora da rede local.
    pub rota_padrao: bool,
}

impl Resumo {
    /// Monta o resumo do inventário completo.
    pub fn de(inventario: &Completo) -> Self {
        let sistema = &inventario.sistema;
        let hardware = &inventario.hardware;
        let processador = &hardware.processador;
        let contar = |tipo| {
            inventario
                .rede
                .interfaces
                .iter()
                .filter(|interface| interface.tipo == tipo)
                .count()
        };
        Self {
            formato: inventario.formato,
            distro: DistroDoResumo {
                id: sistema.distro.id.clone(),
                versao: sistema.distro.versao.clone(),
                parecida_com: sistema.distro.parecida_com.clone(),
            },
            arquitetura: sistema.arquitetura.clone(),
            kernel: sistema.kernel.clone(),
            inicio: sistema.inicio.clone(),
            uefi: sistema.uefi,
            sessoes: sistema.sessoes.clone(),
            idioma: sistema.idioma.clone(),
            processador: ProcessadorDoResumo {
                modelo: processador.modelo.clone(),
                nucleos: processador.nucleos,
                threads: processador.threads,
            },
            memoria_mib: hardware.memoria_total_kib / 1024,
            swap_mib: hardware.swap_total_kib / 1024,
            disco_livre_mib: hardware.disco_livre_kib / 1024,
            discos: hardware
                .discos
                .iter()
                .map(|disco| DiscoDoResumo {
                    tipo: if disco.rotacional { "hd" } else { "ssd" },
                    removivel: disco.removivel,
                    tamanho_mib: disco.tamanho_kib / 1024,
                })
                .collect(),
            placas_de_video: hardware
                .placas_de_video
                .iter()
                .map(|placa| PlacaDoResumo {
                    fabricante: placa.fabricante.clone(),
                    driver: placa.driver.clone(),
                })
                .collect(),
            pacotes: inventario
                .pacotes
                .iter()
                .map(|banco| ContagemDePacotes {
                    banco: banco.banco.clone(),
                    quantos: banco.pacotes.len(),
                })
                .collect(),
            servicos: inventario.servicos.as_ref().map(|servicos| {
                let nomes = |ativo: &str| {
                    let mut nomes: Vec<String> = servicos
                        .iter()
                        .filter(|servico| servico.ativo == ativo)
                        .map(|servico| sem_instancia(&servico.nome))
                        .collect();
                    nomes.sort();
                    nomes.dedup();
                    nomes
                };
                ServicosDoResumo {
                    ativos: nomes("active"),
                    com_falha: nomes("failed"),
                }
            }),
            rede: RedeDoResumo {
                interfaces_de_cabo: contar("cabo"),
                interfaces_sem_fio: contar("sem fio"),
                rota_padrao: inventario.rede.rota_padrao.is_some(),
            },
        }
    }
}

/// O nome de um serviço sem a instância, que pode ser um uid, um nome de
/// pessoa ou um caminho: `user@1000.service` vira `user@.service`.
fn sem_instancia(nome: &str) -> String {
    match nome.split_once('@') {
        Some((antes, _)) => modelo(nome).unwrap_or_else(|| format!("{antes}@")),
        None => nome.to_string(),
    }
}

#[cfg(test)]
mod testes {
    //! Os testes do F-046, pelos critérios de `docs/specs/F-040-inventario-completo.md`.

    use super::*;
    use crate::inventario::testes::inventario_sensivel;

    // F-046 AC-2: nenhum dado sensível aparece no resumo.
    #[test]
    fn f046_o_resumo_nao_leva_dado_sensivel() {
        let json = serde_json::to_string(&Resumo::de(&inventario_sensivel())).unwrap();
        for sensivel in [
            "maquina-secreta",
            "Fuso_Secreto",
            "MODELO-SERIE",
            "nvme0n1",
            "pacote-secreto",
            "1000",
            "pessoa-secreta",
            "enp3s0",
            "wlx00c0cafe0102",
            "aa:bb:cc",
            "00:c0:ca",
            "192.168.77",
            "10.99.88",
            "127.0.0.1",
            "9.9.9.9",
            "aviso-secreto",
        ] {
            assert!(!json.contains(sensivel), "o resumo leva {sensivel}: {json}");
        }
    }

    // F-046 AC-1: o que ajuda a ajustar um rolê está no resumo.
    #[test]
    fn f046_o_resumo_leva_o_que_ajuda_a_ajustar() {
        let resumo = Resumo::de(&inventario_sensivel());
        assert_eq!(resumo.distro.id, "ubuntu");
        assert_eq!(resumo.idioma.as_deref(), Some("pt_BR.UTF-8"));
        assert_eq!(resumo.memoria_mib, 16 * 1024);
        assert_eq!(resumo.swap_mib, 2 * 1024);
        assert_eq!(
            resumo.discos,
            [DiscoDoResumo {
                tipo: "ssd",
                removivel: false,
                tamanho_mib: 500 * 1024,
            }]
        );
        assert_eq!(resumo.placas_de_video[0].driver.as_deref(), Some("i915"));
        assert_eq!(
            resumo.pacotes,
            [ContagemDePacotes {
                banco: "dpkg".to_string(),
                quantos: 1,
            }]
        );
        assert_eq!(
            resumo.servicos,
            Some(ServicosDoResumo {
                ativos: vec!["cron.service".to_string(), "user@.service".to_string()],
                com_falha: vec!["backup@.service".to_string()],
            })
        );
        assert_eq!(
            resumo.rede,
            RedeDoResumo {
                interfaces_de_cabo: 1,
                interfaces_sem_fio: 1,
                rota_padrao: true,
            }
        );
    }

    #[test]
    fn f046_tira_a_instancia_do_nome_do_servico() {
        assert_eq!(sem_instancia("getty@tty1.service"), "getty@.service");
        assert_eq!(sem_instancia("cron.service"), "cron.service");
        assert_eq!(sem_instancia("estranho@sem-ponto"), "estranho@");
    }
}
