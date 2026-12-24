// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! A configuração de rede (F-044): as interfaces, os endereços, a rota
//! padrão e os servidores DNS. Quase tudo aqui é dado sensível e fica fora
//! do resumo para a IA (D-059).

use super::{Rodado, ler_se_der, rodar};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::net::Ipv4Addr;
use std::path::Path;

/// A configuração de rede.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rede {
    /// As interfaces, em ordem de nome.
    pub interfaces: Vec<Interface>,
    /// Por onde sai o que não é da rede local. `None` sem rota padrão IPv4.
    pub rota_padrao: Option<RotaPadrao>,
    /// Os servidores DNS do `/etc/resolv.conf`. Com o systemd-resolved,
    /// é o endereço local dele, `127.0.0.53`.
    pub dns: Vec<String>,
}

/// Uma interface de rede.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Interface {
    /// O nome, como `enp3s0` ou `wlp2s0`.
    pub nome: String,
    /// `cabo`, `sem fio`, `loopback` ou `virtual` (ponte, VPN, contêiner).
    pub tipo: String,
    /// O estado do enlace, como o kernel diz: `up`, `down`, `unknown`.
    pub estado: String,
    /// O endereço físico. `None` numa interface que não tem.
    pub mac: Option<String>,
    /// Os endereços IP com o prefixo, como `192.168.0.10/24`.
    pub enderecos: Vec<String>,
}

/// A rota padrão IPv4.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RotaPadrao {
    pub interface: String,
    /// O roteador. `None` numa rota sem gateway, como a de uma VPN.
    pub gateway: Option<String>,
}

/// O tipo de enlace do loopback em `/sys/class/net/*/type` (o
/// `ARPHRD_LOOPBACK` do kernel).
const ENLACE_LOOPBACK: &str = "772";

/// Lê a rede. Sem o comando `ip`, as interfaces saem sem endereço.
pub(super) fn ler(avisos: &mut Vec<String>) -> Rede {
    let enderecos = enderecos("ip", avisos);
    Rede {
        interfaces: interfaces(Path::new("/sys/class/net"), enderecos, avisos),
        rota_padrao: ler_se_der("/proc/net/route").and_then(|texto| interpretar_rota(&texto)),
        dns: ler_se_der("/etc/resolv.conf")
            .map(|texto| interpretar_resolv(&texto))
            .unwrap_or_default(),
    }
}

/// Os endereços de cada interface, pelo programa `ip`. Sem ele, ou sem uma
/// resposta que dê para ler, sai vazio e com um aviso.
fn enderecos(ip: &str, avisos: &mut Vec<String>) -> BTreeMap<String, Vec<String>> {
    let motivo = match rodar(ip, &["-j", "address", "show"]) {
        Rodado::Saida(texto) => match interpretar_ip(&texto) {
            Some(enderecos) => return enderecos,
            None => "o ip respondeu algo que não é a lista de endereços".to_string(),
        },
        Rodado::NaoExiste => {
            "o comando ip não existe: as interfaces saíram sem endereço".to_string()
        }
        Rodado::Falhou(motivo) => format!("não consegui ler os endereços com o ip: {motivo}"),
    };
    avisos.push(motivo);
    BTreeMap::new()
}

/// As interfaces de `rede` (o `/sys/class/net`), em ordem de nome, com os
/// `enderecos` de cada uma.
fn interfaces(
    rede: &Path,
    mut enderecos: BTreeMap<String, Vec<String>>,
    avisos: &mut Vec<String>,
) -> Vec<Interface> {
    let entradas = match fs::read_dir(rede) {
        Ok(entradas) => entradas,
        Err(erro) => {
            avisos.push(format!("não consegui ler {}: {erro}", rede.display()));
            return Vec::new();
        }
    };
    let mut interfaces: Vec<Interface> = entradas
        .filter_map(|entrada| entrada.ok()?.file_name().into_string().ok())
        .map(|nome| {
            let pasta = rede.join(&nome);
            Interface {
                tipo: tipo(
                    ler_se_der(pasta.join("type")).as_deref(),
                    pasta.join("wireless").is_dir(),
                    pasta.join("device").exists(),
                )
                .to_string(),
                estado: ler_se_der(pasta.join("operstate"))
                    .unwrap_or_else(|| "unknown".to_string()),
                mac: ler_se_der(pasta.join("address"))
                    .filter(|mac| !mac.is_empty() && mac != "00:00:00:00:00:00"),
                enderecos: enderecos.remove(&nome).unwrap_or_default(),
                nome,
            }
        })
        .collect();
    interfaces.sort_by(|a, b| a.nome.cmp(&b.nome));
    interfaces
}

