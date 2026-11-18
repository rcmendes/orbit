---
title: Rewrite tracker adapter on canonical vocabulary
status: in_progress
key: ORBIT-124
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.vm0tp3
parent: orbit-zd1krr
verification: kinetic tests
repository: orbit
assignee:
  name: codex-vocabulary
  kind: agent
lease:
  claimed_at: 2026-11-18T12:01:36.748561Z
  lease_until: 2026-11-18T12:31:36.748561Z
source_key: kinetic:vocab
created_at: 2026-11-16T14:58:25.765566Z
updated_at: 2026-11-18T12:01:36.748561Z
---

Goal: Rewrite trackers/orbit.md in Issue, link and status terms and drop the names.hold/non_ready_labels requirement.

Acceptance criteria:
- [ ] adapter operations cover create parent, create child, link, move status, fetch, comment
- [ ] no label-based status hacks remain