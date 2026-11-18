---
title: 'human-question capability: ask, answer, open questions'
status: done
key: ORBIT-147
resolution: completed
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-7569bx
parent: orbit-4mrqnt
repository: orbit
reporter: rodrigomendes
source_key: kinetic:r2:question
created_at: 2026-11-18T19:06:19.319044Z
updated_at: 2026-11-18T22:06:43.854011Z
---

Goal: Questions parked on a person go through ask/answer/open_questions. Local implements them in state.json with the same needs_decision state machine; Orbit maps to ask, answer and the needs_decision status.

Acceptance criteria:
- [ ] spec-gate waits and NEEDS_HUMAN tickets use it
- [ ] answer returns the ticket to its previous holder
- [ ] contract section; local behavior unchanged