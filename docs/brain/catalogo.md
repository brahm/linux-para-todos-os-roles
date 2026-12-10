# Catálogo de rolês

> O `bora` baixa `roles/lista.toml` e `roles/<id>/role.toml` da `main` pelo `curl`, e só usa um rolê cuja soma SHA-256 bate com a da lista; um argumento sem barra é um id do catálogo.

Tags: catálogo, rede, curl, lista, sha256, roles
Updated: 2026-12-10

## What we know

- **Onde está.** `src/catalogo.rs`; as regras em
  [F-020](../specs/F-020-catalogo.md). Os rolês oficiais ficam em
  `roles/<id>/role.toml`, com a pasta igual ao `id`.
- **A lista é gerada.** Mudou ou criou um rolê em `roles/`? Rode
  `BORA_ATUALIZAR_LISTA=1 cargo test r004` e confira a diferença; o
  teste falha enquanto a lista estiver velha.
- **Id ou pasta.** `bora aplicar pronto-para-estudar` usa o catálogo;
  `bora aplicar ./pasta` usa o disco. Só a barra decide.
- **Testar sem rede.** Os testes usam uma `Rede` falsa. O `curl` de
  verdade alcança o `raw.githubusercontent.com` da sessão na nuvem, mas
  os contêineres da sessão não; o endereço do catálogo é fixo, então um
  rolê novo só aparece no `bora lista` depois do merge na `main`.
- **Sem curl.** Como root, o `bora` instala o `curl` pelo gerenciador
  da distro (D-045); a imagem do Ubuntu vem sem ele e serve para ver isso.

## Why it is so

A rede passa por uma parte só (fronteira 5) e pelo `curl`, para não
trazer uma pilha de TLS em Rust a um binário que roda como root (D-045).
A lista fica no próprio repositório e passa pelo CI (D-046).

## Related

- [Motor de rolês](motor.md)
