---
title: Issue types and configurable hierarchy
status: done
key: ORBIT-102
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.v6cyff
parent: orbit-t2c704
verification: cargo test
repository: orbit
source_key: platform:types
created_at: 2026-11-16T14:58:25.201794Z
updated_at: 2026-11-16T19:21:19.328555Z
---

Goal: remove the one-level parent limit. Replace the structural task/subtask split with issue types (epic, story, task, bug, sub-task) and a configurable hierarchy (default epic > issue > sub-task, max depth configurable). `parent` becomes an ordinary field; the dot-in-ID rule ("one level only") and the NESTED_SUBTASK / epic-on-SubTask INVALID_TYPE checks are deleted, not relaxed.

Acceptance criteria:
- [ ] types and hierarchy (allowed parent types, max depth) configured per Board
- [ ] parent allowed only where the hierarchy permits; cycles in parent rejected
- [ ] a parent is ready/closable only when all descendants are resolved (recursive), with a test for 3 levels
- [ ] ID no longer encodes the parent (pairs with the project keys task)
- [ ] per-type required fields supported
- [ ] a kinetic run can nest issues under an existing issue
- [ ] orbit tree and list --parent render arbitrary depth
