---
title: Change feed, optimistic writes and idempotency in kinetic state
status: todo
type: task
priority: 2
depends_on:
- orbit-t2c704.dveg77
- orbit-t2c704.ykfng5
parent: orbit-zd1krr
verification: kinetic tests
repo: orbit
source_key: kinetic:feed
created_at: 2026-11-16T14:58:25.918868Z
updated_at: 2026-11-16T14:58:25.918868Z
---

Goal: Status and board read from the change feed, and every kinetic state write goes through batch with --if-version and an idempotency key.

Acceptance criteria:
- [ ] status uses changes --since
- [ ] a retried write after a crash does not duplicate
- [ ] concurrent writer conflict is retried