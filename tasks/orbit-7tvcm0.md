---
title: 'Board view: drag refusals name the lane, not the stored Status'
status: in_progress
key: ORBIT-209
type: task
priority: low
component: board
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-12-09T22:14:14.703181Z
  lease_until: 2026-12-09T22:44:14.703181Z
reporter: rodrigomendes
created_at: 2026-12-09T21:06:49.910091Z
updated_at: 2026-12-09T22:14:14.703181Z
---

Since ORBIT-207 the Board view lanes are Backlog and Pending, but drag refusals still name the stored Status. For example, dropping an In progress card on Backlog says "No transition goes from In progress to Todo." The person dropped onto a lane called Backlog, so the message should name that lane.

## Acceptance criteria

- [ ] When a refusal comes from a drag onto a lane (`plan_column`), it names the lane's display name ("Backlog", "Pending", …), not the Status.
- [ ] Refusals from the per-Status Move menu (`plan_move`) still name the Status, because the person picked a Status there.
- [ ] Planner tests cover both, including the case `plan_column_prefers_a_meaningful_refusal` now exercises.
