---
title: 'Git-aware done: verify branch, record commit, draft comment from checkpoints'
status: done
key: ORBIT-89
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-2tvrn2.x3gp2t
parent: orbit-2tvrn2
verification: cargo test; integration test with a temp repo
source_key: agent-opt:git-aware-done
created_at: 2026-11-15T13:28:19.163615Z
updated_at: 2026-11-15T13:54:30.875426Z
---

Goal: closing a task is tied to real work in git.

Scope: `done` in a ticket worktree checks ticket/<id> has commits and the worktree is clean (warn by default, `--strict` to fail); records head commit SHA on the task; `--comment-from-checkpoints` drafts the note from checkpoint history.

Non-goals: auto-merging.

Acceptance criteria:
- [ ] dirty worktree warns, fails with --strict
- [ ] done records commit in show --json
- [ ] --comment-from-checkpoints composes the comment; explicit --comment wins
- [ ] behavior outside worktrees is unchanged