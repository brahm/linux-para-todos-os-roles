# Motor de rolês

> O motor aplica, confere e desfaz um rolê lido de uma pasta: `role` valida o `role.toml`, `executor` roda os passos e grava o registro em `/var/lib/bora` antes de cada mudança, e `arquivos` abre cada trecho do caminho sem seguir link.

Tags: motor, rolê, executor, registro, desfazer, links simbólicos
Updated: 2026-12-09

## What we know

- **Onde está cada coisa.** O formato e a validação em `src/role.rs`,
  as três operações em `src/executor.rs`, a escrita segura em
  `src/arquivos.rs`, os menus em `src/menus.rs`. As regras estão nas
  especificações F-010 e F-012 de `docs/specs`.
- **O esquema é gerado.** `docs/specs/esquema-do-role.json` sai dos tipos
  de `src/role.rs` (D-039). Mudou um tipo ou um comentário de
  documentação dele? Rode `BORA_ATUALIZAR_ESQUEMA=1 cargo test f018` e
  confira a diferença; o teste falha enquanto a cópia estiver velha.
- **Testar sem mudar a máquina.** O `executor` roda programas pela
  interface `Sistema`; os testes usam um sistema falso e uma pasta
  temporária no lugar da pasta pessoal e do registro.
- **Testar de verdade.** Numa máquina descartável, como root:
  `bora aplicar --sim PASTA`, `bora conferir PASTA`, `bora desfazer --sim`.
  `SUDO_UID=<uid>` simula o sudo de uma conta comum, para ver o dono dos
  arquivos na pasta pessoal.
- **Testar nas cinco imagens.** `cargo build --release` e
  `tests/conteiner/todas.sh [IMAGEM...]` aplicam, conferem e desfazem o
  rolê de `tests/conteiner/roles/conteiner` num contêiner de cada distro
  do MVP. Os rolês desses testes ficam fora de `tests/fixtures/roles`,
  que o teste do menu lista inteira. Na sessão na nuvem, só as imagens do
  Ubuntu alcançam os espelhos da distro; as outras ficam para o CI.
- **Quem é a pessoa.** Com root, o `bora` usa o `SUDO_UID` e pergunta a
  conta ao `getent passwd`, que enxerga contas de rede. Sem `SUDO_UID`,
  as consultas e o `conferir` do rolê rodam como `nobody` (S-010), e o
  desfazer segue só com o registro, mesmo sem achar a conta.
- **Desfazer não trava.** Um arquivo que virou link, link físico, pasta
  ou arquivo grande depois do rolê conta como "mudou depois" e fica como
  está, com aviso. Um pacote do qual outro passou a depender fica
  instalado, com aviso, e a pendência vai para o registro (D-044).
- **Links.** Qualquer link em qualquer trecho é recusado, até nos trechos
  do sistema (D-042); o atalho marcado em `src/arquivos.rs` diz quando
  mudar isso.

## Why it is so

Desfazer é a operação que mais pode estragar uma máquina, por isso o
registro é gravado antes de cada passo mudar algo (F-012), e um arquivo
editado depois do rolê nunca é apagado (D-042). Os passos sabem desfazer
sozinhos (D-040).

## Related

- [Glossário](glossary.md)
