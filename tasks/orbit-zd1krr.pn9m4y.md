---
title: 'Hierarchy: spec as epic, slices as tasks, tickets as sub-tasks'
status: in_progress
key: ORBIT-127
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-t2c704.k32rh2
- type: blocks
  target: orbit-zd1krr.z9bn99
parent: orbit-zd1krr
verification: kinetic tests
repository: orbit
assignee:
  name: kinetic-hierarchy
  kind: agent
lease:
  claimed_at: 2026-11-18T12:05:11.558512Z
  lease_until: 2026-11-18T12:40:51.295928Z
source_key: kinetic:hierarchy
created_at: 2026-11-16T14:58:25.844724Z
updated_at: 2026-11-18T12:10:51.295928Z
---

Goal: Map kinetic's spec, slice and ticket onto the configurable hierarchy: spec = epic (top level only), slice = task under it, ticket = sub-task under the slice. A run started on an existing user issue does not nest under it (epic is top-level only); kinetic links its own spec to it with a non-blocking link and never claims, moves or closes it.

Acceptance criteria:
- [ ] spec, slice and ticket are three levels under the default hierarchy
- [ ] a run on an existing issue links to it and never changes its status
