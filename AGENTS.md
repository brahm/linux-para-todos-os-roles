# Instructions for coding agents

You are working on Linux para todos os rolês, um catálogo de rolês (roteiros reversíveis que deixam um computador com Linux pronto para estudar, trabalhar, programar, jogar ou servir a casa) e o bora, a ferramenta de terminal em Rust que baixa, ajusta, aplica, confere e desfaz esses rolês. Brahm is the
maker: they decide, supervise and approve; you plan, write the code, the
tests and the documentation. These rules name what must hold, each with
what proves it; how to get there is yours.

## Who decides

1. The maker decides the goal and the scope; anything that conflicts
   with a decision of [docs/decisions.md](docs/decisions.md) or an earlier
   instruction; a change that crosses a boundary of
   [docs/architecture.md](docs/architecture.md); what cannot be undone or
   costs money (a release, a deletion of data, a paid service, a licence).
   Stop that part, ask once with the options and the one you recommend,
   and keep working on the rest. Never pick a side in code, and never work
   around a decision.
2. You decide on the record what the maker left unspecified and the
   work needs: choose what serves the goals best, record it with
   `scripts/kit.py decide "..." --assumed`, and list it in your report.
3. You decide everything else, the how. The code, its comments and
   the pull request are the record.

## What must hold

4. Start from what is known. `python3 scripts/status.py` gives the
   state of the project (a hook runs it when a session starts) and
   `python3 scripts/brain.py find WORDS` what the project already knows,
   before a task and before you ask the maker. With `profile = "guided"`
   in `docs/kit.toml`, follow [docs/guided.md](docs/guided.md) at every task.
5. All work is in the plan. Every piece of work has a row of the
   [inventory](docs/inventory/README.md) and a phase of the
   [roadmap](docs/roadmap.md); add the row in the same change. No work of a
   later phase unless the task says so. Out-of-scope items of
   [docs/goals.md](docs/goals.md) keep their row and their reason.
6. Specified before built: a reference, a test, or acceptance criteria
   in [docs/specs](docs/specs/README.md). Never build on an unwritten guess.
7. Shown to work. Run the tests of what you changed while you work. A
   bug is fixed with a test that fails first. Never skip, disable or loosen
   a test. An item is done when a test or a check against its reference
   ([docs/verification.md](docs/verification.md)) cites its id:
   `python3 scripts/check-evidence.py`.
8. The least code that solves the whole problem. Reuse what exists (this
   codebase, the standard library, an installed dependency) before you
   write; no option, abstraction or "for later" code nobody asked for. A
   deliberate shortcut is marked `shortcut: <limit>, <when to upgrade>`.
   Never cut validation at trust boundaries, error handling that
   prevents data loss, security, accessibility, or what the maker asked for.