/// O tipo de uma interface: o loopback pelo tipo de enlace, a sem fio pela
/// pasta `wireless`, e a de cabo por ter um dispositivo de verdade por
/// trás. O resto (ponte, VPN, a rede de um contêiner) é virtual.
pub(super) fn tipo(enlace: Option<&str>, sem_fio: bool, dispositivo: bool) -> &'static str {
    if enlace == Some(ENLACE_LOOPBACK) {
        "loopback"
    } else if sem_fio {
        "sem fio"
    } else if dispositivo {
        "cabo"
    } else {
        "virtual"
    }
}

/// Os endereços de cada interface, da saída de `ip -j address show`:
/// `[{"ifname": "eth0", "addr_info": [{"local": "10.0.0.2", "prefixlen": 24}]}]`.
/// `None` quando o texto não é essa lista.
pub(super) fn interpretar_ip(json: &str) -> Option<BTreeMap<String, Vec<String>>> {
    let lista: Vec<serde_json::Value> = serde_json::from_str(json).ok()?;
    Some(
        lista
            .iter()
            .filter_map(|interface| {
                let nome = interface["ifname"].as_str()?;
                let enderecos = interface["addr_info"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|endereco| {
                        let local = endereco["local"].as_str()?;
                        let prefixo = endereco["prefixlen"].as_u64()?;
                        Some(format!("{local}/{prefixo}"))
                    })
                    .collect();
                Some((nome.to_string(), enderecos))
            })
            .collect(),
    )
}

/// A rota padrão IPv4 do `/proc/net/route`: a linha de destino
/// `00000000`. Com duas (cabo e sem fio ligados), vale a de menor métrica,
/// como o kernel escolhe. O kernel escreve o gateway em hexadecimal, na
/// ordem de bytes da máquina.
pub(super) fn interpretar_rota(texto: &str) -> Option<RotaPadrao> {
    texto
        .lines()
        .skip(1)
        .filter_map(|linha| {
            let campos: Vec<&str> = linha.split_whitespace().collect();
            let [interface, "00000000", gateway, _, _, _, metrica, ..] = campos[..] else {
                return None;
            };
            let gateway = u32::from_str_radix(gateway, 16).ok()?;
            let rota = RotaPadrao {
                interface: interface.to_string(),
                gateway: (gateway != 0).then(|| Ipv4Addr::from(gateway.to_ne_bytes()).to_string()),
            };
            Some((metrica.parse::<u32>().ok()?, rota))
        })
        .min_by_key(|(metrica, _)| *metrica)
        .map(|(_, rota)| rota)
}

/// Os servidores das linhas `nameserver` de um `resolv.conf`.
pub(super) fn interpretar_resolv(texto: &str) -> Vec<String> {
    texto
        .lines()
        .filter_map(|linha| {
            let mut campos = linha.split_whitespace();
            (campos.next()? == "nameserver").then(|| campos.next().map(str::to_string))?
        })
        .collect()
}

#[cfg(test)]
mod testes {
    //! Os testes do F-044, pelos critérios de `docs/specs/F-040-inventario-completo.md`.

    use super::*;
    use crate::arquivos::testes::Pasta;

    /// Um `/sys/class/net` falso, com o loopback, uma de cabo e uma sem fio.
    fn rede_falsa(nome: &str) -> Pasta {
        let pasta = Pasta::nova(nome);
        for (interface, enlace, estado, mac, subpasta) in [
            ("lo", "772", "unknown", "00:00:00:00:00:00", None),
            ("enp3s0", "1", "up", "aa:bb:cc:dd:ee:01", Some("device")),
            ("wlp2s0", "1", "down", "aa:bb:cc:dd:ee:02", Some("wireless")),
        ] {
            let base = pasta.0.join(interface);
            fs::create_dir_all(base.join(subpasta.unwrap_or(""))).unwrap();
            for (arquivo, texto) in [("type", enlace), ("operstate", estado), ("address", mac)] {
                fs::write(base.join(arquivo), format!("{texto}\n")).unwrap();
            }
        }
        pasta
    }

    // F-044 AC-1: cada interface com o tipo, o estado, o MAC e os endereços.
    #[test]
    fn f044_le_as_interfaces() {
        let pasta = rede_falsa("sys-net");
        let mut avisos = Vec::new();
        let enderecos =
            BTreeMap::from([("enp3s0".to_string(), vec!["192.168.0.10/24".to_string()])]);
        let interface = |nome: &str, tipo: &str, estado: &str, mac: Option<&str>| Interface {
            nome: nome.to_string(),
            tipo: tipo.to_string(),
            estado: estado.to_string(),
            mac: mac.map(str::to_string),
            enderecos: Vec::new(),
        };
        let mut cabo = interface("enp3s0", "cabo", "up", Some("aa:bb:cc:dd:ee:01"));
        cabo.enderecos.push("192.168.0.10/24".to_string());
        assert_eq!(
            interfaces(&pasta.0, enderecos, &mut avisos),
            [
                cabo,
                interface("lo", "loopback", "unknown", None),
                interface("wlp2s0", "sem fio", "down", Some("aa:bb:cc:dd:ee:02")),
            ]
        );
        assert!(avisos.is_empty());
    }

