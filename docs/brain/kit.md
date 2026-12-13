# Ajustes do projeto nos arquivos do Project Kit

> Desde o kit 2.0.3, o `scripts/update-kit.py` junta em três vias (o modelo da versão do projeto, o projeto e o modelo novo) e marca os conflitos. Ao resolver um conflito, guarde os ajustes listados aqui.

Tags: kit, project-kit, atualização, update-kit, update-from-template, merge
Updated: 2026-12-13

## What we know

- Por que a lista fica aqui: o `docs/kit.md` é um arquivo do kit, e a
  atualização troca o texto dele.
- Como atualizar: clone o kit com `git clone --filter=blob:none`, que
  traz o histórico, e rode
  `python3 KIT/project-template/scripts/update-kit.py KIT/project-template --project .`.
  Ele lista os arquivos em conflito. A atualização para a 2.0.8 foi
  feita assim.
- O que guardar ao resolver um conflito:
  - a `actions/checkout` na v7.0.1 (o kit fixa a v6.1.0; as duas clonam
    um repositório em SHA-256);
  - no `checks.yml`, os nomes dos passos em português, a condição sobre
    o autor do pull request (e não o `github.actor`), o
    `persist-credentials: false`, a `classify` sem `--ci-review` (D-030) e
    o REUSE pela `fsfe/reuse-action` fixada por SHA, e não um
    `pip install` sem soma de verificação;
  - no `scripts/setup-github.sh`, a segunda regra da `main`
    ("agent-kit: main checks"), com os checks vindos do GitHub Actions e
    sem exceção. Os checks que ela já exige ficam, como o kit faz com a
    regra única dele;
  - as permissões mais estreitas do `.claude/settings.json`;
  - o `open-code-review` e o `close-task-set` pedindo a revisão de toda
    mudança (D-030), e o parágrafo do `ci_review` em `false` no
    `docs/kit.md`;
  - no `scripts/check-evidence.py`, o `mod testes` de um arquivo Rust
    contado como teste só quando o módulo está no próprio arquivo
    (`mod testes {`). O kit conta tudo depois de `#[cfg(test)]`, e um
    `mod testes;` que aponta para outro arquivo faria o resto do código
    virar teste. Os testes estão em `scripts/testes/test_scripts_do_kit.py`;
  - as páginas de `docs` que o projeto escreveu em português ou
    ajustou: `README.md`, o índice do `brain/README.md` e a publicação do
    painel pelo `site.yml` no `dashboard/README.md` (D-022). O kit não
    traz mais o `dashboard.yml` quando outro workflow publica no Pages.
- O que o kit já resolve: as actions fixadas por SHA, o endurecimento
  do `review.yml` (base que não é a `main`, regras lidas do ramo de base,
  `python3 -I`, nada de `ocr` pelo npm), o `kit.py decide` com as tabelas
  traduzidas (pelas marcas `<!-- decisions: current -->` e
  `<!-- decisions: replaced -->` do `decisions.md`) e os títulos do
  `records.py` em português.
- Quando a lista encolhe: quando o template trouxer um destes ajustes,
  tire a linha daqui na mesma atualização.

## Related

- [GitHub](github.md)
- [Painel](painel.md)
