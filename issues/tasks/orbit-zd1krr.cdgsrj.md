---
title: Typed links replace Annotation edges
status: done
key: ORBIT-126
resolution: completed
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.dz42m6
- type: blocks
  target: orbit-zd1krr.z9bn99
parent: orbit-zd1krr
verification: kinetic tests
repository: orbit
source_key: kinetic:links
created_at: 2026-11-16T14:58:25.819309Z
updated_at: 2026-11-18T12:11:21.605120Z
---

Goal: Replace blocked_by edge types, after, ships_with and related stored in the kinetic Annotation and labels with link types and attributes.

Acceptance criteria:
- [ ] snapshot, merge and release edges are link attributes
- [ ] after and ships-with are non-blocking link types
- [ ] kinetic Annotation no longer carries edges