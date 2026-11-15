---
title: 4. Enforce Max SubTask Depth instead of one level
status: done
type: task
priority: 1
depends_on:
- orbit-5m4jvb.s10bye
- orbit-5m4jvb.fda64b
parent: orbit-5m4jvb
repo: orbit
source_key: nested-subtasks:t4
created_at: 2026-11-15T20:40:55.576454Z
updated_at: 2026-11-15T21:02:38.182865Z
---

Replace the one-level checks in ops::add and graph validate with depth(parent)+1 > setting; keep NESTED_SUBTASK, INVALID_ARGUMENT and the text 'one level' on default Boards.

See Task 4 in ~/workspace/lab/kinetic/docs/plan/orbit-nested-subtasks-plan.md. Work in a worktree branched from feat/batch-annotations.