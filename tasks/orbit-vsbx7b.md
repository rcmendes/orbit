---
title: orbit claim --worktree creates the Task's worktree in its Repository
status: in_progress
type: task
priority: 2
checkpoint:
  by: devin
  at: 2026-11-13T17:19:06.299278Z
  progress: Claimed ticket; created integration/orbit-vsbx7b from main and isolated ticket/orbit-vsbx7b worktree. Implementation running with TDD.
  next: Merge implementation, review integration branch, verify and close ticket.
claimed_by: devin
claimed_at: 2026-11-13T17:18:44.275445Z
lease_until: 2026-11-13T17:56:05.097456Z
created_at: 2026-11-12T01:49:00.689105Z
updated_at: 2026-11-13T17:26:05.097456Z
---

Follow-up to orbit-fwq1tt. Now that a Task knows its Repository, a claim option creates git worktree .worktrees/<id> on ticket/<id> in that Repository, replacing the manual AGENTS.md routine.
