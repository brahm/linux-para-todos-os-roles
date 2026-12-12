---
name: defer-work
description: Use whenever something you were asked to do is not finished, is skipped, or moves to a later phase. Records it in docs/backlog/deferred.tsv and makes sure the owner is told which item moved to which phase.
---

# Record work left undone

Nothing is dropped silently. Each time a piece of the task is not done, or
is moved to a later phase:

1. **Record it**: `python3 scripts/kit.py defer "<what was not done>"
   --reason "<why, honestly: no time, blocked on X, needs a decision>"
   --to <phase or end-of-phase> --rows <inventory ids>`. It takes the
   next free `B-nnn`, writes the row of `docs/backlog/deferred.tsv` and
   runs `scripts/check-backlog.py`; fix what that reports.
2. **Mark the code only with the row.** A `TODO` left in the code cites
   it, `TODO(B-nnn)`; a bare `TODO` fails the check.
3. **Update the inventory row** if its status or phase changed.
4. **Tell the owner** in the report, explicitly, in a line of its own:
   "Left undone: <item> (B-nnn), moved to phase <phase>, because <reason>."
   Do this for every row, even small ones. Never bury it in a summary.

When you later finish a backlog row, set `status` to `done` and
`closed_by` to the commit or pull request, and remove every
`TODO(B-nnn)` of that row in the same change: a note about finished work
sends the next agent after it. A row is `dropped` only by a
decision of the owner, named in `closed_by`. Rows are never deleted.
