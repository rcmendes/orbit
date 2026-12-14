---
title: Area-aware ready for parallel agents
status: done
key: ORBIT-88
type: sub-task
priority: medium
parent: orbit-2tvrn2
verification: cargo test; two claims in different areas
source_key: agent-opt:area-partition
created_at: 2026-11-15T13:28:19.152472Z
updated_at: 2026-11-15T14:03:04.938700Z
---

Goal: parallel agents do not collide on the same area.

Scope: `ready --area <a>` and `--avoid-area <a>` (repeatable); `ready --json` and `prime` show areas currently held by live claims.

Acceptance criteria:
- [ ] --area and --avoid-area filter, combine with AND, and apply to --claim
- [ ] prime lists areas held by live claims
- [ ] doc example for an orchestrator partitioning work