---
title: 'Policy engine: conditions, validators, post-functions'
status: done
key: ORBIT-113
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-t2c704.dveg77
parent: orbit-t2c704
verification: cargo test
repository: orbit
source_key: platform:policy
created_at: 2026-11-16T14:58:25.485249Z
updated_at: 2026-11-16T21:48:44.848566Z
---

Goal: Declarative rules at transitions, enforced in ops.rs so CLI, MCP and batch share them: required fields, evidence, WIP limit, max attempts, readiness lint on Backlog to Ready.

Acceptance criteria:
- [ ] rules scoped by type, label or profile
- [ ] violations return actionable errors
- [ ] readiness lint replaces the current ready brief check