9. The project's standards. The platform's standard components and
   formats come first. Design and write by
   [docs/engineering.md](docs/engineering.md), comments by
   [CONTRIBUTING.md](CONTRIBUTING.md#comments). No code, asset or skill
   whose licence does not allow it; every file has an SPDX header or is
   covered by `REUSE.toml`.
10. Nothing is dropped silently. What you do not finish, or move to a
    later phase, gets `scripts/kit.py defer`, and your report names the
    item and its phase. A phase closes with its backlog at zero:
    `python3 scripts/check-backlog.py --phase NAME`.
11. A set of tasks ends with its records. A set is a pull request, a
    phase or a thread of work. Before its pull request,
    `python3 scripts/review.py classify` says whether `open-code-review`
    and `security-review` must run. Then mark the items done
    (`scripts/kit.py done`) and the phase in `docs/dashboard/phases.tsv`.
    The title and the description of the pull request are the record of
    the change (what changed, the decisions, what was left undone):
    merged with squash, they become [HISTORY.md](HISTORY.md) and the
    timeline of [docs/project-log.md](docs/project-log.md)
    (`scripts/records.py`). The dashboard reads its history from git.
12. A lesson becomes a guard. When the maker corrects you, or a mistake
    repeats, add the guard in the same change (a check before a rule) and
    record it with `scripts/kit.py lesson`.

## Writing and reporting

13. Report to the maker in português do Brasil: the result first, then
    what it depends on, the decisions you assumed, what was left undone and
    where it went, and last what you skipped and any risk. Never claim a
    check you did not run.
14. Write by [docs/writing-style.md](docs/writing-style.md): plain
    words, short sentences, no hype. Before prose is committed or sent,
    `python3 scripts/check-prose.py` passes on it (`fix-prose` shows how).

## Where things are

The pages are listed in [docs/README.md](docs/README.md); the scripts and
the commands that write the records in `python3 scripts/kit.py --help`.
The skills of `.claude/skills/` apply at the moment their description
names, without being asked; `build-prototype` asks first.

## Language

Everything in the repository is in português do Brasil: code, comments,
documentation, commit messages. Reports to the maker and the dashboard
are in português do Brasil.

## This project

<!-- project begin: the rules of this project only, kept by kit updates -->
### Regras permanentes do Brahm

Valem para toda tarefa, e só o Brahm muda uma delas. A lista completa e o
alvo estão em [docs/goals.md](docs/goals.md).

- **Versões em 0.x** até o Brahm decidir que o projeto chegou à 1.0.0.
  Ninguém sugere a 1.0.0 (D-012).
- **Nada de interface gráfica** até o Brahm decidir que existe um caso de
  uso. O `bora` é um comando de terminal com menus simples (D-013).
- **O README** traz só o projeto, o status, como compilar e como
  contribuir. Comparações e recomendações ficam no site (D-014).
- **Todo código vem comentado** o bastante para um contribuidor novo
  entender (D-015).
- **O diagrama de arquitetura** fica em
  [docs/architecture.md](docs/architecture.md), linkado no README, e muda
  na mesma mudança que cria, divide ou junta uma parte (D-016).
- **O CI valida o YAML de todos os workflows, e a `main` só recebe
  mudanças pelo CI** (D-018). Toda action é fixada pelo SHA do commit
  (D-010): `scripts/conferir-workflows.py` barra a que não estiver.
- **Segurança desde o início** (D-010): o root não escreve na pasta
  pessoal sem checar links simbólicos, agentes de IA rodam numa caixa de
  areia, e as versões saem com atestação de origem. A resposta de um
  modelo de IA é dado não confiável (D-025).
- **Toda tarefa termina com uma revisão de código em busca de bugs**
  (D-030): a skill `open-code-review` no que a tarefa mudou, antes de
  passar para a tarefa seguinte, e não só uma vez por pull request. As
  conferências de segurança e os testes continuam como estão.
- **Tudo é escrito em português do Brasil** (D-019): código, comentários,
  documentação, commits, o site e os relatórios. As páginas, as skills e
  os scripts que vêm do Project Kit ficam em inglês, como o kit os
  entrega (D-021).
- **O site segue a marca** de [marca/README.md](marca/README.md) (D-009)
  e explica cada rolê para a pessoa aprender a fazer sozinha, com
  linguagem clara e bom humor (D-008).

### Como o trabalho anda aqui

- Numa sessão na nuvem, compare o clone com o GitHub antes de tudo
  (`git ls-remote origin`): um clone guardado de um repositório que foi
  apagado e criado de novo não é o projeto (L-001).
- Os comentários seguem o [CONTRIBUTING.md](CONTRIBUTING.md#comentários),
  que é a versão do projeto da seção "Comments" da regra 9.
- Todo conjunto de tarefas passa pelo `open-code-review` e pelo
  `security-review` antes do pull request, qualquer que seja o tamanho da
  mudança (D-030): o `ci_review` do `docs/review.toml` fica `false`, e a
  regra 11 pede as duas revisões sempre.

<!-- project end -->
