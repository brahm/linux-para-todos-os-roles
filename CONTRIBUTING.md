# Como contribuir com o Linux para todos os rolês

Obrigado por olhar. Comece pelo [docs/README.md](docs/README.md): ele
aponta para os objetivos, a arquitetura e o roteiro. Os agentes de código
seguem as mesmas regras, escritas para eles no [AGENTS.md](AGENTS.md).

## Compilar e testar

Você precisa de um Linux, do Rust instalado pelo
[rustup](https://rustup.rs) (o `rust-toolchain.toml` escolhe a versão) e
do Python 3.11 ou mais novo, com o PyYAML (`python3-yaml` no Debian e no
Ubuntu), para os scripts de conferência. Os testes da caixa de areia usam o
bubblewrap. No Ubuntu, ele também precisa de um perfil do AppArmor:

```sh
sudo apt install bubblewrap apparmor-profiles
sudo cp /usr/share/apparmor/extra-profiles/bwrap-userns-restrict /etc/apparmor.d/
sudo apparmor_parser -r /etc/apparmor.d/bwrap-userns-restrict
```

```sh
cargo build                     # compila o bora
cargo run -- inventario         # roda sem instalar
cargo test                      # os testes do bora
cargo fmt --all                 # formata o código
cargo clippy --all-targets -- --deny warnings

site/montar.sh                  # monta o site em _site/ e confere os links
scripts/check-all.sh            # tudo o que o CI confere
```

Enquanto trabalha, rode os testes do que você mudou. Antes de mandar a
mudança, rode o `scripts/check-all.sh` uma vez.

## O que uma mudança precisa ter

1. Todo trabalho pertence a uma linha do
   [inventário](docs/inventory/README.md). Cite as linhas no pull request
   e nos testes.
2. O que nenhuma referência define ganha
   critérios de aceitação numa página de [docs/specs](docs/specs/README.md),
   escrita antes do código.
3. A lógica tem testes de unidade, no módulo dela. O que o
   `bora` mostra a uma pessoa é testado pelo binário, em `tests/`. Um rolê
   é testado numa máquina limpa da distro
   ([docs/verification.md](docs/verification.md)). Cada critério de
   aceitação tem um teste que o cita.
4. A mudança respeita a arquitetura e os padrões de
   [docs/architecture.md](docs/architecture.md) e
   [docs/engineering.md](docs/engineering.md). Essa página também traz a lista
   para revisar uma mudança antes de mandar. Mudou uma parte? O diagrama
   muda junto.
5. O que estende um padrão (um formato, um
   protocolo) é documentado na mesma mudança.
6. O que você pretendia fazer e não fez
   ganha uma linha em [docs/backlog/deferred.tsv](docs/backlog/README.md)
   no mesmo pull request.
7. Todo arquivo tem um cabeçalho SPDX ou é coberto pelo
   `REUSE.toml`. Nada cuja licença proíba entra no repositório.
8. Toda action de um workflow é fixada pelo SHA do
   commit, com a versão num comentário ao lado. O CI barra a que não
   estiver.

<a id="comments"></a>

## Comentários

O código é lido por pessoas e por agentes, muitas vezes um arquivo de cada
vez, sem o resto do projeto à mão. Comente para que qualquer um dos dois
entenda o arquivo lendo só ele, e nunca repita o que o código já diz.

- **Cada arquivo de código** abre com um cabeçalho curto, de uma a três
  linhas: para que o arquivo serve e onde ele se encaixa (quem o chama, de
  que ele depende). Um padrão com nome que ele use é citado ali.
- **Cada item público** (uma função, um tipo ou um comando que outro
  código chama) tem um comentário de documentação curto, na forma que a
  linguagem espera: o que faz, as entradas e a saída, os erros que devolve
  e qualquer efeito colateral. Deixe de fora o que o nome e os tipos já
  dizem. Uma função interna cujo nome diz tudo não precisa de comentário.
- **Dentro de uma função**, o comentário diz só o porquê que o código não
  mostra: um limite, uma ordem que importa, um contorno, a razão do
  caminho menos óbvio, em uma ou duas linhas. Cite a linha ou a decisão
  que explica o comportamento: `(F-012)`, `(D-010)`. Quando a razão pede
  mais, aponte para a página de `docs`.
- Um atalho deliberado diz o limite e quando trocar:
  `shortcut: <o limite>, <quando trocar>`. A palavra fica em inglês porque
  o script de conferência procura por ela. O atalho ocupa uma linha só,
  logo depois do sinal de comentário (`# shortcut: ...`): escrito dentro
  de uma docstring ou quebrado em duas linhas, ele some do registro dos
  atalhos (L-004).
- Nada de comentário que repete o código, de código comentado ou de notas
  sobre a história de uma mudança: isso vai na mensagem do commit. Um
  comentário que a mudança torna falso é corrigido na mesma mudança.
- Os comentários, os nomes e as mensagens são em português do Brasil.

## Commits e pull requests

A mensagem de um commit diz o que mudou e por quê, no imperativo, com um
assunto de até 72 caracteres. Um pull request cita as linhas do inventário
que cobre, diz como foi testado e se um revert o desfaz, e lista o que
ficou por fazer (o [modelo](.github/pull_request_template.md) pede cada
item). A `main` só recebe mudanças por pull request, com as conferências
do CI passando (D-018).
