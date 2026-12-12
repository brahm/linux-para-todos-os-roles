// SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
// SPDX-License-Identifier: 0BSD

//! A atualização do próprio `bora` (F-025, F-026, D-033, D-036, D-038):
//! verifica se existe versão nova e, a pedido, troca o binário por ela.
//!
//! O binário novo só entra depois de duas conferências, as mesmas do
//! `instalar.sh` (F-024): a soma SHA-256 do `SHA256SUMS` da versão e a
//! atestação de origem do GitHub, conferida pelo `cosign` numa versão fixa,
//! conferido pela soma e baixado só para isso (D-047). Baixa pela parte
//! [`catalogo`] e escreve pela parte [`arquivos`] (D-038).

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::arquivos::{self, ErroDeArquivo};
use crate::catalogo::{self, ErroDoCatalogo, Rede};

/// O repositório que publica as versões.
pub const REPOSITORIO: &str = "brahm/linux-para-todos-os-roles";

/// O nome do binário em cada versão publicada pelo `versao.yml`.
pub const ARQUIVO: &str = "bora-x86_64-linux";

/// O `cosign` que confere a atestação; os mesmos valores do `instalar.sh`.
/// Subir a versão é trocar os dois lá e aqui, na mesma mudança.
pub const COSIGN_VERSAO: &str = "v3.1.6";
pub const COSIGN_SHA256: &str = "318a99ade4156a0c4113aa983b46c0a0830fa7896a096c63121ee47b610a94c6";

/// Onde a atualização guarda, só durante ela, o que baixou: dentro da
/// pasta do registro, que só o root escreve. Uma pasta em `/tmp` poderia
/// ser criada antes por outra conta.
pub const PASTA_DE_TRABALHO: &str = "/var/lib/bora/atualizacao";

// Os limites de cada download. O cosign tem uns 140 MB.
const LIMITE_PEQUENO: u64 = 1024 * 1024;
const LIMITE_DO_BINARIO: u64 = 64 * 1024 * 1024;
const LIMITE_DO_COSIGN: u64 = 300 * 1024 * 1024;

/// Uma versão no formato das tags: `v0.1.0`, `v0.1.0-teste.1`. O `v` é
/// opcional na leitura, porque o `Cargo.toml` escreve sem ele.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versao {
    numeros: [u64; 3],
    sufixo: Option<String>,
}

impl Versao {
    /// Lê a versão, ou `None` quando ela foge do formato. O sufixo só tem
    /// letras, números, ponto e hífen, porque vai na URL e na identidade
    /// conferida pelo cosign.
    pub fn ler(texto: &str) -> Option<Self> {
        let texto = texto.strip_prefix('v').unwrap_or(texto);
        let (numeros, sufixo) = match texto.split_once('-') {
            Some((numeros, sufixo)) => (numeros, Some(sufixo)),
            None => (texto, None),
        };
        let mut partes = numeros.split('.').map(|parte| {
            (!parte.is_empty() && parte.bytes().all(|b| b.is_ascii_digit()))
                .then(|| parte.parse().ok())
                .flatten()
        });
        let numeros = [partes.next()??, partes.next()??, partes.next()??];
        if partes.next().is_some() {
            return None;
        }
        let sufixo = match sufixo {
            Some(s)
                if !s.is_empty()
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') =>
            {
                Some(s.to_string())
            }
            Some(_) => return None,
            None => None,
        };
        Some(Self { numeros, sufixo })
    }

    /// A versão é mais nova que a outra: pelos números e, com os mesmos
    /// números, a versão sem sufixo vence a pré-versão.
    pub fn mais_nova_que(&self, outra: &Self) -> bool {
        match self.numeros.cmp(&outra.numeros) {
            std::cmp::Ordering::Equal => match (&self.sufixo, &outra.sufixo) {
                (None, Some(_)) => true,
                (Some(a), Some(b)) => sufixo_maior(a, b),
                _ => false,
            },
            ordem => ordem.is_gt(),
        }
    }
}

