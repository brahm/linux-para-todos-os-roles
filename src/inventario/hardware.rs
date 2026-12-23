// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! As especificações técnicas (F-040): o processador, a memória, os discos
//! e a placa de vídeo. Tudo vem do `/proc` e do `/sys`, que qualquer
//! pessoa lê sem root.

use super::{CAMINHO_DA_MEMORIA, Inventario, campo_do_meminfo, ler_se_der, ler_texto};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// As especificações técnicas da máquina.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hardware {
    pub processador: Processador,
    /// A memória total, em kibibytes.
    pub memoria_total_kib: u64,
    /// O swap total, em kibibytes. Zero quando não há swap.
    pub swap_total_kib: u64,
    /// O espaço livre na raiz do sistema, em kibibytes.
    pub disco_livre_kib: u64,
    pub discos: Vec<Disco>,
    pub placas_de_video: Vec<PlacaDeVideo>,
}

/// O processador, do `/proc/cpuinfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Processador {
    /// O nome comercial, como `Intel(R) Core(TM) i5-8250U CPU @ 1.60GHz`.
    /// Uma máquina ARM não o escreve.
    pub modelo: Option<String>,
    /// Os núcleos físicos. `None` quando o sistema não diz.
    pub nucleos: Option<u32>,
    /// Os processadores lógicos, que o sistema enxerga.
    pub threads: u32,
}

/// Um disco, de `/sys/block`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Disco {
    /// O nome do dispositivo, como `sda` ou `nvme0n1`.
    pub nome: String,
    /// O tamanho, em kibibytes.
    pub tamanho_kib: u64,
    /// O modelo, como o fabricante o escreve. Não vai para o resumo.
    pub modelo: Option<String>,
    /// Disco de prato (HD). `false` num SSD.
    pub rotacional: bool,
    /// Pendrive, cartão e afins.
    pub removivel: bool,
}

/// Uma placa de vídeo, de `/sys/class/drm`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlacaDeVideo {
    /// O nome do fabricante, quando o `bora` o conhece; senão, o id PCI.
    pub fabricante: String,
    /// O id PCI do fabricante, como `0x8086`.
    pub id_do_fabricante: String,
    /// O id PCI do dispositivo, como `0x5917`.
    pub id_do_dispositivo: String,
    /// O driver do kernel em uso, como `i915` ou `nvidia`.
    pub driver: Option<String>,
}

/// Lê o hardware. A memória e o disco livre vêm do inventário básico.
pub(super) fn ler(basico: &Inventario, avisos: &mut Vec<String>) -> Hardware {
    let processador = match ler_texto(Path::new("/proc/cpuinfo")) {
        Ok(texto) => interpretar_cpuinfo(&texto),
        Err(erro) => {
            avisos.push(format!("não consegui ler /proc/cpuinfo: {erro}"));
            Processador::default()
        }
    };
    let swap_total_kib = ler_se_der(CAMINHO_DA_MEMORIA)
        .and_then(|texto| campo_do_meminfo(&texto, "SwapTotal:"))
        .unwrap_or(0);
    Hardware {
        processador,
        memoria_total_kib: basico.memoria_total_kib,
        swap_total_kib,
        disco_livre_kib: basico.disco_livre_kib,
        discos: discos(avisos),
        placas_de_video: placas_de_video(),
    }
}

/// Interpreta o `/proc/cpuinfo`. Os threads são as entradas `processor`;
/// os núcleos, os pares diferentes de `physical id` e `core id`.
pub(super) fn interpretar_cpuinfo(texto: &str) -> Processador {
    let mut modelo = None;
    let mut threads = 0;
    let mut nucleos = BTreeSet::new();
    let mut pacote = None;
    for linha in texto.lines() {
        let Some((chave, valor)) = linha.split_once(':') else {
            continue;
        };
        let valor = valor.trim();
        match chave.trim() {
            "processor" => threads += 1,
            "model name" if modelo.is_none() && !valor.is_empty() => {
                modelo = Some(valor.to_string());
            }
            "physical id" => pacote = Some(valor.to_string()),
            "core id" => {
                nucleos.insert((pacote.clone(), valor.to_string()));
            }
            _ => {}
        }
    }
    Processador {
        modelo,
        nucleos: (!nucleos.is_empty()).then(|| u32::try_from(nucleos.len()).unwrap_or(u32::MAX)),
        threads,
    }
}

