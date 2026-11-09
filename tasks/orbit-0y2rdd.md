---
title: Merge workspace child-Board walks and centralize Board path literals
status: in_progress
type: task
priority: 2
checkpoint:
  by: claude
  at: 2026-11-09T20:04:28.068922Z
  progress: PR opened; fmt, clippy, tests pass
  next: Merge, then orbit done
area: board
claimed_by: claude
claimed_at: 2026-11-09T19:42:26.808755Z
lease_until: 2026-11-09T20:12:26.808755Z
created_at: 2026-11-09T14:13:20.491675Z
updated_at: 2026-11-09T20:04:28.068922Z
---

Architecture review candidate 4, narrowed.

## Problem
`workspace_doctor::local_boards` (~538-571) and `board::workspace_child_boards` (~1411-1450) are near-copies with different traversal (flat sorted vs depth-first). Board layout literals (`.orbit/board`, `board`, `.board`, `<common-dir>/orbit/board`) are scattered across board.rs, workspace_migrate, workspace_doctor, legacy, workspace and others.

## Decisions
- Delete `local_boards`; `workspace_doctor` uses `workspace_child_boards` (reconcile ordering explicitly).
- Move the layout path literals into named constants in `board.rs`.
- Full single discovery module deferred (touches ADR 0006, 0008, 0012).

## Acceptance
- One child-Board walk. Existing discovery/workspace/doctor tests pass.
- Docs: no user-visible change unless doctor output order changes; then update docs.
