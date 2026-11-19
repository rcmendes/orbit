---
title: kinetic doctor --all for every installed harness
status: in_progress
key: ORBIT-155
type: sub-task
priority: medium
parent: orbit-30pqbg
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-11-19T14:39:02.045936Z
  lease_until: 2026-11-19T15:09:02.045936Z
reporter: rodrigomendes
source_key: kinetic:h2:doctorall
created_at: 2026-11-19T12:28:55.871569Z
updated_at: 2026-11-19T14:39:02.166464Z
---

Goal: doctor runs its checks for every harness that has an install manifest and reports each, instead of only the default.

Acceptance criteria:
- [ ] --all lists one result per manifest
- [ ] default behaviour unchanged