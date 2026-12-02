# Progress dashboard

One page that says where Linux para todos os rolês stands: items done per track and
per phase, what was just done, what comes next, the backlog and the
forecast. `scripts/dashboard.py` generates it from files of this
repository, so nothing on it is typed by hand. The page is in
português do Brasil, the language of the project owner (`language` in
[config.toml](config.toml)).

## Where it is published

| Where | How it is updated |
| --- | --- |
| A file in the repository's site (optional) | `.github/workflows/dashboard.yml` regenerates it from `main` and publishes it with GitHub Pages |
| A hosted page of the owner (optional, for example a claude.ai Artifact) | By the agent that ends a set of tasks, with step 3 below, always at the same address: https://brahm.github.io/linux-para-todos-os-roles/painel/ |

## Update it when a set of tasks ends

A set of tasks is a pull request, a phase or a thread of work. Before its
last commit:

1. Bring the sources up to date (next section).
2. Run `python3 scripts/dashboard.py --record --artifact _site/dashboard.html`.
   `--record` writes today's row in [`history.tsv`](history.tsv), the
   changes of status in `changes.tsv` and the new `snapshot.tsv`; commit
   the three with the rest of the change.
3. If the owner has a hosted page, publish `_site/dashboard.html` to it **at
   the same address**. With a claude.ai Artifact: read the address first,
   then publish the file with `url` set to it. Never publish without the
   address, which would create a second page.

The same moment is when the set of tasks gets its entry in the
[project log](../project-log.md) and its lines in
[HISTORY.md](../../HISTORY.md). The dashboard does not read them, but the
three are kept up to date together.

## The sources, and who changes them

| File | What the page reads | When to change it |
| --- | --- | --- |
| [`config.toml`](config.toml) | Title, target, repository, time zone, language, tracks | When the project starts, or adds a track |
| [`../inventory/*.tsv`](../inventory/README.md) | Scope, status, phase and note of every item | When an item changes status |
| [`../roadmap.md`](../roadmap.md) | The table of phases: id, name, what it delivers, rows, estimate in days | When the plan changes |
| [`phases.tsv`](phases.tsv) | The status of each phase (`not-started`, `in-progress`, `done`), the days it started and ended, and its track (`-` for none) | When a phase starts or ends |
| [`forecast.tsv`](forecast.tsv) | The estimate of the plan: its day and the least, likely and most days | When the roadmap corrects its estimate |
| [`../backlog/deferred.tsv`](../backlog/README.md) | What was left undone, and the phase it moved to | By the rules of the backlog |
| [`../decisions.md`](../decisions.md) | The decisions an agent assumed and the owner has not confirmed, shown as "Decisions waiting for the owner" while there are any | When a decision is assumed, confirmed or replaced |
| [`reviews.tsv`](reviews.tsv) | The code reviews: one row per review, local or of the pull request, with the files reviewed and skipped, the findings by severity and category, what became of them and the behaviour changes | Only by `scripts/review.py record` (`--ci PR` for the automatic review); commit it with the set of tasks |
| [`sessions.tsv`](sessions.tsv) | How the agent worked: one row per Claude Code or Codex session, with agent time, turns, tokens, code reuse and the last test run | Only by the hook that runs `scripts/sessions.py record`; commit it with the set of tasks |
| [`../security/*.tsv`](../security/README.md) | The section "Security" and its card at the top: open findings by severity, those to validate, fixes and the time they took, the coverage of the last audit, the audits with the link to the report of each standard one, and the findings of the pull requests of the last 30 days. Only ids, classes, folders and severities, never how to exploit | By `scripts/security.py` and the security skills |
| `shortcut:` comments in the code | The deliberate shortcuts, their limit and when to revisit them (`python3 scripts/ponytail.py debt`) | When a shortcut is taken or removed |
| [`history.tsv`](history.tsv), [`snapshot.tsv`](snapshot.tsv), [`changes.tsv`](changes.tsv) | One row per recorded day; the status of everything at the last record; what changed between records | Only through `--record` |

The pull requests come from GitHub (`gh api search/issues`) when `repo` is
set and `gh` answers; otherwise the page lists the pull requests of the local git history,
merged with a merge commit or squashed into one commit ("Title (#N)").

## What was just done, and what comes next

"What was just done" lists what changed status in the last three recorded
days: the script compares the files with `snapshot.tsv`, and `--record`
writes the differences in `changes.tsv` with the day. So a set of tasks
shows on the page only if it updated the inventory, `phases.tsv` and the
backlog before `--record` ran. The section also lists the latest pull
requests.

"What comes next" lists the phases in progress and the next one of each
track, in the order of the roadmap. A track only offers its next phase when
every phase without a track before it is done, so a common base comes
first. Each phase shows its items still to do and the backlog items that
come back in it.

## Code review

The section reads `reviews.tsv` for the last 30 days: the number of
reviews (by the agent before the pull request, and by the CI), the
average coverage (files reviewed of the files planned), the critical or
high findings left open in the last review, the share of the findings
the agent settled that were fixed or deferred rather than dismissed as
false positives, and the behaviour changes reported. Then the findings by
severity and what became of them, the findings per week for eight weeks,
the findings by category, and the latest reviews with their verdict. The
CI's reviews reach the file through `scripts/review.py record --ci PR`,
which `close-task-set` runs.

## How the agent worked

The section reads `sessions.tsv` for the last 30 days: sessions, active
days and the streak of days in a row, agent time (the time inside a turn
while the agent works, without pauses over 30 minutes), tokens, code
reuse (of the functions the new code calls or defines, the share that
already existed; shown from three on) and the result of the last test
run, or "no test since the change" when code changed after it. The cost
the same tokens would have at API prices is hidden, because a Pro or Max
plan does not bill it; `show_cost = true` in `config.toml` shows it.
Sessions of other agents are not recorded; their shortcuts still count.

The theme link under the title switches automatic, light and dark, and
the browser remembers the choice. The footer credits the project the
session measures and the ledger of shortcuts come from.

## How an item counts as done

`scope` is `In`, `status` is `Done` and `review` is `-`. `Done` with a
reason in `review` shows as "Done, to review" and does not count.

## How the forecast is worked out

The work is measured in the estimated days of the phases. A phase that is
`done` counts whole; a phase `in-progress` counts by the share of its
inventory rows that are done; the others count nothing. The forecast is
the day the page is generated plus the share still to do of the least,
likely and most days of `forecast.tsv`. With no progress it moves one day
later each day. It is an estimate, not a commitment.

The script stops with a message when the sources disagree: a phase of the
roadmap without a row in `phases.tsv`, a phase in the inventory that the
roadmap does not have, an id used twice, or an unknown status. It warns
when the row count of a phase in the roadmap differs from the inventory.
`--check` runs those checks alone; `scripts/check-all.sh` runs it.

## Changing the page

The words are in `LABELS` at the top of the script (English and Brazilian
Portuguese); add a language by copying a block. The colours are CSS
variables in `CSS`, with a dark variant.

The page has the look of ponytail's board: a side menu of the blocks,
dark by default with a light theme, big numbers in cards with a soft
gradient and a sparkline, area charts and a hex map of the agent's
activity. It keeps the type and the big numbers the kit's dashboard
always had. `scheme` in `config.toml` picks the colours of the accents:
`vivid` (the default, one colour per card) or `neutral` (greys). The
status colours are the same in both, so a state reads the same
everywhere. The maker chooses one, or asks the agent to recommend the one
that fits the project; the agent records the choice as a decision.
