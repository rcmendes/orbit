---
title: Priority from the critical path
status: done
key: ORBIT-146
resolution: completed
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-7569bx
parent: orbit-4mrqnt
repository: orbit
reporter: rodrigomendes
source_key: kinetic:r2:priority
created_at: 2026-11-18T19:06:19.296837Z
updated_at: 2026-11-18T22:06:43.618825Z
---

Goal: Core computes ticket priority (0 highest to 3) from the dependency graph as a pure function; local stores and shows it in kinetic status; Orbit maps it to named priorities.

Acceptance criteria:
- [ ] pure function with tests in graph.py
- [ ] Orbit tickets carry mapped priorities; orbit ready order matches
- [ ] local status shows the rank; frontier order unchanged