---
title: Rewrite tracker adapter on canonical vocabulary
status: done
key: ORBIT-124
resolution: completed
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.vm0tp3
parent: orbit-zd1krr
checkpoint:
  by: codex-vocabulary
  at: 2026-11-18T12:03:04.922767Z
  progress: 'Adapter vocabulary/defaults implemented in kinetic commit 46456eb on ticket/orbit-zd1krr.z9bn99; tracker/skill/vocabulary tests: 55 run, 1 skipped, passing.'
  next: Merge into integration after native store changes remove hold consumers; close when integrated.
verification: kinetic tests
repository: orbit
source_key: kinetic:vocab
created_at: 2026-11-16T14:58:25.765566Z
updated_at: 2026-11-18T12:03:29.126483Z
---

Goal: Rewrite trackers/orbit.md in Issue, link and status terms and drop the names.hold/non_ready_labels requirement.

Acceptance criteria:
- [ ] adapter operations cover create parent, create child, link, move status, fetch, comment
- [ ] no label-based status hacks remain