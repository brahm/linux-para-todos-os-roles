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
| L-007 | 2026-12-12 | A atualização para o kit 2.0.1 copiou o modelo por cima de 13 arquivos do kit que o projeto tinha ajustado (actions por SHA, endurecimento do review.yml, setup-github.sh, settings.json, skills de revisão, páginas em português) e trouxe de volta o dashboard.yml apagado pela D-022; rodada de novo na mesma versão, desfaria tudo outra vez | O scripts/update-kit.py só guarda o bloco project do AGENTS.md, o CODEOWNERS e os arquivos ONCE; o resto é cópia, sem a base do modelo antigo para separar o que o projeto ajustou do que o kit mudou. A lista do que juntar à mão ficava no docs/kit.md, que a própria atualização substitui | A lista saiu para a nota brain/kit.md, que é do projeto. Proposta ao template: juntar em três vias (modelo antigo preenchido, projeto, modelo novo) com git merge-file, listar os conflitos e não recriar um arquivo do kit que o projeto apagou; num protótipo, a mesma atualização deixou os 13 arquivos como estavam e o review.yml saiu igual à junção feita à mão no #21 | proposed |
| L-008 | 2026-12-12 | Três scripts e páginas do kit dependem de títulos em inglês: o kit.py decide não achava as tabelas Em vigor e Substituídas (B-021), as regras apontam para CONTRIBUTING.md#comments numa página com a seção Comentários, e a migração pôs as marcas records fora da Linha do tempo | O kit acha as seções pelo texto do título em inglês, e nenhuma conferência olha a âncora de um link; um projeto em outra língua não tem como saber | O kit.py acha as tabelas do decisions.md pela ordem quando o título não está em inglês, o CONTRIBUTING.md tem a âncora comments, e scripts/testes/test_ancoras.py confere a âncora de todo link entre páginas. Proposta ao template: o mesmo no kit.py, a conferência de âncoras no check-docs.py e as marcas da migração pela ordem das seções | proposed |
| L-009 | 2026-12-12 | O check-evidence.py deixava como legacy itens testados no mod testes de src/, e o projeto repetia testes em tests/ só para a conferência ver (B-020) | O script só conta como teste um arquivo numa pasta de testes ou com nome de teste; os testes de unidade do Rust ficam no próprio arquivo de código | O check-evidence.py conta o que vem depois de #[cfg(test)] mod de um arquivo .rs, e scripts/testes/test_scripts_do_kit.py cobre o caso e o id citado fora do módulo de testes. Proposta ao template: o mesmo no check-evidence.py | proposed |
| L-010 | 2026-12-12 | Só por receber as marcas records, o diário histórico passou a falhar com 110 rótulos em negrito, e uma linha nova no CONTRIBUTING.md fez falhar 8 rótulos antigos. A meta do MVP no goals.md, que diz "funcionando" e depois "ponta a ponta", é recusada como palavra de vendas | O check-prose.py confere a página inteira que a mudança toca, não as linhas que ela mudou, e a lista de palavras de vendas tem a expressão das duas primeiras palavras sem excluir quando vem "a ponta" depois | Proposta ao template: conferir só as linhas que a mudança acrescenta numa página que já existia (a página nova inteira), e excluir da palavra de vendas o caso seguido de "a ponta". Aqui, as páginas tocadas foram corrigidas | proposed |
| L-011 | 2026-12-12 | O repositório faz o merge com squash com a mensagem padrão do GitHub, e o records.py só monta o HISTORY.md e o diário a partir do título e da descrição do pull request; nada avisava | O scripts/setup-github.sh da 2.0 ajusta o merge com squash, mas só quando o maker o roda, e ele não foi rodado depois da atualização. Nada confere a configuração depois, e rodá-lo sem --check tiraria da regra da main os jobs do project.yml | Proposta ao template: o update-from-template e o status.py lembram de rodar o setup-github.sh quando a versão do kit muda, e o script ganha um modo que só confere as configurações. Aqui, o Brahm muda em Settings, General, Pull Requests | proposed |
| L-012 | 2026-12-12 | A reuse 6.x instalada à mão recusou um texto de teste com SPDX em src/catalogo.rs que a reuse 5.x do CI aceita (B-022) | O checks.yml do kit fixa a reuse-action numa versão que traz a reuse 5.x, e quem roda a check-all.sh no computador tem a versão que o pip instalar | O trecho está entre REUSE-IgnoreStart e REUSE-IgnoreEnd, e a reuse 6.3.0 passa. Proposta ao template: subir a reuse-action para a versão com a reuse 6.x e dizer no check-all.sh qual versão o CI usa | proposed |
| L-013 | 2026-12-22 | O review.py e o update-kit.py calculavam o id de arquivo com SHA-1 à mão, e este repositório usa SHA-256: o docs/kit-files.tsv nunca batia com o git, e a impressão digital de um link simbólico mudava entre a sessão e o CI (B-023) | Os scripts do kit montavam o objeto do git com hashlib.sha1, supondo o formato de objetos padrão, e nenhum teste rodava num repositório SHA-256 | Os dois scripts pedem o id ao git hash-object, que usa o formato do repositório, e scripts/testes/test_scripts_do_kit.py confere o id contra o git num repositório SHA-256. Proposta ao template: o mesmo no review.py e no update-kit.py | proposed |
| L-014 | 2026-12-23 | O diário passou a falhar a conferência de links depois do merge do #25: a descrição do pull request citava docs/specs/... a partir da raiz, e o records.py a copiou para docs/project-log.md, onde o link aponta para docs/docs/specs | O records.py copia a descrição como está, e um link relativo dela parte da raiz do repositório, enquanto o diário mora em docs/ | O records.py escreve os links relativos da descrição a partir da raiz (/docs/...), e scripts/testes/test_scripts_do_kit.py cobre o caso. Proposta ao template: o mesmo no records.py | proposed |
| L-015 | 2026-12-23 | O check-evidence.py não cobrava nenhum dos critérios de aceitação do inventário, e cinco deles ficaram sem teste até a auditoria da P4 (B-024) | O script só reconhecia a linha que começa por AC-n, na página com o id do item no nome, e a página do F-040 ao F-046 escreve o id antes do critério (F-041 AC-1). Ele passava sem dizer que não achou critério | O check-evidence.py cobra o critério do item escrito antes dele, em qualquer página, e scripts/testes/test_scripts_do_kit.py cobre o caso. Proposta ao template: o mesmo no check-evidence.py | proposed |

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
