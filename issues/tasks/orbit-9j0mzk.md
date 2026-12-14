---
title: Skills pass the session's harness to kinetic harness
status: done
key: ORBIT-154
resolution: completed
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-qf9ne0
parent: orbit-30pqbg
repository: orbit
reporter: rodrigomendes
source_key: kinetic:h2:skills
created_at: 2026-11-19T12:28:55.851547Z
updated_at: 2026-11-19T14:39:01.902107Z
---

Goal: every skill and guide that runs `kinetic harness` says to pass the id from the context line, and to fall back to the bare command when there is none.

Acceptance criteria:
- [ ] all call sites updated (run, start, discover, catalog-setup, catalog-refresh, gates.md, build-loop.md, others found by search)
- [ ] a skill-text test fails when a skill runs `kinetic harness` without the instruction