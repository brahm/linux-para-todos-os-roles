<picture>
  <source media="(prefers-color-scheme: dark)" srcset="marca/logotipo/logotipo-horizontal-escuro.svg">
  <img alt="Linux para todos os rolês" src="marca/logotipo/logotipo-horizontal.svg" width="520">
</picture>

# Linux para todos os rolês

Um catálogo de rolês e o `bora`, a ferramenta de terminal que os usa. Um
rolê é um roteiro reversível que deixa um computador com Linux pronto para
um uso (estudar, trabalhar, programar, jogar, rodar um serviço ou montar
um homelab) e sabe fazer três coisas: aplicar, conferir e desfazer. O
`bora` é escrito em Rust. Ele olha a máquina, baixa o rolê pedido, ajusta
o rolê com a ajuda de uma IA quando ele ainda não foi validado para aquela
máquina, e só então aplica.

As partes do projeto e as fronteiras entre elas estão no
[documento de arquitetura](docs/architecture.md), com o diagrama. O que o
projeto quer ser está em [docs/goals.md](docs/goals.md).

## Status

Em 2026-12-09 o projeto está na fase P1 do [roteiro](docs/roadmap.md), o
motor de rolês. O `bora` 0.1.0 lê um rolê de uma pasta, confere se a
máquina serve, aplica, confere e desfaz, e tem menus de terminal para
escolher e confirmar. Ainda não existe um rolê de verdade nem o catálogo,
que chegam na P2, e não existe uma versão publicada para baixar.

O [painel do projeto](https://brahm.github.io/linux-para-todos-os-roles/painel/)
mostra o progresso de cada fase, e o [histórico](HISTORY.md) lista as
mudanças.

## Como compilar

Precisa de um Linux e do Rust instalado pelo
[rustup](https://rustup.rs), que lê no `rust-toolchain.toml` a versão que
o projeto usa.

```sh
cargo build --release           # o binário sai em target/release/bora
./target/release/bora ajuda     # os comandos que já existem
cargo test                      # os testes
```

## Como contribuir

Leia o [CONTRIBUTING.md](CONTRIBUTING.md), que diz como testar, comentar o
código e mandar uma mudança, e a [documentação](docs/README.md), que
aponta para as decisões, o roteiro e o inventário do que falta fazer.
Agentes de código seguem o [AGENTS.md](AGENTS.md). Tudo é escrito em
português do Brasil, e o projeto inteiro é livre, sob a licença
[0BSD](LICENSE).
