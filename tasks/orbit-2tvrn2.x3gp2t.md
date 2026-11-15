---
title: Append-only checkpoint history with files_touched and commit
status: done
type: task
priority: 2
parent: orbit-2tvrn2
created_at: 2026-11-15T13:28:19.129977Z
updated_at: 2026-11-15T13:45:42.978372Z
source_key: agent-opt:checkpoint-history
verification: cargo test; two checkpoints then checkpoint list
---

Goal: a successor sees the full handoff trail, not only the latest note.

Scope: keep prior checkpoints; `orbit checkpoint list <id>`; optional `--files`; when run in a task worktree, auto-fill files_touched (git diff --stat) and commit (HEAD). Latest checkpoint stays the one in show/ready.

Acceptance criteria:
- [ ] checkpoint no longer discards earlier entries
- [ ] checkpoint list returns entries oldest first in --json
- [ ] in a worktree, files_touched and commit are auto-filled
- [ ] export and show remain backward compatible (latest checkpoint field unchanged)