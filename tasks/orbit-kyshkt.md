---
title: 'orbit setup mattpocock: generate upstream tracker-doc headings and guard against foreign workflow profiles'
status: in_progress
key: ORBIT-165
type: task
priority: medium
links:
- type: blocks
  target: orbit-2mr6ck
parent: orbit-fy5zkh
component: setup
verification: cargo test --test setup && cargo test --test profiles
repository: orbit
assignee:
  name: devin
  kind: agent
lease:
  claimed_at: 2026-11-25T21:01:42.197789Z
  lease_until: 2026-11-25T21:31:42.197789Z
reporter: rodrigomendes
created_at: 2026-11-25T20:17:47.937140Z
updated_at: 2026-11-25T21:01:42.197789Z
---

## Problem

`mattpocock_section()` in `src/setup.rs` writes a single `## Orbit` block of bullets to `docs/agents/issue-tracker.md`. The upstream skills look up tracker sections by heading:
- `wayfinder` reads "Wayfinding operations".
- `to-spec` and `to-tickets` read "When a skill says publish to the issue tracker".
- `implement` and `code-review` read "When a skill says fetch the relevant ticket".
- `implement-spec` needs to know how the tracker closes work.

A fresh `orbit setup mattpocock` produces none of these, so the skills fall back to guessing. This repo's hand-written `docs/agents/issue-tracker.md` already has the right content.

The generator also renders from the built-in `mattpocock` profile, not from the Board's actual workflow. On a Board that runs the `kinetic` profile, it documents `orbit transition <ID> ready-for-agent` and a `Triage` initial status, and neither exists there.

## Change

- Generate these sections, using this repo's `docs/agents/issue-tracker.md` as the source of the content:
  - `## Conventions`: create, read, list, sub-issue (`--parent`), **Blocking** (`orbit depend`), **Count open blockers**, comment, and **Close** (`orbit done --comment`, so the explanation lands with the close).
  - `## When a skill says "publish to the issue tracker"`
  - `## When a skill says "fetch the relevant ticket"`
  - `## Wayfinding operations`: Map, Child ticket, Blocking, Frontier query (`orbit ready --parent <map>`), Claim, Resolve.
  - One explicit line: work closes through `orbit done`, not through PRs.
- Keep everything inside the managed marker block. Files with no marker are still skipped, but setup now prints a warning naming the missing headings.
- `triage-labels.md`: use upstream's column names, `Label in mattpocock/skills | Label in our tracker`, with the Orbit mechanism in the second column.
- Guard: when the Board's workflow is already set by a different profile (for example `kinetic`), `orbit setup mattpocock` fails with a clear error and a `Next:` action instead of writing docs that do not match the Board.

## Acceptance criteria

- [ ] On a fresh Board, `orbit setup mattpocock` writes an `issue-tracker.md` that contains every heading listed above.
- [ ] A test asserts the presence of every upstream-relied heading, so an upstream rename breaks one test rather than silently breaking the skills.
- [ ] `triage-labels.md` uses the upstream column names.
- [ ] On a Board with the `kinetic` profile applied, `orbit setup mattpocock` exits non-zero with an error naming the conflicting profile, and writes nothing.
- [ ] A hand-written file with no marker is left untouched, and setup warns about it.
- [ ] `docs/commands.md`, `README.md` and the setup `--help` text describe the new output and the guard.
