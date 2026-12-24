// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! Os serviços instalados e o estado de cada um (F-043), pelo `systemctl`.
//! As quatro distros do MVP usam o systemd (D-032); sem ele, a lista fica
//! ausente, com um aviso.

use super::{Rodado, rodar};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Um serviço do systemd.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Servico {
    /// O nome da unidade, como `ssh.service`.
    pub nome: String,
    /// Se está ativo, como o systemd diz: `active`, `inactive`, `failed`.
    pub ativo: String,
    /// O estado em detalhe: `running`, `exited`, `dead`.
    pub estado: String,
    /// Se inicia sozinho: `enabled`, `disabled`, `static`, `masked`.
    /// `None` quando o systemd não diz (uma unidade gerada na hora).
    pub habilitado: Option<String>,
}

const LISTAR_UNIDADES: [&str; 6] = [
    "list-units",
    "--type=service",
    "--all",
    "--no-legend",
    "--plain",
    "--no-pager",
];
const LISTAR_ARQUIVOS: [&str; 5] = [
    "list-unit-files",
    "--type=service",
    "--no-legend",
    "--plain",
    "--no-pager",
];

/// Lê os serviços. `None` sem systemd, ou quando o `systemctl` falha.
pub(super) fn ler(avisos: &mut Vec<String>) -> Option<Vec<Servico>> {
    ler_com(Path::new("/run/systemd/system"), "systemctl", avisos)
}

/// [`ler`], com a pasta que marca o systemd e o programa a chamar.
fn ler_com(marca: &Path, systemctl: &str, avisos: &mut Vec<String>) -> Option<Vec<Servico>> {
    // É assim que o próprio systemd sabe se iniciou a máquina
    // (`sd_booted`). Num contêiner, o systemctl existe e não responde.
    if !marca.is_dir() {
        avisos.push("a máquina não iniciou pelo systemd: os serviços ficaram de fora".to_string());
        return None;
    }
    let mut saida = |argumentos: &[&str]| match rodar(systemctl, argumentos) {
        Rodado::Saida(texto) => Some(texto),
        Rodado::NaoExiste => {
            avisos.push("o systemctl não existe: os serviços ficaram de fora".to_string());
            None
        }
        Rodado::Falhou(motivo) => {
            avisos.push(format!("não consegui listar os serviços: {motivo}"));
            None
        }
    };
    let unidades = saida(&LISTAR_UNIDADES)?;
    let arquivos = saida(&LISTAR_ARQUIVOS)?;
    Some(interpretar(&unidades, &arquivos))
}

/// Junta as unidades carregadas (`list-units`: nome, carga, ativo, estado
/// e descrição) aos arquivos de unidade instalados (`list-unit-files`:
/// nome, habilitado e, no systemd mais novo, o padrão da distro).
///
/// Um arquivo que não está carregado é um serviço parado. Uma instância,
/// como `getty@tty1.service`, herda o habilitado do modelo
/// `getty@.service`. Os modelos sozinhos e as unidades citadas que não
/// existem (`not-found`) ficam de fora. Sai em ordem de nome.
pub(super) fn interpretar(unidades: &str, arquivos: &str) -> Vec<Servico> {
    let habilitado: BTreeMap<&str, &str> = arquivos
        .lines()
        .filter_map(|linha| {
            let mut campos = linha.split_whitespace();
            Some((campos.next()?, campos.next()?))
        })
        .collect();
    let mut servicos: BTreeMap<String, Servico> = BTreeMap::new();
    for linha in unidades.lines() {
        let campos: Vec<&str> = linha.split_whitespace().take(4).collect();
        let [nome, carga, ativo, estado] = campos[..] else {
            continue;
        };
        if carga == "not-found" {
            continue;
        }
        servicos.insert(
            nome.to_string(),
            Servico {
                nome: nome.to_string(),
                ativo: ativo.to_string(),
                estado: estado.to_string(),
                habilitado: None,
            },
        );
    }
    for nome in habilitado.keys().filter(|nome| !e_modelo(nome)) {
        servicos
            .entry((*nome).to_string())
            .or_insert_with(|| Servico {
                nome: (*nome).to_string(),
                ativo: "inactive".to_string(),
                estado: "dead".to_string(),
                habilitado: None,
            });
    }
    servicos
        .into_values()
        .map(|mut servico| {
            servico.habilitado = habilitado
                .get(servico.nome.as_str())
                .or_else(|| habilitado.get(modelo(&servico.nome)?.as_str()))
                .map(|estado| (*estado).to_string());
            servico
        })
        .collect()
}

