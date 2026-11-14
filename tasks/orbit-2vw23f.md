---
title: Fix child-Board consolidation collision preflight and retries
status: in_progress
type: task
priority: 1
labels:
- bug
checkpoint:
  by: codex
  at: 2026-11-14T14:47:41.086899Z
  progress: CLI regressions now cover late collision preflight and retry attribution; discovery31 and fmt/clippy pass. Full suite rerunning from worktree target; review pending.
  next: Complete full suite/review, commit docs and fix, push branch and open PR.
area: board
claimed_by: codex
claimed_at: 2026-11-14T14:37:33.728065Z
lease_until: 2026-11-14T15:07:33.728065Z
created_at: 2026-11-14T14:37:15.629569Z
updated_at: 2026-11-14T14:47:41.086899Z
---

Preflight every child Board Task collision before publishing imports. Compare imported Tasks after Repository attribution so retry accepts an equivalent previous import. Preserve source Boards and backups, Task IDs, Comments, accepted prefixes, and existing per-file atomic publication. Add CLI regression coverage for late collisions and retries; update relevant docs. Avoid a generic rollback abstraction.