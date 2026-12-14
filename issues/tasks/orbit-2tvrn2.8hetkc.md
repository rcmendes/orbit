---
title: Readiness lint and ready --require-brief
status: cancelled
key: ORBIT-87
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-2tvrn2.5yztht
parent: orbit-2tvrn2
verification: cargo test
source_key: agent-opt:readiness-lint
created_at: 2026-11-15T13:28:19.141678Z
updated_at: 2026-11-16T16:28:42.604921Z
---

Goal: agents do not start from vague tickets.

Scope: `orbit doctor` and `prime` flag ready tasks with an empty body, no acceptance, or no verification; add optional `size` (S/M/L) and flag L as too large; `ready --require-brief` skips tasks failing the lint.

Acceptance criteria:
- [ ] doctor reports each failing check by task id and code
- [ ] ready --require-brief excludes failing tasks, including with --claim
- [ ] size accepted by add/update; L tasks reported by prime
- [ ] default ready behavior is unchanged