/// Os discos de `/sys/block`, em ordem de nome.
fn discos(avisos: &mut Vec<String>) -> Vec<Disco> {
    let entradas = match fs::read_dir("/sys/block") {
        Ok(entradas) => entradas,
        Err(erro) => {
            avisos.push(format!("não consegui ler /sys/block: {erro}"));
            return Vec::new();
        }
    };
    let mut discos: Vec<Disco> = entradas
        .filter_map(|entrada| {
            let nome = entrada.ok()?.file_name().into_string().ok()?;
            if !e_disco(&nome) {
                return None;
            }
            let pasta = Path::new("/sys/block").join(&nome);
            let numero =
                |arquivo: &str| -> Option<u64> { ler_se_der(pasta.join(arquivo))?.parse().ok() };
            // O `size` conta setores de 512 bytes, qualquer que seja o
            // setor do disco.
            let tamanho_kib = numero("size")? / 2;
            (tamanho_kib > 0).then(|| Disco {
                modelo: ler_se_der(pasta.join("device/model")).filter(|m| !m.is_empty()),
                rotacional: numero("queue/rotational") == Some(1),
                removivel: numero("removable") == Some(1),
                nome,
                tamanho_kib,
            })
        })
        .collect();
    discos.sort_by(|a, b| a.nome.cmp(&b.nome));
    discos
}

/// Um nome de `/sys/block` que é disco de verdade, e não um dispositivo
/// virtual: `loop` (as imagens do Snap), `ram`, `zram` (swap comprimido),
/// `dm-` (LVM e criptografia, por cima de um disco) e `md` (RAID, idem).
pub(super) fn e_disco(nome: &str) -> bool {
    !["loop", "ram", "zram", "dm-", "md"]
        .iter()
        .any(|prefixo| nome.starts_with(prefixo))
}

/// As placas de `/sys/class/drm/cardN`, em ordem de nome. As entradas
/// `card0-HDMI-A-1` são as saídas de vídeo, e não placas.
fn placas_de_video() -> Vec<PlacaDeVideo> {
    let Ok(entradas) = fs::read_dir("/sys/class/drm") else {
        // Sem a pasta, a máquina não tem placa com driver: um servidor sem
        // vídeo ou um contêiner. Não é erro.
        return Vec::new();
    };
    let mut nomes: Vec<String> = entradas
        .filter_map(|entrada| entrada.ok()?.file_name().into_string().ok())
        .filter(|nome| {
            nome.strip_prefix("card").is_some_and(|numero| {
                !numero.is_empty() && numero.bytes().all(|b| b.is_ascii_digit())
            })
        })
        .collect();
    nomes.sort();
    nomes
        .iter()
        .filter_map(|nome| {
            let pasta = Path::new("/sys/class/drm").join(nome).join("device");
            let id_do_fabricante = ler_se_der(pasta.join("vendor"))?;
            Some(PlacaDeVideo {
                fabricante: nome_do_fabricante(&id_do_fabricante)
                    .map_or_else(|| id_do_fabricante.clone(), str::to_string),
                id_do_dispositivo: ler_se_der(pasta.join("device")).unwrap_or_default(),
                driver: ler_se_der(pasta.join("uevent"))
                    .and_then(|texto| interpretar_driver(&texto)),
                id_do_fabricante,
            })
        })
        .collect()
}

/// O nome dos fabricantes de placa de vídeo mais comuns, pelo id PCI.
/// Os quatro últimos são as placas das máquinas virtuais.
pub(super) fn nome_do_fabricante(id: &str) -> Option<&'static str> {
    Some(match id.to_ascii_lowercase().as_str() {
        "0x8086" => "Intel",
        "0x1002" => "AMD",
        "0x10de" => "NVIDIA",
        "0x1af4" => "Virtio",
        "0x1234" => "QEMU",
        "0x15ad" => "VMware",
        "0x80ee" => "VirtualBox",
        _ => return None,
    })
}

