// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! Testes do catálogo pelo binário, como a pessoa o usa (F-020): `lista`,
//! `ver`, `conferir` e `menu` com um rolê do catálogo. A rede é um `curl`
//! falso na frente do PATH, que serve os arquivos de uma pasta e anota os
//! argumentos que recebeu. Nenhum teste daqui muda a máquina: o rolê do
//! catálogo só tem comandos que não fazem nada.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use sha2::{Digest, Sha256};

/// O endereço que o `bora` baixa, como `catalogo::ENDERECO` o escreve.
const ENDERECO: &str = "https://raw.githubusercontent.com/brahm/linux-para-todos-os-roles/main/";

/// Um rolê de catálogo que só roda `true`, válido em todas as distros do MVP.
const ROLE: &str = r#"formato = 1
id = "teste-do-catalogo"
nome = "Teste do catálogo"
resumo = "Um rolê servido pelo curl falso"
descricao = "Descrição do rolê do catálogo."
distros = [{ id = "ubuntu" }, { id = "debian" }, { id = "fedora" }, { id = "arch" }]
requisitos = { arquiteturas = ["x86_64"] }

[[passos]]
tipo = "comando"
descricao = "Um passo que não faz nada"
aplicar = ["true"]
conferir = ["true"]
desfazer = ["true"]
"#;

/// Uma pasta de teste com o `curl` falso em `bin/` e o repositório servido
/// em `repo/`. Apagada no fim do teste.
struct Catalogo(PathBuf);

impl Catalogo {
    fn novo(nome: &str) -> Self {
        let pasta =
            std::env::temp_dir().join(format!("bora-catalogo-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        std::fs::create_dir_all(pasta.join("bin")).unwrap();
        std::fs::create_dir_all(pasta.join("repo/roles")).unwrap();
        // O último argumento é o endereço; sem o arquivo, sai como o curl
        // sai num 404. Com TAMANHO, manda esse tanto de bytes, ignorando o
        // --max-filesize, como um servidor que não diz o tamanho.
        let script = format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{p}/args'\nfor a; do url=$a; done\n\
             [ -n \"${{TAMANHO:-}}\" ] && exec head -c \"$TAMANHO\" /dev/zero\n\
             arquivo='{p}/repo/'\"${{url#{ENDERECO}}}\"\n\
             [ -f \"$arquivo\" ] || {{ echo 'curl: (22) The requested URL returned error: 404' >&2; exit 22; }}\n\
             cat \"$arquivo\"\n",
            p = pasta.display()
        );
        let curl = pasta.join("bin/curl");
        std::fs::write(&curl, script).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&curl, std::fs::Permissions::from_mode(0o755)).unwrap();
        Self(pasta)
    }

    /// Escreve a lista com o rolê dado e a soma dele, e o rolê em si.
    fn com_role(self, texto: &str) -> Self {
        let soma = hex(&Sha256::digest(texto.as_bytes()));
        self.com_lista(&format!(
            "formato = 1\n\n[[roles]]\nid = \"teste-do-catalogo\"\nnome = \"Teste do catálogo\"\n\
             resumo = \"Um rolê servido pelo curl falso\"\nsha256 = \"{soma}\"\n"
        ))
        .com_arquivo("roles/teste-do-catalogo/role.toml", texto.as_bytes())
    }

    fn com_lista(self, texto: &str) -> Self {
        self.com_arquivo("roles/lista.toml", texto.as_bytes())
    }

    fn com_arquivo(self, caminho: &str, bytes: &[u8]) -> Self {
        let destino = self.0.join("repo").join(caminho);
        std::fs::create_dir_all(destino.parent().unwrap()).unwrap();
        std::fs::write(destino, bytes).unwrap();
        self
    }

    /// Os argumentos da última chamada do curl falso, ou nada se ele não rodou.
    fn args(&self) -> Option<Vec<String>> {
        let texto = std::fs::read_to_string(self.0.join("args")).ok()?;
        Some(texto.lines().map(str::to_string).collect())
    }

