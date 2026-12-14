---
title: Nested SubTasks behind board.max_subtask_depth
status: done
key: ORBIT-91
type: epic
priority: high
repository: orbit
created_at: 2026-11-15T20:40:16.753827Z
updated_at: 2026-11-15T21:29:28.868276Z
---

Let a Board opt in to SubTasks that own SubTasks (three levels), like Jira and Linear, without changing Boards that do not opt in.

Setting: board.max_subtask_depth, integer 1 to 4, default 1 (today's rule), omitted from config.toml when 1.

Plan (8 tasks): ADR 0021 and glossary; the Board setting; depth and hierarchical ID grammar; enforce depth instead of one level; done --force, cancel --force and reopen over a chain; tree, list and ready --parent; batch; remote sync check, compatibility tests and text.

Full plan: ~/workspace/lab/kinetic/docs/plan/orbit-nested-subtasks-plan.md. Build on feat/batch-annotations (main has no src/ops.rs).