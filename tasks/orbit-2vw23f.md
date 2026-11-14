---
title: Fix child-Board consolidation collision preflight and retries
status: in_progress
type: task
priority: 1
labels:
- bug
checkpoint:
  by: codex
  at: 2026-11-14T15:25:06.714068Z
  progress: Implemented and pushed 7a2da87; PR https://github.com/rcmendes/orbit/pull/26. All 635 tests, fmt, clippy, diff checks pass. Independent review found no important issues. Docs/help reviewed and updated; version0.10.15. Worktree retained pending review.
  next: Review PR26 and CI; merge when approved, then close Task and remove worktree.
area: board
claimed_by: codex
claimed_at: 2026-11-14T14:37:33.728065Z
lease_until: 2026-11-14T15:55:15.064346Z
created_at: 2026-11-14T14:37:15.629569Z
updated_at: 2026-11-14T15:25:15.064346Z
---

Preflight every child Board Task collision before publishing imports. Compare imported Tasks after Repository attribution so retry accepts an equivalent previous import. Preserve source Boards and backups, Task IDs, Comments, accepted prefixes, and existing per-file atomic publication. Add CLI regression coverage for late collisions and retries; update relevant docs. Avoid a generic rollback abstraction.