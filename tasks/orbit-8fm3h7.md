---
title: 'Placement: expose repo and slice as native filterable fields'
status: done
key: ORBIT-145
resolution: completed
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-7569bx
parent: orbit-4mrqnt
repository: orbit
reporter: rodrigomendes
source_key: kinetic:r2:placement
created_at: 2026-11-18T19:06:19.275249Z
updated_at: 2026-11-18T22:06:43.388861Z
---

Goal: Orbit store sets the repository and component fields on every Issue from kinetic's repo and slice. Core keeps repo as a ticket field and never reads the Orbit fields.

Acceptance criteria:
- [ ] orbit list filtered by repository shows a run's tickets
- [ ] local and other stores unchanged
- [ ] contract section for placement