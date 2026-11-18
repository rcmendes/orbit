---
title: orbit claim --worktree creates the Task's worktree in its Repository
status: done
key: ORBIT-60
type: task
priority: medium
checkpoint:
  by: devin
  at: 2026-11-13T17:19:06.299278Z
  progress: Claimed ticket; created integration/orbit-vsbx7b from main and isolated ticket/orbit-vsbx7b worktree. Implementation running with TDD.
  next: Merge implementation, review integration branch, verify and close ticket.
created_at: 2026-11-12T01:49:00.689105Z
updated_at: 2026-11-13T17:30:29.658088Z
---

Follow-up to orbit-fwq1tt. Now that a Task knows its Repository, a claim option creates git worktree .worktrees/<id> on ticket/<id> in that Repository, replacing the manual AGENTS.md routine.