/// Compara os sufixos como o semver: parte por parte, separadas por ponto,
/// números como números (`teste.10` vem depois de `teste.9`) e um número
/// antes de um texto.
fn sufixo_maior(a: &str, b: &str) -> bool {
    use std::cmp::Ordering;
    let ordem = a
        .split('.')
        .zip(b.split('.'))
        .map(|(x, y)| match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(x), Ok(y)) => x.cmp(&y),
            (Ok(_), Err(_)) => Ordering::Less,
            (Err(_), Ok(_)) => Ordering::Greater,
            (Err(_), Err(_)) => x.cmp(y),
        })
        .find(|ordem| ordem.is_ne())
        .unwrap_or_else(|| a.split('.').count().cmp(&b.split('.').count()));
    ordem.is_gt()
}

impl fmt::Display for Versao {
    /// Escreve como a tag: `v0.1.0`, `v0.1.0-teste.1`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c] = self.numeros;
        write!(f, "v{a}.{b}.{c}")?;
        match &self.sufixo {
            Some(sufixo) => write!(f, "-{sufixo}"),
            None => Ok(()),
        }
    }
}

/// Por que a atualização não aconteceu.
#[derive(Debug)]
pub enum ErroDaAtualizacao {
    /// Um download falhou.
    Rede(ErroDoCatalogo),
    /// O GitHub respondeu algo que não é a versão esperada.
    Resposta(String),
    /// A soma do binário ou do cosign não confere. Nada foi instalado.
    SomaErrada(&'static str),
    /// O cosign recusou a atestação, ou não rodou. Nada foi instalado.
    Atestacao(String),
    /// A escrita em disco falhou.
    Arquivo(ErroDeArquivo),
}

impl fmt::Display for ErroDaAtualizacao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rede(erro) => erro.fmt(f),
            Self::Resposta(texto) => write!(f, "a resposta do GitHub foi recusada: {texto}"),
            Self::SomaErrada(o_que) => {
                write!(f, "a soma {o_que} não confere; nada foi instalado")
            }
            Self::Atestacao(texto) => write!(
                f,
                "a atestação de origem não confere; nada foi instalado: {texto}"
            ),
            Self::Arquivo(erro) => erro.fmt(f),
        }
    }
}

impl std::error::Error for ErroDaAtualizacao {}

impl From<ErroDoCatalogo> for ErroDaAtualizacao {
    fn from(erro: ErroDoCatalogo) -> Self {
        Self::Rede(erro)
    }
}

impl From<ErroDeArquivo> for ErroDaAtualizacao {
    fn from(erro: ErroDeArquivo) -> Self {
        Self::Arquivo(erro)
    }
}

/// A versão deste `bora`, do `Cargo.toml`.
pub fn atual() -> Versao {
    Versao::ler(env!("CARGO_PKG_VERSION")).expect("a versão do Cargo.toml segue o formato")
}

/// Lê o `tag_name` da resposta de `releases/latest` do GitHub.
pub fn interpretar_ultima(json: &[u8]) -> Result<Versao, ErroDaAtualizacao> {
    let valor: serde_json::Value = serde_json::from_slice(json)
        .map_err(|erro| ErroDaAtualizacao::Resposta(erro.to_string()))?;
    let tag = valor["tag_name"]
        .as_str()
        .ok_or_else(|| ErroDaAtualizacao::Resposta("sem tag_name".to_string()))?;
    Versao::ler(tag)
        .ok_or_else(|| ErroDaAtualizacao::Resposta(format!("tag fora do formato: {tag:?}")))
}

/// A soma do arquivo no `SHA256SUMS`, no formato do `sha256sum`: 64
/// letras hexadecimais, dois espaços e o nome.
pub fn soma_no_sha256sums(texto: &str, nome: &str) -> Option<String> {
    texto.lines().find_map(|linha| {
        let (soma, resto) = linha.split_once("  ")?;
        (resto == nome && soma.len() == 64 && soma.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| soma.to_ascii_lowercase())
    })
}

