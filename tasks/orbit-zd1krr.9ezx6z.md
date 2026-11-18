---
title: Per-role identities, assignee and leases
status: in_progress
key: ORBIT-128
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-t2c704.1dbg2d
parent: orbit-zd1krr
verification: kinetic tests
repository: orbit
assignee:
  name: kinetic-identity
  kind: agent
lease:
  claimed_at: 2026-11-18T12:06:05.271107Z
  lease_until: 2026-11-18T12:36:05.271107Z
source_key: kinetic:identity
created_at: 2026-11-16T14:58:25.870176Z
updated_at: 2026-11-18T12:06:05.271107Z
---

Goal: Use distinct --by identities per implementer and reviewer, assignee plus lease instead of claim, and heartbeats through the existing PostToolUse hooks.

Acceptance criteria:
- [ ] implementer and reviewers have separate identities
- [ ] lease heartbeat verified under a long ticket