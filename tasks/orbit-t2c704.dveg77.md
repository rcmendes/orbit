---
title: Optimistic concurrency and idempotency keys
status: done
key: ORBIT-112
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.e5pyzj
parent: orbit-t2c704
verification: cargo test
repository: orbit
source_key: platform:concurrency
created_at: 2026-11-16T14:58:25.460851Z
updated_at: 2026-11-16T21:12:27.175046Z
---

Goal: Every mutation accepts --if-version; writes accept an idempotency key; batch keeps all-or-none.

Acceptance criteria:
- [ ] stale version returns a retryable conflict error
- [ ] repeating a call with the same idempotency key returns the first result