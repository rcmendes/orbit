---
title: Optimistic concurrency and idempotency keys
status: in_progress
type: task
priority: 1
depends_on:
- orbit-t2c704.e5pyzj
parent: orbit-t2c704
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-16T20:35:43.927895Z
lease_until: 2026-11-16T21:05:43.927895Z
source_key: platform:concurrency
created_at: 2026-11-16T14:58:25.460851Z
updated_at: 2026-11-16T20:35:43.927895Z
---

Goal: Every mutation accepts --if-version; writes accept an idempotency key; batch keeps all-or-none.

Acceptance criteria:
- [ ] stale version returns a retryable conflict error
- [ ] repeating a call with the same idempotency key returns the first result