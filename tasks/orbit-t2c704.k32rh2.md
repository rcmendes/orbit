---
title: Issue types and configurable hierarchy
status: todo
type: task
priority: 1
depends_on:
- orbit-t2c704.v6cyff
parent: orbit-t2c704
verification: cargo test
repo: orbit
source_key: platform:types
created_at: 2026-11-16T14:58:25.201794Z
updated_at: 2026-11-16T14:58:25.201794Z
---

Goal: Replace the structural task/subtask split with issue types (epic, story, task, bug, sub-task) and a configurable hierarchy (epic > issue > sub-task); parent becomes an ordinary field.

Acceptance criteria:
- [ ] types and hierarchy configured per Board
- [ ] parent allowed only where the hierarchy permits
- [ ] per-type required fields supported
- [ ] a run can nest issues under an existing issue