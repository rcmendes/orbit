---
title: Readiness lint and ready --require-brief
status: in_progress
type: task
priority: 1
depends_on:
- orbit-2tvrn2.5yztht
parent: orbit-2tvrn2
verification: cargo test
claimed_by: codex-agent-opt-brief
claimed_at: 2026-11-15T14:03:45.543800Z
lease_until: 2026-11-15T14:33:45.543800Z
source_key: agent-opt:readiness-lint
created_at: 2026-11-15T13:28:19.141678Z
updated_at: 2026-11-15T14:03:45.543800Z
---

Goal: agents do not start from vague tickets.

Scope: `orbit doctor` and `prime` flag ready tasks with an empty body, no acceptance, or no verification; add optional `size` (S/M/L) and flag L as too large; `ready --require-brief` skips tasks failing the lint.

Acceptance criteria:
- [ ] doctor reports each failing check by task id and code
- [ ] ready --require-brief excludes failing tasks, including with --claim
- [ ] size accepted by add/update; L tasks reported by prime
- [ ] default ready behavior is unchanged