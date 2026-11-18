---
title: Change feed, optimistic writes and idempotency in kinetic state
status: in_progress
key: ORBIT-130
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-t2c704.dveg77
- type: blocks
  target: orbit-t2c704.ykfng5
parent: orbit-zd1krr
verification: kinetic tests
repository: orbit
assignee:
  name: kinetic-feed
  kind: agent
lease:
  claimed_at: 2026-11-18T12:02:06.086993Z
  lease_until: 2026-11-18T12:32:06.086993Z
source_key: kinetic:feed
created_at: 2026-11-16T14:58:25.918868Z
updated_at: 2026-11-18T12:02:06.086993Z
---

Goal: Status and board read from the change feed, and every kinetic state write goes through batch with --if-version and an idempotency key.

Acceptance criteria:
- [ ] status uses changes --since
- [ ] a retried write after a crash does not duplicate
- [ ] concurrent writer conflict is retried