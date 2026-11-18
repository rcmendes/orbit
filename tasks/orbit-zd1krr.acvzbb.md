---
title: Native kinetic workflow and profile
status: in_progress
key: ORBIT-125
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.ymn5ke
parent: orbit-zd1krr
verification: kinetic tests
repository: orbit
assignee:
  name: codex-workflow
  kind: agent
lease:
  claimed_at: 2026-11-18T12:01:47.881567Z
  lease_until: 2026-11-18T12:31:47.881567Z
source_key: kinetic:workflow
created_at: 2026-11-16T14:58:25.793595Z
updated_at: 2026-11-18T12:01:47.881567Z
---

Goal: Ship a kinetic workflow template (todo, running, needs_decision, done_with_concerns, blocked, merged with categories) as an Orbit profile; replace the status/label mapping.

Acceptance criteria:
- [ ] kinetic statuses exist natively in the Board
- [ ] orbit setup kinetic installs the profile
- [ ] doctor validates it