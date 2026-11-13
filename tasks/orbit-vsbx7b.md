---
title: orbit claim --worktree creates the Task's worktree in its Repository
status: in_progress
type: task
priority: 2
claimed_by: devin
claimed_at: 2026-11-13T17:18:44.275445Z
lease_until: 2026-11-13T17:48:44.275445Z
created_at: 2026-11-12T01:49:00.689105Z
updated_at: 2026-11-13T17:18:44.275445Z
---

Follow-up to orbit-fwq1tt. Now that a Task knows its Repository, a claim option creates git worktree .worktrees/<id> on ticket/<id> in that Repository, replacing the manual AGENTS.md routine.
