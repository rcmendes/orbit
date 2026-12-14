---
title: 5. done --force, cancel --force and reopen across nested SubTasks
status: done
key: ORBIT-96
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-5m4jvb.fda64b
- type: blocks
  target: orbit-5m4jvb.b87ez6
parent: orbit-5m4jvb
repository: orbit
source_key: nested-subtasks:t5
created_at: 2026-11-15T20:40:55.596806Z
updated_at: 2026-11-15T21:12:36.388441Z
---

finish cancels every open descendant; reopen walks every ancestor and returns a list; delete gets a test only.

See Task 5 in ~/workspace/lab/kinetic/docs/plan/orbit-nested-subtasks-plan.md. Work in a worktree branched from feat/batch-annotations.