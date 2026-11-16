---
title: 'Hierarchy: slices as epics, tickets as issues, nest under existing issues'
status: todo
type: task
priority: 2
depends_on:
- orbit-t2c704.k32rh2
- orbit-zd1krr.z9bn99
parent: orbit-zd1krr
verification: kinetic tests
repo: orbit
source_key: kinetic:hierarchy
created_at: 2026-11-16T14:58:25.844724Z
updated_at: 2026-11-16T14:58:25.844724Z
---

Goal: Use the configurable hierarchy so a run can nest under an existing issue instead of filing a separate family linked by related.

Acceptance criteria:
- [ ] run on an existing issue nests slices beneath it
- [ ] its status is still never moved by kinetic