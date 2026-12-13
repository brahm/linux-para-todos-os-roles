# Painel

> O painel é gerado por `scripts/dashboard.py` e publicado em `/painel/` pelo workflow do site; ele mostra o custo das sessões (D-029), mas só das que foram gravadas em `sessions.tsv`.

Tags: painel, dashboard, sessões
Updated: 2026-12-12

## What we know

- Onde sai: Em `https://brahm.github.io/linux-para-todos-os-roles/painel/`,
  montado por `site/montar.sh` e publicado pelo `site.yml` a cada commit
  da `main` (D-022). Nada é publicado à mão.
- O que o alimenta: O inventário, o roteiro, o backlog, as decisões e
  os arquivos de `docs/dashboard/`. Desde o kit 2.0 o histórico vem do
  `git log` desses arquivos, e não de um registro do dia: o `site.yml`
  baixa o histórico inteiro (`fetch-depth: 0`) para o painel ter todos os
  dias.
- **As trilhas** são os quatro arquivos de `docs/inventory`: `bora`,
  `roles`, `site` e `projeto`, com os nomes de `docs/dashboard/config.toml`.
- O custo: `show_cost = true` mostra quanto os tokens de cada sessão
  custariam a preço de API. O valor vem de `docs/dashboard/sessions.tsv`.
- As sessões em nuvem: O gancho do Claude Code que grava
  `sessions.tsv` no fim de cada turno não rodou na sessão em nuvem que
  começou o projeto: ela foi aberta fora da pasta do repositório. Sem a
  linha da sessão, o painel não tem custo para mostrar. Para gravar à
  mão, no fim do trabalho:
  `echo '{"transcript_path": "CAMINHO.jsonl"}' | python3 scripts/sessions.py record`.
  A linha gravada assim ficou com a coluna do modelo vazia.
- **Uma fase `Security audit`** precisa ter esse nome, em inglês, no
  começo: é por ele que `scripts/security.py` sabe que a fase pede uma
  auditoria padrão (D-024).

## Why it is so

O painel em `/painel/` vem do briefing (D-007). O custo à mostra é um
pedido do Brahm (D-029).

## Related

- [GitHub](github.md)
- [Glossário](glossary.md)
