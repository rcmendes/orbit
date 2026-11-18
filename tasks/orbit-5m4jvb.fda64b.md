---
title: 3. Depth and hierarchical ID grammar for nested SubTasks
status: done
key: ORBIT-94
type: sub-task
priority: high
parent: orbit-5m4jvb
repository: orbit
source_key: nested-subtasks:t3
created_at: 2026-11-15T20:40:55.555270Z
updated_at: 2026-11-15T20:56:35.702449Z
---

Generalize is_valid_id and parent_id_from_id to any number of segments; add Graph::depth, ancestors, descendants; test a three-segment file and slug migrate.

See Task 3 in ~/workspace/lab/kinetic/docs/plan/orbit-nested-subtasks-plan.md. Work in a worktree branched from feat/batch-annotations.