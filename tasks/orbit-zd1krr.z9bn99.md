---
title: Rewrite tracker adapter on canonical vocabulary
status: ready
key: ORBIT-124
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.vm0tp3
parent: orbit-zd1krr
verification: kinetic tests
repository: orbit
source_key: kinetic:vocab
created_at: 2026-11-16T14:58:25.765566Z
updated_at: 2026-11-16T14:58:25.765566Z
---

Goal: Rewrite trackers/orbit.md in Issue, link and status terms and drop the names.hold/non_ready_labels requirement.

Acceptance criteria:
- [ ] adapter operations cover create parent, create child, link, move status, fetch, comment
- [ ] no label-based status hacks remain