    // F-044 AC-2: sem o ip, as interfaces saem sem endereço, com um aviso.
    #[test]
    fn f044_sem_o_ip_as_interfaces_saem_sem_endereco() {
        let pasta = rede_falsa("sem-ip");
        let mut avisos = Vec::new();
        let enderecos = enderecos("bora-nao-existe", &mut avisos);
        let interfaces = interfaces(&pasta.0, enderecos, &mut avisos);
        assert_eq!(interfaces.len(), 3);
        assert!(interfaces.iter().all(|i| i.enderecos.is_empty()));
        assert_eq!(avisos.len(), 1, "{avisos:?}");
        assert!(avisos[0].contains("o comando ip não existe"));
    }

    // F-045 AC-4: a rede que não pode ser lida vira aviso.
    #[test]
    fn f045_rede_ilegivel_vira_aviso() {
        // O `false` falha; o `true` dá certo e não escreve o JSON esperado.
        for programa in ["false", "true"] {
            let mut avisos = Vec::new();
            assert!(enderecos(programa, &mut avisos).is_empty());
            assert_eq!(avisos.len(), 1, "{programa}: {avisos:?}");
        }
        let pasta = Pasta::nova("sem-rede");
        let mut avisos = Vec::new();
        let falta = pasta.0.join("falta");
        assert_eq!(interfaces(&falta, BTreeMap::new(), &mut avisos), []);
        assert_eq!(avisos.len(), 1, "{avisos:?}");
    }

    #[test]
    fn f044_le_os_enderecos_do_ip() {
        let json = r#"[{"ifindex":1,"ifname":"lo","addr_info":[
            {"family":"inet","local":"127.0.0.1","prefixlen":8},
            {"family":"inet6","local":"::1","prefixlen":128}]},
            {"ifindex":2,"ifname":"wlp2s0","addr_info":[]},
            {"ifindex":3,"ifname":"enp3s0","addr_info":[
            {"family":"inet","local":"192.168.0.10","prefixlen":24}]}]"#;
        let enderecos = interpretar_ip(json).unwrap();
        assert_eq!(enderecos["lo"], ["127.0.0.1/8", "::1/128"]);
        assert!(enderecos["wlp2s0"].is_empty());
        assert_eq!(enderecos["enp3s0"], ["192.168.0.10/24"]);
        assert_eq!(interpretar_ip("não é json"), None);
        assert_eq!(interpretar_ip("{}"), None);
    }

    #[test]
    fn f044_le_a_rota_padrao() {
        let rotas = "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\n\
                     enp3s0\t0000A8C0\t00000000\t0001\t0\t0\t100\t00FFFFFF\n\
                     enp3s0\t00000000\t0100A8C0\t0003\t0\t0\t100\t00000000\n";
        let esperado = Ipv4Addr::from(0x0100_A8C0_u32.to_ne_bytes()).to_string();
        assert_eq!(
            interpretar_rota(rotas),
            Some(RotaPadrao {
                interface: "enp3s0".to_string(),
                gateway: Some(esperado),
            })
        );
        // Numa máquina x86_64, a do MVP (D-047), o gateway é 192.168.0.1.
        #[cfg(target_endian = "little")]
        assert_eq!(
            interpretar_rota(rotas).unwrap().gateway.as_deref(),
            Some("192.168.0.1")
        );
        let sem_padrao = "Iface\tDestination\tGateway\n eth0\t0000A8C0\t00000000\t1\t0\t0\t0\n";
        assert_eq!(interpretar_rota(sem_padrao), None);
        let vpn = "Iface\tDestination\tGateway\ntun0\t00000000\t00000000\t1\t0\t0\t0\n";
        assert_eq!(interpretar_rota(vpn).unwrap().gateway, None);
        // Cabo e sem fio ligados: vale a de menor métrica.
        let duas = "Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\n\
                    wlp2s0\t00000000\t0100A8C0\t0003\t0\t0\t600\n\
                    enp3s0\t00000000\t0100A8C0\t0003\t0\t0\t100\n";
        assert_eq!(interpretar_rota(duas).unwrap().interface, "enp3s0");
    }

    #[test]
    fn f044_le_os_servidores_dns() {
        let resolv = "# do systemd-resolved\nnameserver 127.0.0.53\noptions edns0\nnameserver\nsearch casa\n";
        assert_eq!(interpretar_resolv(resolv), ["127.0.0.53"]);
    }

    #[test]
    fn f044_acha_o_tipo_da_interface() {
        assert_eq!(tipo(Some("772"), false, false), "loopback");
        assert_eq!(tipo(Some("1"), true, true), "sem fio");
        assert_eq!(tipo(Some("1"), false, true), "cabo");
        assert_eq!(tipo(Some("1"), false, false), "virtual");
        assert_eq!(tipo(None, false, false), "virtual");
    }
}
