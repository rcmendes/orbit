---
title: Stop Board discovery from re-attaching orbit worktrees
status: in_progress
type: task
priority: 1
labels:
- bug
parent: orbit-x9w5m9
checkpoint:
  by: devin
  at: 2026-11-13T17:06:25.574092Z
  progress: Committed read-only discovery, single-pass Board access, orphan migration hint, regression tests and docs in 35a9805. Full cargo test passed; final post-merge rerun underway.
  next: Merge ticket/orbit-x9w5m9.q3ygha into integration/board-host-module; retain doctor --fix as explicit legacy restoration before migrate.
area: board
verification: cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
claimed_by: devin
claimed_at: 2026-11-13T17:02:09.405379Z
lease_until: 2026-11-13T17:34:30.970677Z
created_at: 2026-11-13T15:16:47.748546Z
updated_at: 2026-11-13T17:06:25.574092Z
---

`Board::discover` (src/board.rs ~535-575) calls `doctor::reattach_orphans`, which runs `git worktree add <code-repo> ... orbit`. That rebuilds the worktree storage layout ADR 0019 retired; `BoardAccess::open` then rejects it with `BOARD_NOT_MIGRATED`. Discovery also mutates disk on read commands, and `doctor` <-> `board` form a call cycle.

Acceptance criteria:
- `Board::discover` performs no filesystem or Git writes.
- Orphan `orbit` worktree records are reported by `doctor` (`ORPHAN_WORKTREE`) with a hint to run `orbit migrate`; repair, if kept, lives only in `doctor --fix` or `orbit migrate`.
- `BoardAccess::open` runs discovery once (the second `Board::discovery` call only existed to refresh the trace after repair).
- Tests cover: a read command on a repo with an orphan record writes nothing; doctor reports it.
- Docs (ARCHITECTURE.md, SPEC.md, ADR 0012 history notes if needed) no longer promise auto re-attach.
