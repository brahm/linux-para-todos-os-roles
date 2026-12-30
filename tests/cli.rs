// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! Testes do `bora` como a pessoa o usa: o binário compilado, chamado com
//! argumentos, olhando o que sai na tela e o código de saída (F-001, F-002,
//! F-011, F-013, F-016, F-018). Nenhum teste daqui muda a máquina: aplicar
//! e desfazer são testados no `executor`, com um sistema falso.
//! A lógica de cada parte é testada dentro do módulo dela, em `src/`.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// Roda o binário que o Cargo acabou de compilar para estes testes.
fn bora(args: &[&str]) -> Output {
    bora_com_entrada(args, "")
}

/// Roda o binário dando o texto como o que a pessoa digitaria.
fn bora_com_entrada(args: &[&str], entrada: &str) -> Output {
    bora_na_pasta(std::path::Path::new("."), args, entrada)
}

/// Roda o binário com a pasta dada como a pasta atual.
fn bora_na_pasta(pasta: &std::path::Path, args: &[&str], entrada: &str) -> Output {
    let mut comando = Command::new(env!("CARGO_BIN_EXE_bora"));
    comando.args(args).current_dir(pasta);
    rodar_com_entrada(comando, entrada)
}

/// Roda o comando com o texto na entrada e espera o fim.
fn rodar_com_entrada(mut comando: Command, entrada: &str) -> Output {
    let mut filho = comando
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("o binário do bora deveria rodar");
    let escrita = filho
        .stdin
        .take()
        .expect("a entrada foi pedida")
        .write_all(entrada.as_bytes());
    // Um comando que recusa o pedido sai sem ler a entrada, e às vezes antes
    // de o teste a escrever: o pipe fechado não é uma falha do bora.
    if let Err(erro) = escrita {
        assert_eq!(erro.kind(), std::io::ErrorKind::BrokenPipe, "{erro}");
    }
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
        "ajustar",
        "criar",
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

/// Uma pasta temporária com a resposta de um modelo em `resposta.txt`.
fn pasta_com_resposta(nome: &str, resposta: &str) -> Pasta {
    let pasta = Pasta::nova(nome);
    std::fs::write(pasta.0.join("resposta.txt"), resposta).unwrap();
    pasta
}

/// O `so-comandos` como um modelo o devolveria para esta máquina, com a
/// distro dela e um passo a mais, depois de uma explicação.
fn resposta_ajustada() -> String {
    let inventario: serde_json::Value =
        serde_json::from_slice(&bora(&["inventario", "--resumo"]).stdout).unwrap();
    let id = inventario["distro"]["id"].as_str().unwrap();
    let original = std::fs::read_to_string(fixture("so-comandos/role.toml")).unwrap();
    let role = original.replacen(
        "distros = [",
        &format!("distros = [{{ id = \"{id}\" }}, "),
        1,
    ) + "\n[[passos]]\ntipo = \"comando\"\ndescricao = \"Um passo da IA\"\n\
           aplicar = [\"true\"]\nconferir = [\"true\"]\ndesfazer = [\"true\"]\n";
    format!("Acrescentei um passo.\n\n```toml\n{role}```\n")
}

// F-052 (F-050 AC-3): o prompt vai sozinho para a saída, e as instruções para a
// saída de erro.
#[test]
fn f052_ajustar_mostra_o_prompt_e_diz_o_passo_seguinte() {
    let role = fixture("so-comandos");
    let resultado = bora(&["ajustar", &role]);
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    let prompt = saida(&resultado);
    assert!(prompt.starts_with("Ajuste um rolê"), "{prompt}");
    assert!(prompt.contains("id = \"so-comandos\""), "{prompt}");
    assert!(!prompt.contains("--resposta"), "{prompt}");
    assert!(
        erro(&resultado).contains(&format!("bora ajustar {role} --resposta resposta.txt")),
        "{}",
        erro(&resultado)
    );
}

// F-050 AC-1 e AC-2: o que impede o rolê aqui chega ao prompt pelo comando,
// e o que o inventário não leu vai para a pessoa, e não para o prompt.
#[test]
fn f050_o_prompt_leva_o_que_impede_e_os_avisos_ficam_fora() {
    let pasta = pasta_de_outra_distro("impedimento");
    let resultado = bora_na_pasta(&pasta.0, &["ajustar", "./original.toml"], "");
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    let prompt = saida(&resultado);
    assert!(
        prompt.contains("- o rolê foi validado em outra-distro"),
        "{prompt}"
    );
    // O comando do inventário na mesma máquina dá os mesmos avisos.
    let avisos = erro(&bora(&["inventario", "--resumo"]));
    for aviso in avisos.lines() {
        assert!(erro(&resultado).contains(aviso), "falta o aviso {aviso}");
        let aviso = aviso.trim_start_matches("bora: aviso: ");
        assert!(!prompt.contains(aviso), "o prompt leva o aviso {aviso}");
    }
}

/// Uma pasta com o `so-comandos` como `original.toml` e como resposta, os
/// dois validados só numa distro que não existe.
fn pasta_de_outra_distro(nome: &str) -> Pasta {
    let original = std::fs::read_to_string(fixture("so-comandos/role.toml")).unwrap();
    let (antes, resto) = original.split_once("distros = [").unwrap();
    let (_, depois) = resto.split_once('\n').unwrap();
    let role = format!("{antes}distros = [{{ id = \"outra-distro\" }}]\n{depois}");
    let pasta = pasta_com_resposta(nome, &role);
    std::fs::write(pasta.0.join("original.toml"), role).unwrap();
    pasta
}

// F-050 AC-7: o comando recusa o ajuste que troca o id, ou que não serve
// nesta máquina, sem perguntar nem gravar.
#[test]
fn f053_ajuste_que_nao_serve_e_recusado_sem_gravar() {
    let args = ["ajustar", "./original.toml", "--resposta", "resposta.txt"];
    let pasta = pasta_de_outra_distro("nao-serve");
    let original = std::fs::read_to_string(pasta.0.join("original.toml")).unwrap();
    let grande = original.replace("x86_64\"]", "x86_64\"], memoria_mib = 999999999");
    std::fs::write(pasta.0.join("resposta.txt"), grande).unwrap();
    let resultado = bora_na_pasta(&pasta.0, &args, "s\n");
    assert_eq!(resultado.status.code(), Some(1));
    assert!(erro(&resultado).contains("999999999 MiB de memória"));
    assert!(!pasta.0.join("so-comandos").exists());

    let outro = resposta_ajustada().replace("\"so-comandos\"", "\"outro-id\"");
    std::fs::write(pasta.0.join("resposta.txt"), outro).unwrap();
    let resultado = bora_na_pasta(&pasta.0, &args, "s\n");
    assert_eq!(resultado.status.code(), Some(1));
    assert!(erro(&resultado).contains("o id mudou de so-comandos para outro-id"));
    assert!(!saida(&resultado).contains("[s/N]"));
    assert!(!pasta.0.join("outro-id").exists());
}

// F-050 AC-15 e AC-16 (D-062): numa distro não validada, o rolê só passa
// depois do ajuste, e com a marca. O texto da resposta pode ser o mesmo.
#[test]
fn f053_o_ajuste_marca_o_role_como_nao_validado() {
    let pasta = pasta_de_outra_distro("marca");
    let args = ["ajustar", "./original.toml", "--resposta", "resposta.txt"];
    let resultado = bora_na_pasta(&pasta.0, &args, "s\n");
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    assert!(saida(&resultado).contains("+ adaptado_para = ["));
    let texto = std::fs::read_to_string(pasta.0.join("so-comandos/role.toml")).unwrap();
    assert!(texto.contains("distros = [\n    { id = \"outra-distro\" },\n]"));
    assert!(texto.contains("adaptado_para = ["), "{texto}");

    // O mesmo rolê, já marcado para esta máquina, não tem o que ajustar.
    std::fs::write(pasta.0.join("original.toml"), &texto).unwrap();
    std::fs::remove_dir_all(pasta.0.join("so-comandos")).unwrap();
    let resultado = bora_na_pasta(&pasta.0, &args, "s\n");
    assert!(saida(&resultado).contains("não muda nada"));
}

// F-055 AC-1 e AC-6: sem a marca não há o que promover, e o id de um rolê do
// catálogo não vale.
#[test]
fn f055_promover_recusa_o_que_nao_e_adaptado() {
    let resultado = bora(&["promover", &fixture("so-comandos")]);
    assert_eq!(resultado.status.code(), Some(1));
    assert!(erro(&resultado).contains("não tem a marca"));
    let resultado = bora(&["promover", "pronto-para-estudar"]);
    assert_eq!(resultado.status.code(), Some(1));
    assert!(erro(&resultado).contains("./pronto-para-estudar"));
}

// F-050 AC-14: criar um rolê que não serve aqui avisa e deixa gravar.
#[test]
fn f054_criar_avisa_quando_o_role_nao_serve_aqui() {
    let pasta = pasta_de_outra_distro("criar-outra");
    let resultado = bora_na_pasta(&pasta.0, &["criar", "--resposta", "resposta.txt"], "s\n");
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    let texto = saida(&resultado);
    assert!(
        texto.contains("Nesta máquina o rolê não pode ser aplicado:"),
        "{texto}"
    );
    assert!(
        texto.contains("  - o rolê foi adaptado só para outra-distro"),
        "{texto}"
    );
    assert!(pasta.0.join("so-comandos/role.toml").exists());
}

// F-053 (F-050 AC-9 e AC-10): mostra a diferença, grava só com a confirmação, e o
// que grava é um rolê que o bora lê.
#[test]
fn f053_ajustar_mostra_a_diferenca_e_grava_com_a_confirmacao() {
    let pasta = pasta_com_resposta("ajustar", &resposta_ajustada());
    let role = fixture("so-comandos");
    let args = ["ajustar", role.as_str(), "--resposta", "resposta.txt"];
    let gravado = pasta.0.join("so-comandos/role.toml");

    // Enter, ou a entrada que acaba, não gravam.
    for entrada in ["\n", ""] {
        let resultado = bora_na_pasta(&pasta.0, &args, entrada);
        assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
        let texto = saida(&resultado);
        assert!(
            texto.contains("+ descricao = \"Um passo da IA\""),
            "{texto}"
        );
        assert!(texto.contains("Nada foi gravado."), "{texto}");
        assert!(!gravado.exists());
    }

    let resultado = bora_na_pasta(&pasta.0, &args, "s\n");
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    assert!(saida(&resultado).contains("sudo bora aplicar ./so-comandos"));
    let texto = std::fs::read_to_string(&gravado).unwrap();
    assert!(texto.starts_with("# Rolê ajustado com a ajuda de uma IA"));
    let conferido = bora_na_pasta(&pasta.0, &["conferir", "./so-comandos"], "");
    assert!(
        saida(&conferido).contains("3. certo: Um passo da IA"),
        "{}",
        saida(&conferido)
    );

    // F-050 AC-11: a pasta que já existe fica como está.
    let resultado = bora_na_pasta(&pasta.0, &args, "s\n");
    assert_eq!(resultado.status.code(), Some(1));
    assert!(
        erro(&resultado).contains("já existe"),
        "{}",
        erro(&resultado)
    );
    assert_eq!(std::fs::read_to_string(&gravado).unwrap(), texto);
}

// F-051 (F-050 AC-5): uma resposta ruim não grava nada e diz o que fazer.
#[test]
fn f051_resposta_recusada_nao_grava_nada() {
    let role = fixture("so-comandos");
    let args = ["ajustar", role.as_str(), "--resposta", "resposta.txt"];
    let ruim = resposta_ajustada().replace("[\"true\"]", "[]");
    let pasta = pasta_com_resposta("resposta-ruim", &ruim);
    let resultado = bora_na_pasta(&pasta.0, &args, "s\n");
    assert_eq!(resultado.status.code(), Some(1));
    let texto = erro(&resultado);
    assert!(texto.contains("a resposta foi recusada"), "{texto}");
    assert!(texto.contains("Copie esta mensagem no chat"), "{texto}");
    assert!(!pasta.0.join("so-comandos").exists());

    // O arquivo que não existe não manda corrigir a resposta.
    let falta = ["ajustar", role.as_str(), "--resposta", "nao-existe.txt"];
    let texto = erro(&bora_na_pasta(&pasta.0, &falta, ""));
    assert!(texto.contains("não consegui ler nao-existe.txt"), "{texto}");
    assert!(!texto.contains("no chat"), "{texto}");
}

// F-050 AC-12: a resposta que devolve o rolê como estava. O original é o
// que já serve nesta máquina.
#[test]
fn f053_resposta_igual_ao_original_nao_grava() {
    let resposta = resposta_ajustada();
    let pasta = pasta_com_resposta("resposta-igual", &resposta);
    let original = pasta.0.join("original.toml");
    let role = resposta.split("```toml\n").nth(1).unwrap();
    std::fs::write(&original, role.trim_end().trim_end_matches('`')).unwrap();
    let args = ["ajustar", "./original.toml", "--resposta", "resposta.txt"];
    let resultado = bora_na_pasta(&pasta.0, &args, "s\n");
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    assert!(saida(&resultado).contains("não muda nada"));
    assert!(!pasta.0.join("so-comandos").exists());
}

// F-054 (F-050 AC-13 e AC-14): criar mostra o prompt com o pedido; com a resposta,
// mostra o rolê inteiro e grava com a confirmação.
#[test]
fn f054_criar_um_role_novo() {
    let resultado = bora(&["criar", "editar", "vídeo"]);
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    assert!(saida(&resultado).contains("editar vídeo"));
    assert!(erro(&resultado).contains("bora criar --resposta resposta.txt"));

    let pasta = pasta_com_resposta("criar", &resposta_ajustada());
    let args = ["criar", "--resposta", "resposta.txt"];
    let resultado = bora_na_pasta(&pasta.0, &args, "\n");
    assert!(saida(&resultado).contains("descricao = \"Um passo da IA\""));
    assert!(!pasta.0.join("so-comandos").exists());
    let resultado = bora_na_pasta(&pasta.0, &args, "sim\n");
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    let texto = std::fs::read_to_string(pasta.0.join("so-comandos/role.toml")).unwrap();
    assert!(texto.starts_with("# Rolê criado com a ajuda de uma IA"));
}

// F-053 (F-050 AC-11): uma pasta que outra conta cria enquanto a pessoa lê
// a diferença não recebe o rolê. O dono dela trocaria o arquivo depois da
// revisão.
#[test]
fn f053_a_pasta_criada_durante_a_pergunta_nao_recebe_o_role() {
    use std::io::Read;
    let pasta = pasta_com_resposta("corrida", &resposta_ajustada());
    let mut filho = Command::new(env!("CARGO_BIN_EXE_bora"))
        .args(["criar", "--resposta", "resposta.txt"])
        .current_dir(&pasta.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Espera a pergunta, que vem depois da primeira conferência da pasta.
    let mut tela = Vec::new();
    let mut byte = [0];
    let mut stdout = filho.stdout.take().unwrap();
    while !tela.ends_with(b"[s/N] ") {
        assert_eq!(stdout.read(&mut byte).unwrap(), 1, "saiu sem perguntar");
        tela.push(byte[0]);
    }
    std::fs::create_dir(pasta.0.join("so-comandos")).unwrap();
    filho.stdin.take().unwrap().write_all(b"s\n").unwrap();
    // A saída segue aberta até o fim, para o bora não achar o pipe fechado.
    let resultado = filho.wait_with_output().unwrap();
    drop(stdout);
    assert_eq!(resultado.status.code(), Some(1));
    assert!(erro(&resultado).contains("não consegui gravar"));
    assert!(!pasta.0.join("so-comandos/role.toml").exists());
}

/// Roda o binário como uma pessoa comum, com a pasta dada como a pasta
/// pessoal e a atual. O MCP e os agentes recusam o root, e estes testes
/// também rodam como root num contêiner: aí a conta é a `nobody`.
fn bora_da_pessoa(casa: &Path, args: &[&str], entrada: &str) -> Output {
    use std::os::unix::process::CommandExt;
    let mut comando = Command::new(env!("CARGO_BIN_EXE_bora"));
    let caminhos = std::env::var("PATH").unwrap_or_default();
    comando
        .args(args)
        .current_dir(casa)
        .env("HOME", casa)
        .env("PATH", format!("{}/.local/bin:{caminhos}", casa.display()));
    if e_root() {
        const NINGUEM: u32 = 65534;
        let dono = format!("{NINGUEM}:{NINGUEM}");
        let trocou = Command::new("chown").args(["-R", &dono]).arg(casa).status();
        assert!(trocou.unwrap().success());
        comando.uid(NINGUEM).gid(NINGUEM);
    }
    rodar_com_entrada(comando, entrada)
}

fn e_root() -> bool {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata("/proc/self").unwrap().uid() == 0
}

/// Uma chamada de ferramenta do MCP, numa linha.
fn chamada(id: u32, nome: &str, argumentos: serde_json::Value) -> String {
    let mensagem = serde_json::json!({
        "jsonrpc": "2.0", "id": id, "method": "tools/call",
        "params": { "name": nome, "arguments": argumentos },
    });
    format!("{mensagem}\n")
}

/// Os textos e as falhas de cada resposta do servidor, na ordem.
fn respostas_do_mcp(resultado: &Output) -> Vec<(String, bool)> {
    saida(resultado)
        .lines()
        .map(|linha| {
            let linha: serde_json::Value = serde_json::from_str(linha).expect(linha);
            let resultado = &linha["result"];
            (
                resultado["content"][0]["text"]
                    .as_str()
                    .unwrap()
                    .to_string(),
                resultado["isError"].as_bool().unwrap(),
            )
        })
        .collect()
}

// F-060 AC-2, AC-4, AC-6, AC-7 e AC-8: o ajuste inteiro pelo MCP. O agente pede
// o prompt, entrega errado, corrige, e a pessoa roda o comando devolvido.
#[test]
fn f061_o_ajuste_pelo_mcp_termina_com_a_pessoa() {
    let pasta = Pasta::nova("mcp");
    let role = fixture("so-comandos");
    let entregar = |resposta: &str| serde_json::json!({ "role": role, "resposta": resposta });
    let entrada = [
        chamada(1, "pedir_ajuste", serde_json::json!({ "role": role })),
        chamada(2, "entregar_ajuste", entregar("Não sei fazer.")),
        chamada(3, "entregar_ajuste", entregar(&resposta_ajustada())),
        chamada(
            4,
            "pedir_criacao",
            serde_json::json!({ "pedido": "editar vídeo" }),
        ),
        chamada(
            5,
            "entregar_criacao",
            serde_json::json!({ "resposta": resposta_ajustada() }),
        ),
    ]
    .concat();
    let resultado = bora_da_pessoa(&pasta.0, &["mcp"], &entrada);
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    let respostas = respostas_do_mcp(&resultado);
    assert_eq!(respostas.len(), 5);

    let prompt = saida(&bora_da_pessoa(&pasta.0, &["ajustar", &role], ""));
    // O disco livre muda entre as duas leituras, e o resto é igual.
    let sem_disco = |texto: &str| -> Vec<String> {
        texto
            .lines()
            .filter(|linha| !linha.contains("livre"))
            .map(str::to_string)
            .collect()
    };
    let (instrucao, do_mcp) = respostas[0].0.split_once("\n\n").unwrap();
    assert!(instrucao.contains("entregar_ajuste"), "{instrucao}");
    assert_eq!(sem_disco(do_mcp), sem_disco(&prompt));
    assert!(respostas[1].1 && respostas[1].0.contains("não achei um bloco"));
    assert!(respostas[3].0.contains("editar vídeo"));

    let respostas_guardadas = pasta.0.join(".local/state/bora/respostas");
    for (i, arquivo, comando) in [
        (
            2,
            "ajuste-so-comandos.toml",
            format!("bora ajustar {role} --resposta"),
        ),
        (
            4,
            "criacao-so-comandos.toml",
            "bora criar --resposta".to_string(),
        ),
    ] {
        use std::os::unix::fs::PermissionsExt;
        let guardada = respostas_guardadas.join(arquivo);
        let (texto, falhou) = &respostas[i];
        assert!(!falhou, "{texto}");
        assert!(
            texto.contains(&format!("{comando} {}\n", guardada.display())),
            "{texto}"
        );
        let modo = std::fs::metadata(&guardada).unwrap().permissions().mode();
        assert_eq!(modo & 0o777, 0o600);
    }
    assert!(!pasta.0.join("so-comandos").exists());

    let guardada = respostas_guardadas.join("ajuste-so-comandos.toml");
    let args = ["ajustar", &role, "--resposta", guardada.to_str().unwrap()];
    let resultado = bora_da_pessoa(&pasta.0, &args, "s\n");
    assert!(saida(&resultado).contains("+ descricao = \"Um passo da IA\""));
    assert!(pasta.0.join("so-comandos/role.toml").exists());
}

// F-060 AC-5: a mensagem de erro de um TOML mostra a linha com problema, e o
// agente não pode usar isso para ler outro arquivo.
#[test]
fn f060_o_mcp_so_abre_o_role_toml() {
    let pasta = Pasta::nova("mcp-arquivos");
    let segredo = pasta.0.join("credenciais");
    std::fs::write(&segredo, "chave = segredo-da-pessoa\n").unwrap();
    // Um projeto baixado pode trazer um link com o nome certo.
    let projeto = pasta.0.join("projeto");
    std::fs::create_dir(&projeto).unwrap();
    std::os::unix::fs::symlink(&segredo, projeto.join("role.toml")).unwrap();
    let pedidos = [
        segredo.to_str().unwrap(),
        projeto.to_str().unwrap(),
        "./credenciais",
        "../x",
    ];
    let entrada: String = pedidos
        .iter()
        .enumerate()
        .map(|(i, role)| {
            chamada(
                i as u32,
                "pedir_ajuste",
                serde_json::json!({ "role": role }),
            )
        })
        .collect();
    let resultado = bora_da_pessoa(&pasta.0, &["mcp"], &entrada);
    let respostas = respostas_do_mcp(&resultado);
    assert_eq!(respostas.len(), pedidos.len());
    for (texto, falhou) in respostas {
        assert!(falhou);
        assert!(!texto.contains("segredo-da-pessoa"), "{texto}");
    }
}

// F-060 AC-3: uma mensagem sem fim não toma a memória da máquina.
#[test]
fn f060_o_mcp_para_numa_linha_grande_demais() {
    let pasta = Pasta::nova("mcp-grande");
    let resultado = bora_da_pessoa(&pasta.0, &["mcp"], &"x".repeat(17 * 1024 * 1024));
    assert_eq!(resultado.status.code(), Some(1));
    assert!(erro(&resultado).contains("16 MiB"));
    assert_eq!(saida(&resultado), "");
}

/// Uma pasta pessoal com um Claude Code de mentira, que responde com o
/// texto dado.
fn casa_com_agente(nome: &str, resposta: &str) -> Pasta {
    use std::os::unix::fs::PermissionsExt;
    let pasta = Pasta::nova(nome);
    let programas = pasta.0.join(".local/bin");
    std::fs::create_dir_all(&programas).unwrap();
    let agente = programas.join("claude");
    std::fs::write(
        &agente,
        format!("#!/bin/sh\ncat >/dev/null\ncat <<'FIM'\n{resposta}\nFIM\n"),
    )
    .unwrap();
    std::fs::set_permissions(&agente, std::fs::Permissions::from_mode(0o755)).unwrap();
    pasta
}

// F-060 AC-9: com --agente, a resposta segue o caminho do --resposta, com a
// diferença e a confirmação. Precisa do bubblewrap.
#[test]
fn f061_o_agente_responde_e_a_pessoa_confirma() {
    let role = fixture("so-comandos");
    let args = ["ajustar", role.as_str(), "--agente", "claude-code"];
    let pasta = casa_com_agente("agente", &resposta_ajustada());
    let gravado = pasta.0.join("so-comandos/role.toml");
    let resultado = bora_da_pessoa(&pasta.0, &args, "\n");
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    assert!(saida(&resultado).contains("+ descricao = \"Um passo da IA\""));
    assert!(!gravado.exists());
    bora_da_pessoa(&pasta.0, &args, "s\n");
    assert!(gravado.exists());

    let pasta = casa_com_agente("agente-criar", &resposta_ajustada());
    let criar = ["criar", "um", "rolê", "--agente", "claude-code"];
    let resultado = bora_da_pessoa(&pasta.0, &criar, "s\n");
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    assert!(pasta.0.join("so-comandos/role.toml").exists());

    // Sem um rolê na resposta, a pessoa lê o que o agente disse.
    let pasta = casa_com_agente("agente-recusa", "Não há um jeito honesto.");
    let resultado = bora_da_pessoa(&pasta.0, &args, "s\n");
    assert_eq!(resultado.status.code(), Some(1));
    assert!(saida(&resultado).contains("Não há um jeito honesto."));
    assert!(erro(&resultado).contains("Rode o comando de novo"));
}

// F-060 AC-10 e AC-11: a configuração leva o caminho deste bora.
#[test]
fn f062_mostra_como_ligar_o_agente() {
    let resultado = bora(&["mcp", "--configurar", "claude-code"]);
    assert_eq!(resultado.status.code(), Some(0));
    assert!(saida(&resultado).contains(&format!("-- {} mcp", env!("CARGO_BIN_EXE_bora"))));
    let resultado = bora(&["mcp", "--configurar", "outro"]);
    assert_eq!(resultado.status.code(), Some(2));
    assert!(erro(&resultado).contains("claude-code, claude-desktop, chatgpt"));
}

// F-060 AC-17: como root, o MCP e o agente recusam. Só um teste que roda como
// root consegue conferir.
#[test]
fn f063_o_root_e_recusado() {
    if !e_root() {
        return;
    }
    let role = fixture("so-comandos");
    for args in [&["mcp"][..], &["ajustar", &role, "--agente", "claude-code"]] {
        let resultado = bora(args);
        assert_eq!(resultado.status.code(), Some(1));
        assert!(erro(&resultado).contains("não roda como root"));
    }
}
