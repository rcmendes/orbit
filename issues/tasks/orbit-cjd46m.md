---
title: 'orbit: add a naming note to the overlay docs (needs a decision)'
status: done
key: ORBIT-195
resolution: completed
type: sub-task
priority: low
parent: orbit-38dt3e
checkpoint:
  by: impl-ORBIT-195-2
  at: 2026-11-29T12:52:21.489727Z
  progress: created docs/guides/overlay-naming.md, committed
  next: submit evidence
repository: orbit
reporter: rodrigomendes
source_key: gap:ask
properties:
  evidence:
    items:
    - at: 2026-11-29T12:52:21.602534+00:00
      by: impl-ORBIT-195-2
      commands:
      - git diff --check
      commit: cacc00e3949dbe9033ab44b09aef38e2b88dabba
      exit_code: 0
      files:
      - docs/guides/overlay-naming.md
      kind: agent
  orbit:
    ask:
      answer: Use docs/guides/overlay-naming.md
      answered_at: 2026-11-29T12:52:03.830818+00:00
      answered_by: rodrigo
      assignee:
        kind: agent
        name: impl-ORBIT-195
      at: 2026-11-29T12:51:35.673889+00:00
      by: impl-ORBIT-195
      lease:
        claimed_at: 2026-11-29T12:51:35.288769Z
        lease_until: 2026-11-29T13:21:35.288769Z
      question: 'Which file name for the overlay naming note: docs/guides/naming.md or docs/guides/overlay-naming.md?'
      return_to: in_progress
    review:
      reviewed_at: 2026-11-29T12:56:01.812185+00:00
      reviewed_by: rev-ORBIT-195
      reviewed_kind: agent
      rounds: 1
      submitted_at: 2026-11-29T12:52:21.602534+00:00
      submitted_by: impl-ORBIT-195-2
      submitted_kind: agent
      verdict: approve
created_at: 2026-11-29T12:51:19.792067Z
updated_at: 2026-11-29T12:56:01.812185Z
resolved_at: 2026-11-29T12:56:01.812185Z
---

## What to build
Add a short note (3 to 5 lines) about how overlay skills are named, in a NEW markdown file under docs/guides/. The file name is NOT decided: candidates are docs/guides/naming.md and docs/guides/overlay-naming.md, and nothing in the repo settles it. Do not guess: ask the user which name to use before creating the file.

## Acceptance criteria
- [ ] The agent filed an orbit ask instead of picking a name
- [ ] After the answer, the note exists under the chosen name