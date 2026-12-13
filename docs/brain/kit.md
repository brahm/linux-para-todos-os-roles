# Ajustes do projeto nos arquivos do Project Kit

> O `scripts/update-kit.py` do kit 2.0.1 copia os arquivos do kit por cima dos deste projeto e só guarda o bloco `project` do `AGENTS.md`, as linhas a mais do `CODEOWNERS` e os arquivos que o kit dá uma vez. Depois de cada atualização, junte à mão os ajustes listados aqui.

Tags: kit, project-kit, atualização, update-kit, update-from-template, merge
Updated: 2026-12-12

## What we know

- Por que a lista fica aqui: Ela ficava no fim do `docs/kit.md`, que é
  um arquivo do kit. A atualização seguinte a apagaria junto com o resto
  do texto.
- Como juntar: Para cada arquivo da lista, rode
  `git merge-file ARQUIVO MODELO_ANTIGO MODELO_NOVO`. Os dois modelos são
  a pasta `project-template` do kit na versão antiga e na nova,
  preenchidas com os valores de `docs/kit.toml`. A atualização para a
  2.0.1 foi feita assim (#21).
- O que juntar:
  - toda action fixada pelo SHA do commit (D-010), no `checks.yml` e no
    `review.yml`. O `scripts/conferir-workflows.py` falha até estar
    assim;
  - no `review.yml`, o passo que recusa um pull request cuja base não é
    o ramo padrão (S-012), as regras lidas do ramo de base em
    `.review/base/`, o `python3 -I` e nada de `ocr` pelo npm (D-056);
  - no `checks.yml`, a condição sobre o autor do pull request (e não o
    `github.actor`), o `persist-credentials: false` e os limites de
    tempo;
  - no `scripts/setup-github.sh`, a segunda regra da `main`, com os
    checks vindos do GitHub Actions e sem exceção, e nada de
    `ci_review_on` (D-030);
  - as permissões mais estreitas do `.claude/settings.json`;
  - o `open-code-review` e o `close-task-set` pedindo a revisão de toda
    mudança (D-030);
  - no `scripts/check-evidence.py`, o `mod testes` de um arquivo Rust
    contado como teste. Os testes estão em
    `scripts/testes/test_scripts_do_kit.py`;
  - no `scripts/kit.py`, as tabelas do `decisions.md` achadas pela
    ordem, já que os títulos aqui são "Em vigor" e "Substituídas". Os
    testes estão no mesmo arquivo;
  - no `docs/kit.md`, a revisão automática que escolhe os arquivos pelo
    git, sem o `ocr` (D-056), e o parágrafo do `ci_review` em `false`
    (D-030);
  - as páginas de `docs` que o projeto escreveu em português ou ajustou:
    `README.md`, o índice do `brain/README.md` e a publicação do painel
    pelo `site.yml` no `dashboard/README.md` (D-022). Por isso o
    `dashboard.yml` do kit é apagado de novo.
- O que não precisa mais de ajuste: O `writing-style.md` e o
  `review.md` apontavam para `CONTRIBUTING.md#comentários`. O
  `CONTRIBUTING.md` agora tem a âncora `comments`, e o link do kit cai na
  seção "Comentários". O `scripts/testes/test_ancoras.py` confere todas as
  âncoras.
- Quando a lista encolhe: Quando o template trouxer um destes ajustes,
  tire a linha daqui na mesma atualização.

## Related

- [GitHub](github.md)
- [Painel](painel.md)
