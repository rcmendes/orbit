---
title: 'Placement: expose repo and slice as native filterable fields'
status: in_progress
key: ORBIT-145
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
  claimed_at: 2026-11-18T20:41:20.596030Z
  lease_until: 2026-11-18T21:11:20.596030Z
reporter: rodrigomendes
source_key: kinetic:r2:placement
created_at: 2026-11-18T19:06:19.275249Z
updated_at: 2026-11-18T20:41:20.737248Z
---

Goal: Orbit store sets the repository and component fields on every Issue from kinetic's repo and slice. Core keeps repo as a ticket field and never reads the Orbit fields.

Acceptance criteria:
- [ ] orbit list filtered by repository shows a run's tickets
- [ ] local and other stores unchanged
- [ ] contract section for placement