/// O driver no `uevent` de um dispositivo: a linha `DRIVER=i915`.
pub(super) fn interpretar_driver(uevent: &str) -> Option<String> {
    uevent
        .lines()
        .find_map(|linha| linha.strip_prefix("DRIVER="))
        .filter(|driver| !driver.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod testes {
    //! Os testes do F-040, pelos critérios de `docs/specs/F-040-inventario-completo.md`.

    use super::*;

    // Um pedaço do /proc/cpuinfo de um processador de 2 núcleos e 4
    // threads: cada núcleo aparece duas vezes, com o mesmo core id.
    const CPUINFO: &str = "processor\t: 0
vendor_id\t: GenuineIntel
model name\t: Intel(R) Core(TM) i5-7200U CPU @ 2.50GHz
physical id\t: 0
core id\t\t: 0

processor\t: 1
model name\t: Intel(R) Core(TM) i5-7200U CPU @ 2.50GHz
physical id\t: 0
core id\t\t: 1

processor\t: 2
model name\t: Intel(R) Core(TM) i5-7200U CPU @ 2.50GHz
physical id\t: 0
core id\t\t: 0

processor\t: 3
model name\t: Intel(R) Core(TM) i5-7200U CPU @ 2.50GHz
physical id\t: 0
core id\t\t: 1
";

    #[test]
    fn f040_le_o_processador() {
        assert_eq!(
            interpretar_cpuinfo(CPUINFO),
            Processador {
                modelo: Some("Intel(R) Core(TM) i5-7200U CPU @ 2.50GHz".to_string()),
                nucleos: Some(2),
                threads: 4,
            }
        );
    }

    #[test]
    fn f040_processador_sem_modelo_nem_nucleos() {
        // O /proc/cpuinfo de uma máquina ARM não tem model name nem core id.
        let arm = "processor\t: 0\nBogoMIPS\t: 48.00\n\nprocessor\t: 1\nBogoMIPS\t: 48.00\n";
        assert_eq!(
            interpretar_cpuinfo(arm),
            Processador {
                modelo: None,
                nucleos: None,
                threads: 2,
            }
        );
        assert_eq!(interpretar_cpuinfo(""), Processador::default());
    }

    #[test]
    fn f040_le_o_swap() {
        let meminfo = "MemTotal: 100 kB\nSwapTotal:       2097148 kB\nSwapFree: 1 kB\n";
        assert_eq!(campo_do_meminfo(meminfo, "SwapTotal:"), Some(2_097_148));
        assert_eq!(campo_do_meminfo("MemTotal: 1 kB\n", "SwapTotal:"), None);
    }

    #[test]
    fn f040_deixa_de_fora_os_discos_virtuais() {
        for disco in ["sda", "nvme0n1", "vda", "mmcblk0", "sr0"] {
            assert!(e_disco(disco), "{disco}");
        }
        for virtual_ in ["loop0", "ram1", "zram0", "dm-0", "md127"] {
            assert!(!e_disco(virtual_), "{virtual_}");
        }
    }

    #[test]
    fn f040_le_o_fabricante_e_o_driver_da_placa_de_video() {
        assert_eq!(nome_do_fabricante("0x8086"), Some("Intel"));
        assert_eq!(nome_do_fabricante("0x10DE"), Some("NVIDIA"));
        assert_eq!(nome_do_fabricante("0x1af4"), Some("Virtio"));
        assert_eq!(nome_do_fabricante("0xabcd"), None);
        assert_eq!(
            interpretar_driver("DRIVER=i915\nPCI_CLASS=30000\n"),
            Some("i915".to_string())
        );
        assert_eq!(interpretar_driver("PCI_CLASS=30000\n"), None);
        assert_eq!(interpretar_driver("DRIVER=\n"), None);
    }
}