/// F-025: a versão mais nova publicada, quando ela é mais nova que esta.
/// O GitHub não conta as pré-versões em `releases/latest`.
pub fn verificar(rede: &mut dyn Rede) -> Result<Option<Versao>, ErroDaAtualizacao> {
    let endereco = format!("https://api.github.com/repos/{REPOSITORIO}/releases/latest");
    let ultima = interpretar_ultima(&rede.baixar(&endereco, LIMITE_PEQUENO)?)?;
    Ok(ultima.mais_nova_que(&atual()).then_some(ultima))
}

/// Quem confere a atestação do binário. Na máquina é [`Cosign`]; nos
/// testes, um conferidor falso.
pub trait Conferidor {
    /// Confere a atestação de `binario` pelo pacote `bundle`, para a tag
    /// `versao` do workflow de versões. `cosign` é o programa já conferido
    /// pela soma, e `pasta` serve de HOME, para o cosign não escrever na
    /// pasta pessoal de ninguém (D-010).
    fn conferir(
        &mut self,
        cosign: &Path,
        pasta: &Path,
        bundle: &Path,
        binario: &Path,
        versao: &Versao,
    ) -> Result<(), String>;
}

/// Roda o `cosign verify-blob-attestation`, com a identidade do workflow
/// `versao.yml` deste repositório na tag pedida.
pub struct Cosign;

impl Conferidor for Cosign {
    fn conferir(
        &mut self,
        cosign: &Path,
        pasta: &Path,
        bundle: &Path,
        binario: &Path,
        versao: &Versao,
    ) -> Result<(), String> {
        let identidade = format!(
            "https://github.com/{REPOSITORIO}/.github/workflows/versao.yml@refs/tags/{versao}"
        );
        let saida = Command::new(cosign)
            .arg("verify-blob-attestation")
            .arg("--bundle")
            .arg(bundle)
            .args(["--type", "slsaprovenance1"])
            .args([
                "--certificate-oidc-issuer",
                "https://token.actions.githubusercontent.com",
            ])
            .arg("--certificate-identity")
            .arg(&identidade)
            .arg(binario)
            .env("HOME", pasta)
            .stdin(Stdio::null())
            .output()
            .map_err(|causa| format!("não consegui rodar o cosign: {causa}"))?;
        if saida.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&saida.stderr).trim().to_string())
        }
    }
}

/// F-026: baixa a versão, confere a soma e a atestação, e troca o binário
/// em `destino` pelo novo, de uma vez. A pasta de trabalho é criada só
/// para o root e apagada no fim, dê certo ou não.
pub fn instalar(
    rede: &mut dyn Rede,
    conferidor: &mut dyn Conferidor,
    versao: &Versao,
    pasta: &Path,
    destino: &Path,
) -> Result<(), ErroDaAtualizacao> {
    instalar_com(rede, conferidor, versao, pasta, destino, COSIGN_SHA256)
}

/// [`instalar`] com a soma do cosign dada, para os testes usarem um cosign
/// falso.
fn instalar_com(
    rede: &mut dyn Rede,
    conferidor: &mut dyn Conferidor,
    versao: &Versao,
    pasta: &Path,
    destino: &Path,
    soma_do_cosign: &str,
) -> Result<(), ErroDaAtualizacao> {
    arquivos::criar_pasta(pasta, 0o700)?;
    let resultado = {
        // Duas atualizações ao mesmo tempo dividiriam a mesma pasta: a
        // segunda para aqui, com o erro de ocupado. O `?` sai da função
        // antes da limpeza abaixo, que apagaria a pasta da primeira.
        let _trava = arquivos::travar(&pasta.join("trava"))?;
        instalar_em(rede, conferidor, versao, pasta, destino, soma_do_cosign)
    };
    // A pasta inteira sai, com o cache que o cosign deixa nela (o HOME dele
    // é ela). É só do root e foi criada aqui; o remove_dir_all não segue
    // link. A limpeza não esconde o erro da instalação, que importa mais.
    let _ = std::fs::remove_dir_all(pasta);
    resultado
}

