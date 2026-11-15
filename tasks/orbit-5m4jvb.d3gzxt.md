---
title: 5. done --force, cancel --force and reopen across nested SubTasks
status: in_progress
type: task
priority: 1
depends_on:
- orbit-5m4jvb.fda64b
- orbit-5m4jvb.b87ez6
parent: orbit-5m4jvb
repo: orbit
claimed_by: devin
claimed_at: 2026-11-15T21:02:38.325918Z
lease_until: 2026-11-15T21:32:38.325918Z
source_key: nested-subtasks:t5
created_at: 2026-11-15T20:40:55.596806Z
updated_at: 2026-11-15T21:02:38.325918Z
---

finish cancels every open descendant; reopen walks every ancestor and returns a list; delete gets a test only.

See Task 5 in ~/workspace/lab/kinetic/docs/plan/orbit-nested-subtasks-plan.md. Work in a worktree branched from feat/batch-annotations.