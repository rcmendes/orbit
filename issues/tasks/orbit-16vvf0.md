---
title: kinetic doctor --all for every installed harness
status: done
key: ORBIT-155
resolution: completed
type: sub-task
priority: medium
parent: orbit-30pqbg
repository: orbit
reporter: rodrigomendes
source_key: kinetic:h2:doctorall
created_at: 2026-11-19T12:28:55.871569Z
updated_at: 2026-11-19T15:18:48.530040Z
---

Goal: doctor runs its checks for every harness that has an install manifest and reports each, instead of only the default.

Acceptance criteria:
- [ ] --all lists one result per manifest
- [ ] default behaviour unchanged