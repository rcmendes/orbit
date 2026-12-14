---
title: 'ADR 0025: Orbit is an issue tracker; agent workflow lives in the tools that use it'
status: done
key: ORBIT-228
resolution: completed
type: task
priority: medium
labels:
- enhancement
- ready-for-agent
parent: orbit-dvxyqv
component: docs
repository: orbit
reporter: claude
source_key: orbit:tracker-only:adr
created_at: 2026-12-11T18:27:14.290962Z
updated_at: 2026-12-11T18:33:07.688469Z
resolved_at: 2026-12-11T18:33:07.688469Z
---

## What to build

Record the decision in `docs/adr/0025-orbit-is-an-issue-tracker.md` (same format as ADRs 0001-0024) and update `GLOSSARY.md`.

The ADR covers: removing the overlays and the built-in `mattpocock` profile, the neutral tracker guide as the only mattpocock integration, triage roles as labels on the standard workflow, and the one-way dependency (tools depend on Orbit and detect features through `orbit capabilities --json`; Orbit never names a consumer). Alternatives considered: keep overlays; keep the profile opt-in. Consequence: Boards that already applied the profile keep its workflow in their config.toml and are converted by hand.

## Acceptance criteria

- [ ] `docs/adr/0025-orbit-is-an-issue-tracker.md` exists with context, decision, alternatives and consequences.
- [ ] The **Overlay** entry is removed from `GLOSSARY.md`, and no other glossary entry refers to overlays.
- [ ] The **Profile** entry describes a generic mechanism with no built-in plugin profiles.
- [ ] Earlier ADRs that mention overlays or the built-in profile (for example 0023) are left as written; the new ADR states that it supersedes those parts.