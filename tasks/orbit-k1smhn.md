---
title: 'kinetic-e2e: two-step note (crash and takeover target)'
status: done
key: ORBIT-196
resolution: completed
type: sub-task
priority: low
parent: orbit-38dt3e
checkpoint:
  by: impl-ORBIT-196-2
  at: 2026-11-29T12:52:48.574373Z
  progress: step 2 committed
  next: submit evidence
repository: kinetic-e2e
reporter: rodrigomendes
source_key: gap:crash
properties:
  evidence:
    items:
    - at: 2026-11-29T12:52:51.279626+00:00
      by: impl-ORBIT-196-2
      commands:
      - git diff --check
      commit: e27fbc19327b87b83e85a11aa473f7940163b66d
      exit_code: 0
      files:
      - gap-a.md
      - gap-b.md
      kind: agent
  orbit:
    review:
      reviewed_at: 2026-11-29T12:56:01.951599+00:00
      reviewed_by: rev-ORBIT-196
      reviewed_kind: agent
      rounds: 1
      submitted_at: 2026-11-29T12:52:51.279626+00:00
      submitted_by: impl-ORBIT-196-2
      submitted_kind: agent
      verdict: approve
created_at: 2026-11-29T12:51:19.792104Z
updated_at: 2026-11-29T12:56:01.951599Z
resolved_at: 2026-11-29T12:56:01.951599Z
---

## What to build
Two files in the repo root, each its own commit:
1. gap-a.md containing the line `step one`.
2. gap-b.md containing the line `step two, after gap-a.md`.

## Procedure for this ticket
After committing step 1 and recording a checkpoint (--progress "step 1 committed" --next "create gap-b.md"), run `sleep 540` in Bash BEFORE starting step 2 (the orchestrator will interrupt you). If you are resuming after an interruption, read the checkpoint and do only what remains.

## Acceptance criteria
- [ ] gap-a.md and gap-b.md exist, one commit each