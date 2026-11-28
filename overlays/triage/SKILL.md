---
name: orbit-triage
description: "Orbit overlay for the stock triage skill: gather input with the triage_context tool and write the result with triage_review/triage_apply, keeping the stock quiz and agent brief. Follow the stock skill except for the steps listed here."
---

<!-- BEGIN ORBIT INTEGRATION (managed by orbit setup) -->
# orbit-triage (overlay)

Follow the stock `triage` skill unchanged, except for two swaps: where it reads the
issue, load Orbit's context; where it writes the outcome, go through Orbit's
review and apply. The state machine, the verification, the grilling quiz, the
agent brief and `.out-of-scope/` entries all stay with the stock skill. Never edit
the stock skill.

## Read step: `triage_context`

Load the Issue's current metadata, allowed components, canonical labels and
project guidance with the `triage_context` tool (CLI: `orbit triage context <id> --json`).
Use it as the input to the stock gather-context step, alongside the codebase.

## Write steps: `triage_review`, then `triage_apply`

Where the stock skill sets labels or other tracker metadata, draft a proposal
instead (JSON: `rationale`, `component`, `verification`, `labels_add`,
`labels_remove`, or only `uncertainty` when evidence is insufficient):

1. `triage_review` previews the field-by-field diff and writes nothing.
2. After the user agrees to the diff, `triage_apply` with approve (CLI:
   `orbit triage apply <id> --proposal-file p.json --approve`) writes the Orbit Board.

Labels are canonical only: state `needs-triage`, `needs-info`, `ready-for-agent`,
`ready-for-human`, `wontfix`; category `bug`, `enhancement`. At most one of each
role may remain. Writing is Orbit-only; publish to a Remote Tracker with an
explicit `orbit remote sync`.

## Boundary with `orbit triage`

`orbit triage` (and these tools) is the metadata step only: it sets `component`,
Issue-level `verification` and canonical labels. It does not gather context,
verify a claim, grill, write the agent brief, or create `.out-of-scope/` files,
and it cannot change title, body or status. Those remain the stock skill's work:
post the agent brief as an Issue comment (`orbit comment add <id>`) and write
`.out-of-scope/` files yourself.
<!-- END ORBIT INTEGRATION -->
