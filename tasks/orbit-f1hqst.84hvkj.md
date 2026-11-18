---
title: Add Workspace-root initialization and Board discovery
status: done
key: ORBIT-22
type: sub-task
priority: high
labels:
- enhancement
- ready-for-agent
parent: orbit-f1hqst
checkpoint:
  by: rodrigomendes
  at: 2026-10-28T23:00:39.033041Z
  progress: Created integration/workspace-issue-catalog; TDD implementation running in worktree workspace-init.
  next: Review and merge init ticket, then advance ready frontier.
component: board
created_at: 2026-10-28T22:47:09.472535Z
updated_at: 2026-10-28T23:09:56.434183Z
---

## Goal

Let a user initialize and use Orbit from a non-Git Workspace folder while keeping the actual Board storage internal.

## Acceptance criteria

- `orbit init <workspace-root>` creates the Workspace's internal `.orbit/board` Board layout; `.orbit/cache` is reserved for the separate rebuildable catalog cache.
- The Workspace root—not `.orbit/board`—is the user-facing path for `--dir` and `ORBIT_DIR`.
- Commands invoked at the Workspace root or inside a discovered child Git repository resolve the same Board, including across the child repository's Git boundary.
- Child repositories inside the Workspace need no per-repository `orbit link`; repositories outside it can still be explicitly linked.
- An existing child-repository Board or conflicting `.orbit` layout is reported; initialization never silently shadows or discards it.
- Update the Workspace/Board vocabulary and record the new path contract; retain compatibility or a clear migration diagnostic for existing Board layouts.
- Tests cover initialization at a non-Git root, resolution from each nested-repo level, explicit path overrides, and ambiguous/local Board conflicts.

## Verification

- `cargo test --test discovery`
- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
