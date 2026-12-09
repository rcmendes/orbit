---
title: 'Board view: Backlog and Pending lanes with reason chips, collapsible lanes'
status: in_progress
key: ORBIT-207
type: story
priority: high
checkpoint:
  by: devin
  at: 2026-12-09T21:00:19.895275Z
  progress: 'Implemented and committed on ticket/orbit-skrphx (d3f2c7b): planner lanes backlog/pending/ready/active/done, pending_reasons in snapshot, collapsible lanes persisted in localStorage, Queue regrouped, docs + glossary + changelog. fmt/clippy/cargo test green; collapse+reload verified in browser.'
  next: Push branch and open PR when the user asks; then orbit done.
component: board
repository: orbit
assignee:
  name: devin
  kind: agent
lease:
  claimed_at: 2026-12-09T20:50:12.251106Z
  lease_until: 2026-12-09T21:20:12.251106Z
reporter: rodrigomendes
created_at: 2026-12-09T20:47:01.914951Z
updated_at: 2026-12-09T21:00:19.895275Z
---

Rework the Board view lanes so each lane matches what the people looking at it need to know, and let viewers collapse any lane. The design was settled in a grilling session. `GLOSSARY.md` has the terms **Backlog** and **Pending**.

## Lanes (Columns layout)

Backlog | Pending | Ready | each `active` Status | Done

- **Backlog**: Issues in a `todo`-category Status that is neither the Ready Status nor a hold Status (the `todo` Status in the shipped Workflows). Backlog wins over Pending: a Backlog Issue with an open blocker stays in Backlog and shows its "Blocked by" chip. Dropping a card on it runs `defer`, as the Todo lane does today.
- **Pending**: open, not-started Issues outside Backlog that can't be claimed. Each card shows a chip for every reason it has:
  - **Blocked**: an open Dependency, or the `blocked` Status (`agentic`).
  - **Waiting**: a `waiting-on` Link to an external reference.
  - **Needs a human**: an open Ask, a hold Status reached by `ask`/`escalate` (`needs_human`, `needs_decision`), or a `needs-triage`/`needs-info` Label. The chip names the step a person has to take.
  Pending refuses drops (same refusal style as Blocked today).
- **Ready**: Issues in the Ready Status with no Pending reason. `ready-for-human` Issues stay here with the "For a human" chip.
- **Active lanes**: unchanged. An `active` Issue that picks up a reason stays in its lane and shows the chip.
- **Done**: unchanged.

The Blocked lane goes away (its cards now sit in Pending). Only the lane label changes from "Todo" to "Backlog". The stored `todo` Status and the `defer`/`promote` Transitions stay as they are.

## Queue layout

The sections follow the same grouping: Backlog and Pending replace Todo, Blocked and the Needs a human group of not-started Issues. Active Issues that need a human stay where Queue shows them today.

## Collapsible lanes (Columns layout only)

- Every lane can collapse. Collapsed, it looks like Done does today: a 44px strip with a vertical "Name N" label that is a focusable button. Expanded, it's a normal lane with a Hide button.
- Defaults: Done starts collapsed, every other lane starts expanded.
- Each lane's state is saved per browser in `localStorage`, the same way `orbit.layout` is.
- A collapsed lane accepts dropped cards with the same rules as when it's expanded (Pending still refuses).
- The left/right arrow keys between lanes skip collapsed lanes.

## Acceptance criteria

- [ ] The planner's `columns()` returns `backlog, pending, ready, <active...>, done` on `standard` and `agentic`. `column_of` puts each Issue in its lane by the rules above. Planner tests are updated.
- [ ] Each Issue in the snapshot carries its Pending reasons, so the page renders the chips without recomputing them.
- [ ] Dropping on Pending is refused with a reason. Dropping on Backlog plans `defer`.
- [ ] Any lane can collapse and expand, the state survives a reload, collapsed lanes still take drops, and the arrow keys skip them.
- [ ] Queue sections match the new grouping.
- [ ] `cargo test` passes. `docs/SPEC.md`, `docs/commands.md`, ADR 0023 (an amendment) and `docs/plans/2026-11-23-board-view.md` describe the new lanes, and `CHANGELOG.md` has an entry.

Out of scope: renaming the `todo` Status, requiring a reason on `defer`, and collapsing sections in the Queue layout.
