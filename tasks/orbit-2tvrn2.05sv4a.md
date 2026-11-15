---
title: Area-aware ready for parallel agents
status: in_progress
type: task
priority: 2
parent: orbit-2tvrn2
verification: cargo test; two claims in different areas
claimed_by: codex-agent-opt-area
claimed_at: 2026-11-15T13:57:45.822236Z
lease_until: 2026-11-15T14:27:45.822236Z
source_key: agent-opt:area-partition
created_at: 2026-11-15T13:28:19.152472Z
updated_at: 2026-11-15T13:57:45.822236Z
---

Goal: parallel agents do not collide on the same area.

Scope: `ready --area <a>` and `--avoid-area <a>` (repeatable); `ready --json` and `prime` show areas currently held by live claims.

Acceptance criteria:
- [ ] --area and --avoid-area filter, combine with AND, and apply to --claim
- [ ] prime lists areas held by live claims
- [ ] doc example for an orchestrator partitioning work