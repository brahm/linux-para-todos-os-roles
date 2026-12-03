# Lessons

What went wrong in Linux para todos os rolês, and the guard that now prevents it.
The rules of [AGENTS.md](../AGENTS.md) were born this way: a complication
or a failure that the owner caught became a rule. This page keeps that
going without the owner having to write the rule.

A row is added when the owner corrects an agent or has to repeat an
instruction, when a check or a review catches what a rule should have
prevented, when the same mistake happens twice, or when work is redone
because something was not specified.

## The register

| Id | Date | What went wrong | Cause | Guard | Status |
| --- | --- | --- | --- | --- | --- |
| L-001 | 2026-12-02 | O trabalho começou sobre uma cópia antiga do repositório, que estava no ambiente do agente, e o Brahm precisou avisar que o repositório no GitHub era novo e vazio | O ambiente trazia em cache um clone do repositório apagado, com o mesmo endereço, e ninguém comparou o clone com o GitHub antes de planejar | Regra 1 do AGENTS.md: numa sessão em nuvem, comparar o clone com o GitHub (`git ls-remote origin`) antes de qualquer plano. A nota [GitHub](brain/github.md) explica como reconhecer o caso | proposed |
| L-002 | 2026-12-02 | As duas conferências do Project Kit falharam no primeiro commit da `main`: a `actions/checkout@v5` não baixa um repositório SHA-256 | O GitHub criou o repositório com SHA-256, e os workflows do modelo usam uma versão da action anterior à 6.0.3, a primeira que entende esse formato | As actions foram fixadas na `v7.0.1`, e o cabeçalho do `checks.yml`, o [engineering.md](engineering.md#the-technology-of-this-project) e a nota [GitHub](brain/github.md) dizem a versão mínima | proposed |
| L-003 | 2026-12-02 | O primeiro commit feito pelo instalador do kit não passaria no REUSE: faltavam os textos das licenças 0BSD e MIT em `LICENSES/` | O instalador só baixa os textos quando a ferramenta `reuse` está instalada, e segue em frente sem avisar quando não está | Os textos entraram no primeiro commit, e o job de regras do `checks.yml` roda o REUSE em todo pull request | proposed |
| L-004 | 2026-12-02 | Os dois atalhos deliberados do projeto não apareciam no registro dos atalhos nem no painel, que diziam "nenhum atalho": um estava dentro de uma docstring e o outro no meio de um comentário de várias linhas | O `scripts/ponytail.py` só enxerga um `shortcut:` numa linha só, logo depois do sinal de comentário, e nenhuma conferência avisa quando o marcador aparece fora dessa forma. A regra do CONTRIBUTING.md não dizia a forma | O teste `scripts/testes/test_atalhos.py` falha quando uma linha começa por `shortcut:` e o registro não a enxerga, e o [CONTRIBUTING.md](../CONTRIBUTING.md#comentários) agora diz a forma. A auditoria de 2026-12-02 achou o caso | proposed |
| L-005 | 2026-12-02 | O trabalho parou por duas horas no fechamento da P0: a auditoria de segurança rodou quatro agentes ao mesmo tempo e esgotou o limite de cinco horas do plano do Brahm | A skill `security-audit` manda os caçadores numa leva só, e nada dizia quanto do limite do plano uma auditoria gasta nem mandava pesar isso antes de começar | A página [security](security/README.md) passou a dizer que neste projeto os agentes de uma auditoria rodam um por vez, e que o Brahm é avisado antes de uma auditoria completa começar | proposed |
| L-006 | 2026-12-02 | Os achados da auditoria de segurança ganharam ids `S-001` a `S-009`, os mesmos de linhas do inventário do site, e o diário e o backlog citaram os dois sem distinção | O kit numera os achados de segurança com `S-`, e o `start-project` deu a mesma letra à trilha do site deste projeto | O `scripts/check-docs.py` recusa um `S-` que não é linha do inventário. Os textos do projeto citam um achado de segurança pelo número no registro (`achado 6 do registro de segurança`), como a página [security](security/README.md) agora diz | proposed |

| Column | Meaning |
| --- | --- |
| `Id` | `L-` and a number of at least three digits, never reused |
| `What went wrong` | The event, in one sentence, without blame |
| `Cause` | Why it could happen: no rule, an unclear rule, a rule nobody applied, something not specified |
| `Guard` | What now prevents it, and where: the check, the skill, the rule or the page |
| `Status` | `open` (no guard yet), `guarded` (the guard is in this project), `proposed` (worth taking to the template), or `in template` with the pull request that took it there |

## Choosing the guard

Take the first of these that would have caught the problem:

1. **A check** in `scripts/` that `scripts/check-all.sh` and the CI run.
   It costs nothing when it passes, and it cannot be forgotten.
2. **A line in the skill** that runs at that moment.
3. **A sharper wording** of a rule that already exists in AGENTS.md.
4. **A new rule** in AGENTS.md, only when none of the others can do it.

A default of design or of code goes in [engineering.md](engineering.md).
AGENTS.md is read at the start of every session, so it stays short: when
a rule needs detail, the detail goes to a page of `docs` or to a skill.

## Taking a lesson to the template

A lesson that would help any project, not only this one, gets the status
`proposed`, and the owner is told. The `update-from-template` skill says
how it travels to the template this project was made from
([kit.md](kit.md)).
