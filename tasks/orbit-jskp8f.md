---
title: 'human-question capability: ask, answer, open questions'
status: in_progress
key: ORBIT-147
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-7569bx
parent: orbit-4mrqnt
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-11-18T21:13:40.512249Z
  lease_until: 2026-11-18T22:36:43.739423Z
reporter: rodrigomendes
source_key: kinetic:r2:question
created_at: 2026-11-18T19:06:19.319044Z
updated_at: 2026-11-18T22:06:43.739423Z
---

Goal: Questions parked on a person go through ask/answer/open_questions. Local implements them in state.json with the same needs_decision state machine; Orbit maps to ask, answer and the needs_decision status.

Acceptance criteria:
- [ ] spec-gate waits and NEEDS_HUMAN tickets use it
- [ ] answer returns the ticket to its previous holder
- [ ] contract section; local behavior unchanged