fn instalar_em(
    rede: &mut dyn Rede,
    conferidor: &mut dyn Conferidor,
    versao: &Versao,
    pasta: &Path,
    destino: &Path,
    soma_do_cosign: &str,
) -> Result<(), ErroDaAtualizacao> {
    let base = format!("https://github.com/{REPOSITORIO}/releases/download/{versao}");
    let binario = rede.baixar(&format!("{base}/{ARQUIVO}"), LIMITE_DO_BINARIO)?;
    let somas = rede.baixar(&format!("{base}/SHA256SUMS"), LIMITE_PEQUENO)?;
    let bundle = rede.baixar(&format!("{base}/{ARQUIVO}.sigstore.json"), LIMITE_PEQUENO)?;

    let esperada = soma_no_sha256sums(&String::from_utf8_lossy(&somas), ARQUIVO)
        .ok_or_else(|| ErroDaAtualizacao::Resposta(format!("o SHA256SUMS não tem o {ARQUIVO}")))?;
    if catalogo::soma(&binario) != esperada {
        return Err(ErroDaAtualizacao::SomaErrada("do binário"));
    }

    let cosign = rede.baixar(
        &format!("https://github.com/sigstore/cosign/releases/download/{COSIGN_VERSAO}/cosign-linux-amd64"),
        LIMITE_DO_COSIGN,
    )?;
    if catalogo::soma(&cosign) != soma_do_cosign {
        return Err(ErroDaAtualizacao::SomaErrada("do cosign"));
    }

    // O cosign lê o binário do disco; o que entra no destino são os bytes
    // já conferidos na memória, e não uma nova leitura do arquivo.
    let caminho_do_binario = pasta.join(ARQUIVO);
    let caminho_do_bundle = pasta.join("bundle.json");
    let caminho_do_cosign = pasta.join("cosign");
    arquivos::escrever(&caminho_do_binario, &binario, 0o600, None)?;
    arquivos::escrever(&caminho_do_bundle, &bundle, 0o600, None)?;
    arquivos::escrever(&caminho_do_cosign, &cosign, 0o700, None)?;
    conferidor
        .conferir(
            &caminho_do_cosign,
            pasta,
            &caminho_do_bundle,
            &caminho_do_binario,
            versao,
        )
        .map_err(ErroDaAtualizacao::Atestacao)?;

    arquivos::escrever(destino, &binario, 0o755, None)?;
    Ok(())
}

