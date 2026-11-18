---
title: Priority from the critical path
status: in_progress
key: ORBIT-146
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
  claimed_at: 2026-11-18T20:51:31.393788Z
  lease_until: 2026-11-18T21:21:31.393788Z
reporter: rodrigomendes
source_key: kinetic:r2:priority
created_at: 2026-11-18T19:06:19.296837Z
updated_at: 2026-11-18T20:51:31.548248Z
---

Goal: Core computes ticket priority (0 highest to 3) from the dependency graph as a pure function; local stores and shows it in kinetic status; Orbit maps it to named priorities.

Acceptance criteria:
- [ ] pure function with tests in graph.py
- [ ] Orbit tickets carry mapped priorities; orbit ready order matches
- [ ] local status shows the rank; frontier order unchanged