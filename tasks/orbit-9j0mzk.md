---
title: Skills pass the session's harness to kinetic harness
status: in_progress
key: ORBIT-154
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-qf9ne0
parent: orbit-30pqbg
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-11-19T13:19:31.150323Z
  lease_until: 2026-11-19T13:49:31.150323Z
reporter: rodrigomendes
source_key: kinetic:h2:skills
created_at: 2026-11-19T12:28:55.851547Z
updated_at: 2026-11-19T13:19:31.150323Z
---

Goal: every skill and guide that runs `kinetic harness` says to pass the id from the context line, and to fall back to the bare command when there is none.

Acceptance criteria:
- [ ] all call sites updated (run, start, discover, catalog-setup, catalog-refresh, gates.md, build-loop.md, others found by search)
- [ ] a skill-text test fails when a skill runs `kinetic harness` without the instruction