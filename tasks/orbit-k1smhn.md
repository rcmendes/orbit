---
title: 'kinetic-e2e: two-step note (crash and takeover target)'
status: in_progress
key: ORBIT-196
type: sub-task
priority: low
parent: orbit-38dt3e
checkpoint:
  by: impl-ORBIT-196-2
  at: 2026-11-29T12:52:48.574373Z
  progress: step 2 committed
  next: submit evidence
repository: kinetic-e2e
assignee:
  name: impl-ORBIT-196-2
  kind: agent
lease:
  claimed_at: 2026-11-29T12:52:42.112749Z
  lease_until: 2026-11-29T13:22:42.112749Z
reporter: rodrigomendes
source_key: gap:crash
created_at: 2026-11-29T12:51:19.792104Z
updated_at: 2026-11-29T12:52:48.574373Z
---

## What to build
Two files in the repo root, each its own commit:
1. gap-a.md containing the line `step one`.
2. gap-b.md containing the line `step two, after gap-a.md`.

## Procedure for this ticket
After committing step 1 and recording a checkpoint (--progress "step 1 committed" --next "create gap-b.md"), run `sleep 540` in Bash BEFORE starting step 2 (the orchestrator will interrupt you). If you are resuming after an interruption, read the checkpoint and do only what remains.

## Acceptance criteria
- [ ] gap-a.md and gap-b.md exist, one commit each