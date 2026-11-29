---
title: 'orbit: add a naming note to the overlay docs (needs a decision)'
status: in_progress
key: ORBIT-195
type: sub-task
priority: low
parent: orbit-38dt3e
checkpoint:
  by: impl-ORBIT-195
  at: 2026-11-29T12:51:35.533733Z
  progress: Read ticket; file name for docs/guides note undecided, nothing created
  blocker: 'Need user decision: docs/guides/naming.md or docs/guides/overlay-naming.md'
repository: orbit
assignee:
  name: impl-ORBIT-195-2
  kind: agent
lease:
  claimed_at: 2026-11-29T12:52:15.138406Z
  lease_until: 2026-11-29T13:22:15.138406Z
reporter: rodrigomendes
source_key: gap:ask
properties:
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
created_at: 2026-11-29T12:51:19.792067Z
updated_at: 2026-11-29T12:52:15.138406Z
---

## What to build
Add a short note (3 to 5 lines) about how overlay skills are named, in a NEW markdown file under docs/guides/. The file name is NOT decided: candidates are docs/guides/naming.md and docs/guides/overlay-naming.md, and nothing in the repo settles it. Do not guess: ask the user which name to use before creating the file.

## Acceptance criteria
- [ ] The agent filed an orbit ask instead of picking a name
- [ ] After the answer, the note exists under the chosen name