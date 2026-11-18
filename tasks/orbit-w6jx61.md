---
title: Declare touched paths on tickets so Orbit's touches strategy can avoid overlap
status: in_progress
key: ORBIT-139
type: sub-task
priority: low
parent: orbit-zd1krr
repository: orbit
assignee:
  name: kinetic-touches
  kind: agent
lease:
  claimed_at: 2026-11-18T16:46:59.090512Z
  lease_until: 2026-11-18T17:16:59.090512Z
reporter: rodrigomendes
created_at: 2026-11-18T15:36:47.822241Z
updated_at: 2026-11-18T16:46:59.090512Z
---

Goal: Let decompose record the file paths a ticket expects to modify, write them as the Orbit `touches` Property ({"paths": [...]}), and add `touches` to the schedule-hints strategy list, so two running tickets never receive overlapping paths.

Why separate: the schedule-hints task (orbit-kgshxj) only reorders by critical path, because kinetic tickets carry no file paths today.

Acceptance criteria:
- [ ] a ticket may carry `touches` (list of paths), set by decompose and by set-ticket
- [ ] the Orbit store writes the `touches` Property on publish and on change
- [ ] hints use `critical-path,touches`; a ticket whose paths overlap a running ticket's sorts after the safe ones
- [ ] the local store and tickets without paths behave exactly as before