/// Um modelo sem instância: `getty@.service`.
fn e_modelo(nome: &str) -> bool {
    nome.contains("@.")
}

/// O modelo de uma instância: `getty@tty1.service` dá `getty@.service`.
pub(super) fn modelo(nome: &str) -> Option<String> {
    let (antes, depois) = nome.split_once('@')?;
    let (_, tipo) = depois.rsplit_once('.')?;
    Some(format!("{antes}@.{tipo}"))
}

#[cfg(test)]
mod testes {
    //! Os testes do F-043, pelos critérios de `docs/specs/F-040-inventario-completo.md`.

    use super::*;
    use crate::arquivos::testes::Pasta;

    // Saídas do systemctl 255 do Ubuntu 24.04, com --plain e --no-legend.
    const UNIDADES: &str = "\
cron.service                loaded    active   running Regular background program processing daemon
getty@tty1.service          loaded    active   running Getty on tty1
ntp.service                 not-found inactive dead    ntp.service
snapd.service               loaded    failed   failed  Snap Daemon
user@1000.service           loaded    active   running User Manager for UID 1000
";
    const ARQUIVOS: &str = "\
cron.service                enabled         enabled
getty@.service              enabled         enabled
ssh.service                 disabled        enabled
snapd.service               enabled         enabled
user@.service               static          -
";

    fn servico(nome: &str, ativo: &str, estado: &str, habilitado: Option<&str>) -> Servico {
        Servico {
            nome: nome.to_string(),
            ativo: ativo.to_string(),
            estado: estado.to_string(),
            habilitado: habilitado.map(str::to_string),
        }
    }

    // F-043 AC-2: sem systemd, a lista fica ausente, com um aviso.
    #[test]
    fn f043_sem_systemd_a_lista_fica_ausente_com_aviso() {
        let pasta = Pasta::nova("sem-systemd");
        let mut avisos = Vec::new();
        // O programa daria certo: quem decide é a marca do systemd.
        assert_eq!(ler_com(&pasta.0.join("falta"), "true", &mut avisos), None);
        assert_eq!(avisos.len(), 1, "{avisos:?}");
        assert!(avisos[0].contains("não iniciou pelo systemd"));
    }

    // F-045 AC-4: com systemd, o systemctl que falta ou falha vira aviso.
    #[test]
    fn f045_systemctl_que_falta_ou_falha_vira_aviso() {
        let pasta = Pasta::nova("systemctl-ruim");
        for (programa, trecho) in [
            ("bora-nao-existe", "não existe"),
            ("false", "não consegui listar os serviços"),
        ] {
            let mut avisos = Vec::new();
            assert_eq!(ler_com(&pasta.0, programa, &mut avisos), None);
            assert_eq!(avisos.len(), 1, "{avisos:?}");
            assert!(avisos[0].contains(trecho), "{avisos:?}");
        }
    }

    // F-043 AC-1: as duas listas do systemctl viram uma.
    #[test]
    fn f043_junta_as_unidades_e_os_arquivos() {
        assert_eq!(
            interpretar(UNIDADES, ARQUIVOS),
            [
                servico("cron.service", "active", "running", Some("enabled")),
                servico("getty@tty1.service", "active", "running", Some("enabled")),
                servico("snapd.service", "failed", "failed", Some("enabled")),
                servico("ssh.service", "inactive", "dead", Some("disabled")),
                servico("user@1000.service", "active", "running", Some("static")),
            ]
        );
    }

    #[test]
    fn f043_saida_vazia_ou_quebrada_nao_inventa_servico() {
        assert_eq!(interpretar("", ""), []);
        assert_eq!(interpretar("so-o-nome.service\n\n", "sozinho\n"), []);
    }

    #[test]
    fn f043_acha_o_modelo_de_uma_instancia() {
        assert_eq!(
            modelo("getty@tty1.service").as_deref(),
            Some("getty@.service")
        );
        assert_eq!(modelo("cron.service"), None);
        assert!(e_modelo("user@.service"));
        assert!(!e_modelo("user@1000.service"));
    }
}
