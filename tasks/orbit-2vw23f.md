---
title: Fix child-Board consolidation collision preflight and retries
status: todo
type: task
priority: 1
labels:
- bug
area: board
created_at: 2026-11-14T14:37:15.629569Z
updated_at: 2026-11-14T14:37:15.629569Z
---

Preflight every child Board Task collision before publishing imports. Compare imported Tasks after Repository attribution so retry accepts an equivalent previous import. Preserve source Boards and backups, Task IDs, Comments, accepted prefixes, and existing per-file atomic publication. Add CLI regression coverage for late collisions and retries; update relevant docs. Avoid a generic rollback abstraction.