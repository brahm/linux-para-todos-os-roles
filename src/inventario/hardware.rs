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
    let swap_total_kib = ler_se_der(CAMINHO_DA_MEMORIA)
        .and_then(|texto| campo_do_meminfo(&texto, "SwapTotal:"))
        .unwrap_or(0);
    Hardware {
        processador: processador(Path::new("/proc/cpuinfo"), avisos),
        memoria_total_kib: basico.memoria_total_kib,
        swap_total_kib,
        disco_livre_kib: basico.disco_livre_kib,
        discos: discos(Path::new("/sys/block"), avisos),
        placas_de_video: placas_de_video(Path::new("/sys/class/drm")),
    }
}

/// O processador, do arquivo `cpuinfo`. Sem ele, sai vazio e com um aviso.
fn processador(cpuinfo: &Path, avisos: &mut Vec<String>) -> Processador {
    match ler_texto(cpuinfo) {
        Ok(texto) => interpretar_cpuinfo(&texto),
        Err(erro) => {
            avisos.push(format!("não consegui ler {}: {erro}", cpuinfo.display()));
            Processador::default()
        }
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

/// Os discos de `blocos` (o `/sys/block`), em ordem de nome.
fn discos(blocos: &Path, avisos: &mut Vec<String>) -> Vec<Disco> {
    let entradas = match fs::read_dir(blocos) {
        Ok(entradas) => entradas,
        Err(erro) => {
            avisos.push(format!("não consegui ler {}: {erro}", blocos.display()));
            return Vec::new();
        }
    };
    let mut discos: Vec<Disco> = entradas
        .filter_map(|entrada| {
            let nome = entrada.ok()?.file_name().into_string().ok()?;
            if !e_disco(&nome) {
                return None;
            }
            let pasta = blocos.join(&nome);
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

/// As placas `cardN` de `drm` (o `/sys/class/drm`), em ordem de nome. As entradas
/// `card0-HDMI-A-1` são as saídas de vídeo, e não placas.
fn placas_de_video(drm: &Path) -> Vec<PlacaDeVideo> {
    let Ok(entradas) = fs::read_dir(drm) else {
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
            let pasta = drm.join(nome).join("device");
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
    use crate::arquivos::testes::Pasta;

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

    // F-040 AC-1: a falta do modelo não derruba o resto.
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

    // F-040 AC-2: o swap; o total está em f002_acha_a_memoria_total.
    #[test]
    fn f040_le_o_swap() {
        let meminfo = "MemTotal: 100 kB\nSwapTotal:       2097148 kB\nSwapFree: 1 kB\n";
        assert_eq!(campo_do_meminfo(meminfo, "SwapTotal:"), Some(2_097_148));
        assert_eq!(campo_do_meminfo("MemTotal: 1 kB\n", "SwapTotal:"), None);
    }

    /// Escreve os arquivos de um dispositivo falso, como o `/sys` os mostra.
    fn dispositivo(pasta: &Path, arquivos: &[(&str, &str)]) {
        for (nome, texto) in arquivos {
            let caminho = pasta.join(nome);
            fs::create_dir_all(caminho.parent().unwrap()).unwrap();
            fs::write(caminho, format!("{texto}\n")).unwrap();
        }
    }

    // F-040 AC-3: os dados de cada disco, sem os virtuais nem os vazios.
    #[test]
    fn f040_le_os_discos_e_pula_os_virtuais_e_os_vazios() {
        let pasta = Pasta::nova("sys-block");
        let disco = |nome: &str, setores: &str, rotacional: &str, removivel: &str| {
            dispositivo(
                &pasta.0.join(nome),
                &[
                    ("size", setores),
                    ("queue/rotational", rotacional),
                    ("removable", removivel),
                    ("device/model", nome),
                ],
            );
        };
        disco("sdb", "4096", "1", "1");
        disco("nvme0n1", "1000215216", "0", "0");
        // O leitor de CD sem disco tem tamanho zero.
        disco("sr0", "0", "1", "1");
        disco("loop0", "4096", "0", "0");
        disco("dm-0", "4096", "0", "0");
        let mut avisos = Vec::new();
        let esperado = |nome: &str, tamanho_kib, rotacional, removivel| Disco {
            nome: nome.to_string(),
            tamanho_kib,
            modelo: Some(nome.to_string()),
            rotacional,
            removivel,
        };
        assert_eq!(
            discos(&pasta.0, &mut avisos),
            [
                esperado("nvme0n1", 500_107_608, false, false),
                esperado("sdb", 2048, true, true),
            ]
        );
        assert!(avisos.is_empty());
    }

    // F-040 AC-4: a placa vem de cardN, e não das saídas de vídeo dela.
    #[test]
    fn f040_le_as_placas_de_video() {
        let pasta = Pasta::nova("sys-drm");
        let intel = [
            ("device/vendor", "0x8086"),
            ("device/device", "0x5917"),
            ("device/uevent", "DRIVER=i915"),
        ];
        dispositivo(&pasta.0.join("card0"), &intel);
        dispositivo(&pasta.0.join("card0-HDMI-A-1"), &intel);
        dispositivo(&pasta.0.join("renderD128"), &intel);
        let outra = [("device/vendor", "0xabcd"), ("device/device", "0x0001")];
        dispositivo(&pasta.0.join("card1"), &outra);
        assert_eq!(
            placas_de_video(&pasta.0),
            [
                PlacaDeVideo {
                    fabricante: "Intel".to_string(),
                    id_do_fabricante: "0x8086".to_string(),
                    id_do_dispositivo: "0x5917".to_string(),
                    driver: Some("i915".to_string()),
                },
                // Um fabricante desconhecido aparece pelo id.
                PlacaDeVideo {
                    fabricante: "0xabcd".to_string(),
                    id_do_fabricante: "0xabcd".to_string(),
                    id_do_dispositivo: "0x0001".to_string(),
                    driver: None,
                },
            ]
        );
    }

    // F-045 AC-4: o hardware que não pode ser lido vira aviso.
    #[test]
    fn f045_hardware_ilegivel_vira_aviso() {
        let pasta = Pasta::nova("sem-hardware");
        let falta = pasta.0.join("falta");
        let mut avisos = Vec::new();
        assert_eq!(processador(&falta, &mut avisos), Processador::default());
        assert_eq!(discos(&falta, &mut avisos), []);
        assert_eq!(avisos.len(), 2, "{avisos:?}");
        assert!(avisos.iter().all(|aviso| aviso.contains("falta")));
        // Uma máquina sem placa de vídeo é normal, e não um aviso.
        assert_eq!(placas_de_video(&falta), []);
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
