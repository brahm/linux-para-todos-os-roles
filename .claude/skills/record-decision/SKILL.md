---
name: record-decision
description: Use when the project owner takes, changes, confirms or replaces a decision, when a task conflicts with an existing decision, or when you settle something the owner left unspecified. Records it in docs/decisions.md and the project log with its reason and consequences, and never takes a decision that belongs to the owner.
---

# Record a decision

Rule 3 of AGENTS.md says who decides. The goal, the scope, a conflict with
a decision, a boundary of the architecture and what cannot be undone or
costs money belong to the owner. What the owner left unspecified and the
work needs, you settle and record as assumed.

## When a task conflicts with a decision

Stop the conflicting part and ask the owner, in one message: the decision
by id, what the task asks, why the two conflict, and the options with the
one you recommend. Keep working on what does not conflict. Do not resolve
it in code, and do not interpret your way around it.

## When you settle what the owner left open

Record it with `python3 scripts/kit.py decide "<the decision>" --assumed`,
write the reason for your choice in the project log (step 2 below), and
list it in your report. Do not record the how of the code: a choice needs
a row when the owner could reasonably have wanted something else and
would notice the difference.

## When the owner decides

1. **Record it**: `python3 scripts/kit.py decide "<the decision, in one or
   two sentences>"`, with `--replaces D-nnn` when it replaces one. It
   takes the next free `D-nnn`, dates it, and moves a replaced decision to
   "Replaced", never erased. When the owner confirms an assumed decision,
   change its status in `docs/decisions.md` to `Current`.
2. **`docs/project-log.md`**, section "Decisions, with their reasons and
   consequences": a short entry with **Decision**, **Why** (the owner's
   words where they exist), **What followed** (the work it causes or rules
   out) and **Consequences** (cost, rework, risk). If it replaced another,
   add a paragraph to "What changed direction, and what it cost".
3. **Ripple**: update `docs/goals.md`, `docs/roadmap.md`,
   `docs/engineering.md`, the specifications, inventory rows and backlog
   rows that the decision changes; a dropped backlog row gets `closed_by`
   = the decision id.
4. **A change of scope gets its price.** When the decision adds a row to
   the inventory, takes one out or swaps one, record it once the rows are
   changed: `python3 scripts/dashboard.py --scope "what changed and why"
   --decision D-nnn --days N`, where N is the working days it adds to the
   plan, negative when it saves them. The dashboard shows it to the owner
   as a line of the scope ledger; `scripts/check-all.sh` fails without it.
5. **Report**: name the decision id and every page you changed.
