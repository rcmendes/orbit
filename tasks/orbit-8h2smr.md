---
title: Route Board persistence through mutation with a typed commit-failure flag
status: in_progress
type: task
priority: 1
checkpoint:
  by: claude
  at: 2026-11-09T14:29:18.296275Z
  progress: Implemented and opened PR https://github.com/rcmendes/orbit/pull/5; fmt, clippy and tests pass
  next: Merge PR 5, then orbit done and start orbit-xmrnsq
area: board
claimed_by: claude
claimed_at: 2026-11-09T14:24:24.730514Z
lease_until: 2026-11-09T14:54:24.730514Z
created_at: 2026-11-09T14:13:20.153902Z
updated_at: 2026-11-09T14:29:18.296275Z
---

Architecture review candidate 2 (deepen `mutation`).

## Problem
- `with_board_access` (`src/commands/mod.rs:209-213`) decides whether Auto-push runs by checking `warning.contains("COMMIT_FAILED")`. If the warning prefix changes, Auto-push silently runs again after a failed commit.
- `issue_catalog.rs` renders and atomically writes Task files itself at 578, 821, 988, 1087 and 1209, bypassing `mutation::write_task` and `create_task`.

## Decisions
- `Board::commit` records a failure in a `Cell<bool>`, read through `board.commit_failed()`. `with_board_access` uses this instead of searching the warning text.
- The `COMMIT_FAILED: …` text in `meta.warnings` stays unchanged (SPEC.md:576 contract).
- The five `issue_catalog` writes go through `mutation::write_task` and `mutation::create_task` (the import path keeps its no-replace semantics for new files).
- `migrate.rs` and `workspace_migrate.rs` are out of scope: they render into staging, not the live Board.
- Auto-push change detection keeps its before/after file-content snapshot.

## Acceptance
- No `contains("COMMIT_FAILED")` in control flow.
- No `render_task` or `write_atomic` on `task_path` outside `mutation` (except the migration staging).
- One in-file unit test: a failed commit sets `commit_failed()` (tempfile + git init, as `git.rs` tests do).
- Existing COMMIT_FAILED tests (tests/github.rs:2393, 2889; tests/triage.rs:698) still pass.
- Docs: no user-visible change; say so when closing.