    /// Roda o `bora` com o curl falso, na pasta `dentro` e com a entrada dada.
    fn bora(
        &self,
        args: &[&str],
        entrada: &str,
        dentro: &Path,
        ambiente: &[(&str, &str)],
    ) -> Output {
        let caminho = format!(
            "{}:{}",
            self.0.join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut filho = Command::new(env!("CARGO_BIN_EXE_bora"))
            .args(args)
            .current_dir(dentro)
            .env("PATH", caminho)
            .envs(ambiente.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("o binário do bora deveria rodar");
        filho
            .stdin
            .take()
            .unwrap()
            .write_all(entrada.as_bytes())
            .unwrap();
        filho.wait_with_output().unwrap()
    }

    fn rodar(&self, args: &[&str]) -> Output {
        self.bora(args, "", &self.0, &[])
    }
}

impl Drop for Catalogo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn saida(resultado: &Output) -> String {
    String::from_utf8_lossy(&resultado.stdout).into_owned()
}

fn erro(resultado: &Output) -> String {
    String::from_utf8_lossy(&resultado.stderr).into_owned()
}

#[test]
fn f020_ac1_a_lista_mostra_id_nome_e_resumo_e_a_vazia_diz_que_nao_ha_role() {
    // F-020 AC-1: o id, o nome e o resumo de cada rolê.
    let catalogo = Catalogo::novo("ac1").com_role(ROLE);
    let resultado = catalogo.rodar(&["lista"]);
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    let texto = saida(&resultado);
    assert!(texto.contains("teste-do-catalogo"), "{texto}");
    assert!(texto.contains("Teste do catálogo: Um rolê servido pelo curl falso"));

    // F-020 AC-1: com a lista vazia, o catálogo ainda não tem rolê.
    let vazio = Catalogo::novo("ac1-vazio").com_lista("formato = 1\n");
    let resultado = vazio.rodar(&["lista"]);
    assert_eq!(resultado.status.code(), Some(0));
    assert!(saida(&resultado).contains("O catálogo ainda não tem nenhum rolê."));
}

#[test]
fn f020_ac2_ver_mostra_o_role_e_recusa_o_id_fora_da_regra_sem_ir_a_rede() {
    // F-020 AC-2: a descrição, onde foi validado e se serve nesta máquina.
    let catalogo = Catalogo::novo("ac2").com_role(ROLE);
    let resultado = catalogo.rodar(&["ver", "teste-do-catalogo"]);
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    let texto = saida(&resultado);
    assert!(texto.contains("Descrição do rolê do catálogo."), "{texto}");
    assert!(texto.contains("Validado em: ubuntu, debian, fedora, arch."));
    assert!(
        texto.contains("Esta máquina atende") || texto.contains("Nesta máquina o rolê não pode"),
        "{texto}"
    );

    // F-020 AC-2: um id fora da regra sai com 2, e o curl nem roda.
    let limpo = Catalogo::novo("ac2-id").com_role(ROLE);
    let resultado = limpo.rodar(&["ver", "Teste_Ruim"]);
    assert_eq!(resultado.status.code(), Some(2));
    assert_eq!(limpo.args(), None);
}

#[test]
fn f020_ac3_conferir_usa_o_catalogo_e_a_barra_faz_ser_pasta() {
    // F-020 AC-3: sem barra, o rolê vem do catálogo.
    let catalogo = Catalogo::novo("ac3").com_role(ROLE);
    let resultado = catalogo.rodar(&["conferir", "teste-do-catalogo"]);
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    assert!(saida(&resultado).contains("Conferência do rolê \"Teste do catálogo\""));
    assert!(
        catalogo
            .args()
            .unwrap()
            .last()
            .unwrap()
            .ends_with("teste-do-catalogo/role.toml")
    );

    // F-020 AC-3: com barra, é uma pasta, e o curl nem roda.
    let pasta = Catalogo::novo("ac3-pasta").com_role(ROLE);
    let resultado = pasta.rodar(&["conferir", "./nao-existe"]);
    assert_ne!(resultado.status.code(), Some(0));
    assert_eq!(pasta.args(), None);

    // F-020 AC-3: o id que não está no catálogo, com uma pasta de mesmo
    // nome aqui, ganha a dica de escrever ./ID.
    let dica = Catalogo::novo("ac3-dica").com_role(ROLE);
    std::fs::create_dir_all(dica.0.join("meu-role")).unwrap();
    let resultado = dica.rodar(&["conferir", "meu-role"]);
    assert_ne!(resultado.status.code(), Some(0));
    assert!(
        erro(&resultado).contains("escreva ./meu-role"),
        "{}",
        erro(&resultado)
    );
}

#[test]
fn f020_ac4_o_menu_sem_pasta_lista_o_catalogo_e_baixa_o_escolhido() {
    // F-020 AC-4: escolhe o primeiro rolê, sai do menu de ações e da lista.
    let catalogo = Catalogo::novo("ac4").com_role(ROLE);
    let resultado = catalogo.bora(&["menu"], "1\n\n\n", &catalogo.0, &[]);
    assert_eq!(resultado.status.code(), Some(0), "{}", erro(&resultado));
    let texto = saida(&resultado);
    assert!(
        texto.contains("1. Teste do catálogo: Um rolê servido pelo curl falso"),
        "{texto}"
    );
    assert!(texto.contains("Descrição do rolê do catálogo."), "{texto}");
    assert!(
        catalogo
            .args()
            .unwrap()
            .last()
            .unwrap()
            .ends_with("teste-do-catalogo/role.toml")
    );
}

#[test]
fn f020_ac5_o_role_com_outra_soma_ou_outro_id_e_recusado() {
    // F-020 AC-5: a lista tem a soma do ROLE, e chega outro texto.
    let catalogo = Catalogo::novo("ac5")
        .com_role(ROLE)
        .com_arquivo("roles/teste-do-catalogo/role.toml", b"formato = 1\n");
    let resultado = catalogo.rodar(&["ver", "teste-do-catalogo"]);
    assert_eq!(resultado.status.code(), Some(1));
    let texto = erro(&resultado);
    let esperada = hex(&Sha256::digest(ROLE.as_bytes()));
    let baixada = hex(&Sha256::digest(b"formato = 1\n"));
    assert!(
        texto.contains(&esperada) && texto.contains(&baixada),
        "{texto}"
    );

    // F-020 AC-5: a soma confere, e o manifesto diz outro id.
    let outro = ROLE.replace("id = \"teste-do-catalogo\"", "id = \"outro-id\"");
    let catalogo = Catalogo::novo("ac5-id").com_role(&outro);
    let resultado = catalogo.rodar(&["ver", "teste-do-catalogo"]);
    assert_eq!(resultado.status.code(), Some(1));
    assert!(
        erro(&resultado).contains("o manifesto tem o id \"outro-id\""),
        "{}",
        erro(&resultado)
    );
}

#[test]
fn f020_ac6_a_lista_fora_das_regras_e_recusada() {
    let entrada = |id: &str, nome: &str, soma: &str| {
        format!(
            "[[roles]]\nid = \"{id}\"\nnome = \"{nome}\"\nresumo = \"Resumo\"\nsha256 = \"{soma}\"\n"
        )
    };
    let boa = "a".repeat(64);
    // F-020 AC-6: cada lista ruim, e o que a recusa diz.
    let casos = [
        ("formato = 2\n".to_string(), "recusada"),
        (
            format!("formato = 1\nextra = 1\n{}", entrada("a", "A", &boa)),
            "recusada",
        ),
        (
            format!("formato = 1\n{}", entrada("Fora_Da_Regra", "A", &boa)),
            "recusada",
        ),
        (
            format!(
                "formato = 1\n{}{}",
                entrada("a", "A", &boa),
                entrada("a", "B", &boa)
            ),
            "recusada",
        ),
        (
            format!("formato = 1\n{}", entrada("a", "Nome\\u0007", &boa)),
            "recusada",
        ),
        (
            format!("formato = 1\n{}", entrada("a", "A", &"A".repeat(64))),
            "recusada",
        ),
        (
            format!("formato = 1\n{}", entrada("a", "A", "abc")),
            "recusada",
        ),
    ];
    for (i, (lista, trecho)) in casos.iter().enumerate() {
        let catalogo = Catalogo::novo(&format!("ac6-{i}")).com_lista(lista);
        let resultado = catalogo.rodar(&["lista"]);
        assert_eq!(resultado.status.code(), Some(1), "caso {i}: {lista}");
        assert!(
            erro(&resultado).contains(trecho),
            "caso {i}: {}",
            erro(&resultado)
        );
    }
    // F-020 AC-6: fora do UTF-8.
    let catalogo = Catalogo::novo("ac6-utf8").com_arquivo("roles/lista.toml", &[0xff, 0xfe]);
    let resultado = catalogo.rodar(&["lista"]);
    assert_eq!(resultado.status.code(), Some(1));
    assert!(erro(&resultado).contains("UTF-8"), "{}", erro(&resultado));
}

#[test]
fn f020_ac7_o_curl_recebe_as_travas_e_o_bora_para_um_byte_depois_do_limite() {
    // F-020 AC-7: só HTTPS, também no redirecionamento, TLS 1.2, sem o
    // ~/.curlrc (-q primeiro), sem tempo total e com o limite da lista.
    let catalogo = Catalogo::novo("ac7").com_role(ROLE);
    assert_eq!(catalogo.rodar(&["lista"]).status.code(), Some(0));
    let args = catalogo.args().unwrap();
    assert_eq!(args[0], "-q");
    for par in [
        ["--proto", "=https"],
        ["--proto-redir", "=https"],
        ["--max-filesize", "1048576"],
    ] {
        assert!(args.windows(2).any(|w| w == par), "{par:?} em {args:?}");
    }
    assert!(args.contains(&"--tlsv1.2".to_string()));
    assert!(args.contains(&"--speed-limit".to_string()));
    assert!(!args.contains(&"--max-time".to_string()));
    // F-020 AC-7: o rolê tem o limite de 2 MiB.
    assert_eq!(
        catalogo.rodar(&["ver", "teste-do-catalogo"]).status.code(),
        Some(0)
    );
    let args = catalogo.args().unwrap();
    assert!(
        args.windows(2).any(|w| w == ["--max-filesize", "2097152"]),
        "{args:?}"
    );

    // F-020 AC-7: um servidor que não diz o tamanho e manda demais.
    let grande = catalogo.bora(&["lista"], "", &catalogo.0, &[("TAMANHO", "1048577")]);
    assert_eq!(grande.status.code(), Some(1));
    assert!(
        erro(&grande).contains("passa do tamanho aceito"),
        "{}",
        erro(&grande)
    );
}
