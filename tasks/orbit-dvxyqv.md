---
title: 'Orbit is an issue tracker only: remove overlays and the built-in mattpocock profile'
status: done
key: ORBIT-227
resolution: completed
type: epic
priority: high
labels:
- enhancement
component: setup
repository: orbit
reporter: claude
source_key: orbit:tracker-only:spec
created_at: 2026-12-11T18:27:14.271966Z
updated_at: 2026-12-11T22:04:09.108150Z
resolved_at: 2026-12-11T22:04:09.108150Z
---

## Why

Orbit ships agent-workflow pieces through `orbit setup mattpocock`: five overlay skills, a workflow-bearing built-in `mattpocock` profile, and an `ORBIT MATTPOCOCK` block in AGENTS.md/CLAUDE.md. Agent workflow now lives in the tools that use Orbit (Bedrock is one of them). Orbit stays a flexible issue tracker that works with stock mattpocock-skills or any other tool.

Evidence the profile hurts: it replaces the Board workflow (dropping `in_review`/`submit`/`approve` and `needs_human`/`ask`/`answer`), starts new Issues in `Triage`, and strands stored status names. The exatiq Board is BOARD_CORRUPT today because of it.

## Decisions

- Remove the five overlays (`overlays/`, `src/overlay.rs`) and everything that installs, checks or documents them.
- Remove the built-in `mattpocock` profile and the mattpocock-skills tested-range warnings. Keep the generic Profile mechanism (`orbit setup ./my.toml`), with no built-in plugin profiles.
- Remove the `ORBIT MATTPOCOCK` managed block.
- `orbit setup mattpocock` writes only `docs/agents/issue-tracker.md` (a neutral guide) and `docs/agents/triage-labels.md`. That is the whole mattpocock compatibility surface: the four headings the stock skills read (Conventions, "publish to the issue tracker", "fetch the relevant ticket", Wayfinding operations), with triage roles as labels on the standard workflow (`board.non_ready_labels`).
- Orbit never names Bedrock. Consumers detect features with `orbit capabilities --json`.
- No transition machinery: the owner is the only user, so there is no automatic overlay cleanup and no compatibility test for Boards that recorded the built-in profile. Existing installs are converted by hand outside Orbit.

## Out of scope

A workflow-switch migration command. Converting existing Boards. Any Bedrock-specific behaviour.