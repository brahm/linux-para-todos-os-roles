// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! Testes do `bora` como a pessoa o usa: o binário compilado, chamado com
//! argumentos, olhando o que sai na tela e o código de saída (F-001, F-002,
//! F-011, F-013, F-016, F-018). Nenhum teste daqui muda a máquina: aplicar
//! e desfazer são testados no `executor`, com um sistema falso.
//! A lógica de cada parte é testada dentro do módulo dela, em `src/`.

use std::io::Write;
use std::process::{Command, Output, Stdio};

/// Roda o binário que o Cargo acabou de compilar para estes testes.
fn bora(args: &[&str]) -> Output {
    bora_com_entrada(args, "")
}

/// Roda o binário dando o texto como o que a pessoa digitaria.
fn bora_com_entrada(args: &[&str], entrada: &str) -> Output {
    let mut filho = Command::new(env!("CARGO_BIN_EXE_bora"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("o binário do bora deveria rodar");
    filho
        .stdin
        .take()
        .expect("a entrada foi pedida")
        .write_all(entrada.as_bytes())
        .expect("escrever a entrada");
    filho.wait_with_output().expect("esperar o bora")
}

/// O caminho de um rolê dos testes, em `tests/fixtures/roles`.
fn fixture(nome: &str) -> String {
    format!("{}/tests/fixtures/roles/{nome}", env!("CARGO_MANIFEST_DIR"))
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
    for comando in [
        "lista",
        "ver",
        "menu",
        "aplicar",
        "conferir",
        "desfazer",
        "inventario",
        "esquema",
        "ajuda",
        "versao",
    ] {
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
    // do básico. Os valores mudam de máquina para máquina, então o teste
    // confere só que cada parte saiu (F-040 a F-044).
    let resultado = bora(&["inventario"]);
    assert_eq!(
        resultado.status.code(),
        Some(0),
        "erro: {}",
        erro(&resultado)
    );
    let texto = saida(&resultado);
    for rotulo in [
        "Distro",
        "Arquitetura",
        "Kernel",
        "Memória",
        "Disco livre",
        "Processador",
        "Pacotes",
        "Serviços",
        "Rede",
    ] {
        assert!(texto.contains(rotulo), "o inventário não traz {rotulo}");
    }
}

/// Uma pasta temporária só deste teste, apagada no fim.
struct Pasta(std::path::PathBuf);

impl Pasta {
    fn nova(nome: &str) -> Self {
        let caminho = std::env::temp_dir().join(format!("bora-cli-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&caminho);
        std::fs::create_dir_all(&caminho).unwrap();
        Self(std::fs::canonicalize(&caminho).unwrap())
    }
}

impl Drop for Pasta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// F-045 AC-1 e F-045 AC-2: o arquivo do inventário é JSON com o formato, só
// para o dono, e não segue link simbólico.
#[test]
fn f045_o_inventario_e_gravado_em_json_so_para_o_dono() {
    use std::os::unix::fs::PermissionsExt;
    let pasta = Pasta::nova("gravar");
    let arquivo = pasta.0.join("maquina.json");
    let resultado = bora(&["inventario", "--gravar", arquivo.to_str().unwrap()]);
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    assert!(saida(&resultado).contains("Inventário gravado em"));
    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&arquivo).unwrap()).expect("o arquivo é JSON");
    assert_eq!(json["formato"], 1);
    assert_eq!(json["bora"], env!("CARGO_PKG_VERSION"));
    for parte in [
        "sistema", "hardware", "pacotes", "servicos", "rede", "avisos",
    ] {
        assert!(json.get(parte).is_some(), "o arquivo não traz {parte}");
    }
    // F-041 AC-2: cada dado da configuração do sistema tem o seu campo.
    for campo in [
        "distro",
        "arquitetura",
        "kernel",
        "inicio",
        "uefi",
        "sessoes",
        "idioma",
        "fuso_horario",
        "nome_da_maquina",
    ] {
        assert!(
            json["sistema"].get(campo).is_some(),
            "o sistema não traz {campo}"
        );
    }
    let modo = std::fs::metadata(&arquivo).unwrap().permissions().mode();
    assert_eq!(modo & 0o777, 0o600);
}

#[test]
fn f045_gravar_por_um_link_simbolico_e_recusado() {
    let pasta = Pasta::nova("gravar-link");
    let alvo = pasta.0.join("alvo.json");
    std::fs::write(&alvo, "antes").unwrap();
    let link = pasta.0.join("link.json");
    std::os::unix::fs::symlink(&alvo, &link).unwrap();
    let resultado = bora(&["inventario", "--gravar", link.to_str().unwrap()]);
    assert_eq!(resultado.status.code(), Some(1));
    assert!(erro(&resultado).contains("não consegui gravar o inventário"));
    assert_eq!(std::fs::read_to_string(&alvo).unwrap(), "antes");
}

// F-045 AC-3: gravar de novo troca um inventário antigo, mas nunca apaga um
// arquivo que não é inventário, como um ~/.bashrc digitado por engano.
#[test]
fn f045_gravar_nao_apaga_um_arquivo_que_nao_e_inventario() {
    let pasta = Pasta::nova("gravar-por-cima");
    let outro = pasta.0.join("notas.txt");
    std::fs::write(&outro, "minhas notas").unwrap();
    let resultado = bora(&["inventario", "--gravar", outro.to_str().unwrap()]);
    assert_eq!(resultado.status.code(), Some(1));
    assert!(
        erro(&resultado).contains("não é um inventário"),
        "{}",
        erro(&resultado)
    );
    assert_eq!(std::fs::read_to_string(&outro).unwrap(), "minhas notas");

    let inventario = pasta.0.join("maquina.json");
    for _ in 0..2 {
        let resultado = bora(&["inventario", "--gravar", inventario.to_str().unwrap()]);
        assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    }
}

// F-046: o resumo para a IA sai em JSON, sem os campos sensíveis.
#[test]
fn f046_o_resumo_sai_em_json() {
    let resultado = bora(&["inventario", "--resumo"]);
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    let json: serde_json::Value =
        serde_json::from_slice(&resultado.stdout).expect("o resumo é JSON");
    assert_eq!(json["formato"], 1);
    assert!(json["distro"]["id"].is_string());
    // Os campos sensíveis do inventário não existem no resumo; o teste
    // `f046_o_resumo_nao_leva_dado_sensivel` confere os valores. A busca é
    // pelas chaves do JSON, e não pelo texto: um serviço ativo como o
    // `systemd-machined.service` ou o `dnsmasq.service` contém `mac` e
    // `dns` no nome, e não é dado sensível (B-025).
    let chaves = chaves_do_json(&json);
    for campo in ["nome_da_maquina", "fuso_horario", "mac", "enderecos", "dns"] {
        assert!(!chaves.contains(campo), "o resumo leva {campo}");
    }
}

/// Todas as chaves de um valor JSON, em qualquer nível.
fn chaves_do_json(valor: &serde_json::Value) -> std::collections::BTreeSet<String> {
    let mut chaves = std::collections::BTreeSet::new();
    let mut pendentes = vec![valor];
    while let Some(valor) = pendentes.pop() {
        match valor {
            serde_json::Value::Object(mapa) => {
                chaves.extend(mapa.keys().cloned());
                pendentes.extend(mapa.values());
            }
            serde_json::Value::Array(lista) => pendentes.extend(lista),
            _ => {}
        }
    }
    chaves
}

#[test]
fn f046_a_conferencia_do_resumo_olha_as_chaves_e_nao_o_texto() {
    // B-025: um nome de serviço com `mac` ou `dns` não é uma chave.
    let resumo = serde_json::json!({
        "servicos": {"ativos": ["systemd-machined.service", "dnsmasq.service"]},
        "rede": {"rota_padrao": true}
    });
    let chaves = chaves_do_json(&resumo);
    assert!(!chaves.contains("mac") && !chaves.contains("dns"));
    assert!(chaves.contains("ativos") && chaves.contains("rota_padrao"));
}

#[test]
fn f018_o_esquema_sai_em_json_schema() {
    let resultado = bora(&["esquema"]);
    assert_eq!(resultado.status.code(), Some(0));
    let texto = saida(&resultado);
    assert!(texto.contains("\"$schema\": \"https://json-schema.org/draft/2020-12/schema\""));
    assert!(texto.contains("\"passos\""));
}

#[test]
fn f011_role_fora_do_formato_e_recusado_com_o_motivo() {
    let resultado = bora(&["conferir", &fixture("quebrado")]);
    assert_eq!(resultado.status.code(), Some(1));
    let texto = erro(&resultado);
    assert!(texto.contains("foi recusado"), "{texto}");
    assert!(texto.contains("senha"), "{texto}");

    let resultado = bora(&["conferir", &fixture("nao-existe")]);
    assert_eq!(resultado.status.code(), Some(1));
    assert!(erro(&resultado).contains("não consegui ler"));
}

#[test]
fn f013_conferir_mostra_cada_passo_e_sai_com_1_quando_falta_algum() {
    let resultado = bora(&["conferir", &fixture("so-comandos")]);
    assert_eq!(
        resultado.status.code(),
        Some(1),
        "erro: {}",
        erro(&resultado)
    );
    let texto = saida(&resultado);
    assert!(
        texto.contains("  1. certo: Um passo que já está aplicado\n"),
        "{texto}"
    );
    assert!(
        texto.contains("  2. falta: Um passo que não está aplicado\n"),
        "{texto}"
    );
    assert!(texto.contains("1 de 2 passos não estão aplicados."));
}

#[test]
fn f016_o_menu_lista_os_roles_mostra_a_descricao_e_sai_com_enter() {
    // Escolhe o primeiro rolê, sai do menu de ações e depois da lista.
    let resultado = bora_com_entrada(&["menu", &fixture("")], "2\n\n\n");
    assert_eq!(
        resultado.status.code(),
        Some(0),
        "erro: {}",
        erro(&resultado)
    );
    let texto = saida(&resultado);
    assert!(texto.contains("Rolês disponíveis:"));
    assert!(texto.contains("  1. "), "{texto}");
    assert!(
        texto.contains("quebrado (recusado: escolha para ver o motivo)"),
        "{texto}"
    );
    assert!(
        texto.contains("  2. Só comandos: Um passo que confere certo e outro que confere errado")
    );
    assert!(texto.contains(
        "Usado pelos testes de tests/cli.rs.\n\nValidado em: ubuntu, debian, fedora, arch."
    ));
    assert!(texto.contains("O que fazer?"));
}

#[test]
fn f016_o_menu_explica_por_que_um_role_foi_recusado() {
    let resultado = bora_com_entrada(&["menu", &fixture("")], "1\n\n");
    assert_eq!(resultado.status.code(), Some(0));
    assert!(saida(&resultado).contains("foi recusado"));
}

#[test]
fn f021_ver_recusa_um_id_fora_da_regra_sem_ir_a_rede() {
    let resultado = bora(&["ver", "../x"]);
    assert_eq!(resultado.status.code(), Some(2));
    assert!(erro(&resultado).contains("letras minúsculas"));
}