/// Onde está o `bora` que roda agora, que é o que a atualização troca.
pub fn este_binario() -> io::Result<PathBuf> {
    std::env::current_exe()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::arquivos::testes::Pasta;
    use std::collections::HashMap;

    #[test]
    fn f025_le_e_compara_versoes() {
        let v = |t| Versao::ler(t).unwrap();
        assert_eq!(v("0.1.0").to_string(), "v0.1.0");
        assert_eq!(v("v0.1.0-teste.1").to_string(), "v0.1.0-teste.1");
        for ruim in [
            "",
            "v1",
            "v1.2",
            "v1.2.3.4",
            "v1.x.3",
            "v1.2.3-",
            "v1.2.3-a/b",
            "v1.2.3-a b",
            "latest",
        ] {
            assert_eq!(Versao::ler(ruim), None, "{ruim}");
        }
        assert!(v("v0.2.0").mais_nova_que(&v("v0.1.9")));
        assert!(v("v0.10.0").mais_nova_que(&v("v0.9.0")));
        assert!(v("v0.1.0").mais_nova_que(&v("v0.1.0-teste.2")));
        assert!(v("v0.1.0-teste.2").mais_nova_que(&v("v0.1.0-teste.1")));
        assert!(v("v0.1.0-teste.10").mais_nova_que(&v("v0.1.0-teste.9")));
        assert!(v("v0.1.0-teste.1.1").mais_nova_que(&v("v0.1.0-teste.1")));
        assert!(v("v0.1.0-teste").mais_nova_que(&v("v0.1.0-1")));
        assert!(!v("v0.1.0").mais_nova_que(&v("v0.1.0")));
        assert!(!v("v0.1.0-teste.1").mais_nova_que(&v("v0.1.0")));
    }

    #[test]
    fn f025_le_a_resposta_e_o_sha256sums() {
        let ultima = interpretar_ultima(br#"{"tag_name": "v0.2.0", "name": "x"}"#).unwrap();
        assert_eq!(ultima.to_string(), "v0.2.0");
        assert!(interpretar_ultima(br#"{"tag_name": "v0.2.0/../x"}"#).is_err());
        assert!(interpretar_ultima(b"{}").is_err());
        let soma = "a".repeat(64);
        let texto = format!("{soma}  outro\n{}  {ARQUIVO}\n", "B".repeat(64));
        assert_eq!(soma_no_sha256sums(&texto, ARQUIVO), Some("b".repeat(64)));
        assert_eq!(
            soma_no_sha256sums("xyz  bora-x86_64-linux\n", ARQUIVO),
            None
        );
        assert_eq!(
            soma_no_sha256sums(&format!("{soma}  {ARQUIVO}.velho\n"), ARQUIVO),
            None
        );
    }

    /// Uma rede falsa: cada endereço tem uma resposta.
    struct RedeFalsa(HashMap<String, Vec<u8>>);

    impl Rede for RedeFalsa {
        fn baixar(&mut self, endereco: &str, _limite: u64) -> Result<Vec<u8>, ErroDoCatalogo> {
            self.0
                .get(endereco)
                .cloned()
                .ok_or_else(|| ErroDoCatalogo::Rede(format!("404 {endereco}")))
        }
    }

    /// Um conferidor falso que aceita ou recusa, e anota a versão.
    struct ConferidorFalso {
        aceita: bool,
        visto: Option<String>,
    }

    impl Conferidor for ConferidorFalso {
        fn conferir(
            &mut self,
            cosign: &Path,
            pasta: &Path,
            _bundle: &Path,
            binario: &Path,
            versao: &Versao,
        ) -> Result<(), String> {
            assert!(cosign.exists() && binario.exists());
            // Como o cosign de verdade, deixa o cache no HOME.
            std::fs::create_dir_all(pasta.join(".sigstore/root")).unwrap();
            std::fs::write(pasta.join(".sigstore/root/trusted_root.json"), b"{}").unwrap();
            self.visto = Some(versao.to_string());
            if self.aceita {
                Ok(())
            } else {
                Err("identidade errada".into())
            }
        }
    }

    /// Uma versão publicada, com o binário, a soma, o pacote e o cosign.
    fn rede(binario: &[u8], soma: &str, cosign: &[u8]) -> RedeFalsa {
        let base = format!("https://github.com/{REPOSITORIO}/releases/download/v0.9.0");
        RedeFalsa(HashMap::from([
            (format!("{base}/{ARQUIVO}"), binario.to_vec()),
            (
                format!("{base}/SHA256SUMS"),
                format!("{soma}  {ARQUIVO}\n").into_bytes(),
            ),
            (format!("{base}/{ARQUIVO}.sigstore.json"), b"{}".to_vec()),
            (
                format!(
                    "https://github.com/sigstore/cosign/releases/download/{COSIGN_VERSAO}/cosign-linux-amd64"
                ),
                cosign.to_vec(),
            ),
        ]))
    }

    #[test]
    fn f026_soma_errada_nao_instala_e_limpa() {
        let pasta = Pasta::na_vez("atualizar-soma");
        let destino = pasta.0.join("bin/bora");
        let trabalho = pasta.0.join("trabalho");
        let versao = Versao::ler("v0.9.0").unwrap();
        let mut conferidor = ConferidorFalso {
            aceita: true,
            visto: None,
        };

        // O binário não bate com o SHA256SUMS.
        let mut r = rede(b"novo", &"0".repeat(64), b"cosign");
        let erro = instalar(&mut r, &mut conferidor, &versao, &trabalho, &destino).unwrap_err();
        assert!(
            matches!(erro, ErroDaAtualizacao::SomaErrada("do binário")),
            "{erro}"
        );

        // O binário bate, e o cosign baixado não tem a soma fixa.
        let mut r = rede(b"novo", &catalogo::soma(b"novo"), b"cosign trocado");
        let erro = instalar(&mut r, &mut conferidor, &versao, &trabalho, &destino).unwrap_err();
        assert!(
            matches!(erro, ErroDaAtualizacao::SomaErrada("do cosign")),
            "{erro}"
        );

        assert!(!destino.exists());
        assert!(!trabalho.exists());
        assert_eq!(conferidor.visto, None);
    }

    #[test]
    fn f026_a_atestacao_decide_e_o_binario_entra_inteiro() {
        let pasta = Pasta::na_vez("atualizar-atestacao");
        let destino = pasta.0.join("bin/bora");
        let trabalho = pasta.0.join("trabalho");
        let versao = Versao::ler("v0.9.0").unwrap();
        let soma_do_cosign = catalogo::soma(b"cosign");
        std::fs::create_dir_all(destino.parent().unwrap()).unwrap();
        std::fs::write(&destino, b"velho").unwrap();

        // A atestação recusada: o binário velho fica.
        let mut recusa = ConferidorFalso {
            aceita: false,
            visto: None,
        };
        let mut r = rede(b"novo", &catalogo::soma(b"novo"), b"cosign");
        let erro = instalar_com(
            &mut r,
            &mut recusa,
            &versao,
            &trabalho,
            &destino,
            &soma_do_cosign,
        )
        .unwrap_err();
        assert!(matches!(erro, ErroDaAtualizacao::Atestacao(_)), "{erro}");
        assert_eq!(std::fs::read(&destino).unwrap(), b"velho");
        assert_eq!(recusa.visto.as_deref(), Some("v0.9.0"));

        // A atestação aceita: o binário novo entra, executável, e a pasta
        // de trabalho some.
        let mut aceita = ConferidorFalso {
            aceita: true,
            visto: None,
        };
        instalar_com(
            &mut r,
            &mut aceita,
            &versao,
            &trabalho,
            &destino,
            &soma_do_cosign,
        )
        .unwrap();
        assert_eq!(std::fs::read(&destino).unwrap(), b"novo");
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&destino).unwrap().permissions().mode() & 0o777,
            0o755
        );
        assert!(!trabalho.exists());
    }

    #[test]
    fn f025_a_segunda_atualizacao_nao_apaga_a_pasta_da_primeira() {
        let pasta = Pasta::na_vez("atualizar-ocupado");
        let destino = pasta.0.join("bin/bora");
        let trabalho = pasta.0.join("trabalho");
        std::fs::create_dir_all(&trabalho).unwrap();
        // A primeira atualização segura a trava e já baixou um arquivo.
        let _primeira = arquivos::travar(&trabalho.join("trava")).unwrap();
        std::fs::write(trabalho.join("cosign"), b"meio").unwrap();

        let mut conferidor = ConferidorFalso {
            aceita: true,
            visto: None,
        };
        let mut r = rede(b"novo", &catalogo::soma(b"novo"), b"cosign");
        let versao = Versao::ler("v0.9.0").unwrap();
        let erro = instalar(&mut r, &mut conferidor, &versao, &trabalho, &destino).unwrap_err();
        assert!(
            matches!(erro, ErroDaAtualizacao::Arquivo(ErroDeArquivo::Ocupado(_))),
            "{erro}"
        );
        assert_eq!(std::fs::read(trabalho.join("cosign")).unwrap(), b"meio");
    }

    #[test]
    fn f024_o_cosign_do_instalador_e_o_mesmo_da_atualizacao() {
        // Subir o cosign é trocar a versão e a soma nos dois lugares.
        let script = include_str!("../install/instalar.sh");
        assert!(script.contains(&format!("\ncosign_versao={COSIGN_VERSAO}\n")));
        assert!(script.contains(&format!("\ncosign_sha256={COSIGN_SHA256}\n")));
    }
}
