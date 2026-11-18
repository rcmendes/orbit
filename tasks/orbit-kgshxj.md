---
title: 'Schedule-hints capability: critical path and touches'
status: in_progress
key: ORBIT-138
type: sub-task
priority: medium
parent: orbit-zd1krr
repository: orbit
assignee:
  name: claude-hints
  kind: agent
lease:
  claimed_at: 2026-11-18T15:29:15.551501Z
  lease_until: 2026-11-18T15:59:15.551501Z
reporter: rodrigomendes
source_key: kinetic:cap-schedule-hints
created_at: 2026-11-18T13:04:38.438927Z
updated_at: 2026-11-18T15:29:15.551501Z
---

Goal: Capability `schedule-hints`: ask the store to order ready tickets by critical path and refuse tickets whose declared `touches` paths overlap a running one (`orbit ready --strategy critical-path,touches`). Hints only: kinetic still owns the frontier and never runs a ticket it considers blocked.

Acceptance criteria:
- [ ] `hints(run_dir, st, ready_ids)` behind the capability; can only reorder or skip ready tickets
- [ ] two running tickets never receive overlapping touches
- [ ] local-fallback test: kinetic's own frontier order unchanged