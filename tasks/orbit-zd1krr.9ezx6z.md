---
title: Per-role identities, assignee and leases
status: ready
key: ORBIT-128
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-t2c704.1dbg2d
parent: orbit-zd1krr
verification: kinetic tests
repository: orbit
source_key: kinetic:identity
created_at: 2026-11-16T14:58:25.870176Z
updated_at: 2026-11-16T14:58:25.870176Z
---

Goal: Use distinct --by identities per implementer and reviewer, assignee plus lease instead of claim, and heartbeats through the existing PostToolUse hooks.

Acceptance criteria:
- [ ] implementer and reviewers have separate identities
- [ ] lease heartbeat verified under a long ticket