---
title: Decide whether defer should require a reason
status: done
key: ORBIT-210
resolution: completed
type: task
priority: low
labels:
- ready-for-human
component: board
repository: orbit
reporter: rodrigomendes
created_at: 2026-12-09T21:06:50.023314Z
updated_at: 2026-12-09T22:13:36.129533Z
resolved_at: 2026-12-09T22:13:36.129533Z
---

Open design question left over from the ORBIT-207 lane design. Today `defer` (`ready → todo`, the Backlog) takes no reason. Nothing records why an Issue was parked or what would make it ready again. `ask` and `escalate` already carry context.

We decided not to require a reason for now and to look again if Backlog Issues pile up with no explanation.

## To decide

- Should a reason be required, optional (stored as a Comment or Property), or left out?
- If stored, should the Board view show it on Backlog cards?
- Does this belong in the shipped Workflows, or in a Board policy rule?
