---
title: Project keys ORB-N with immutable internal id
status: in_progress
type: task
priority: 1
depends_on:
- orbit-t2c704.k32rh2
parent: orbit-t2c704
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-16T19:21:30.140483Z
lease_until: 2026-11-16T19:51:30.140483Z
source_key: platform:keys
created_at: 2026-11-16T14:58:25.357537Z
updated_at: 2026-11-16T19:21:30.140483Z
---

Goal: Human and token-cheap keys allocated under the Board lock; the internal id never changes; collisions on board sync are re-keyed with a recorded alias.

Acceptance criteria:
- [ ] keys allocated sequentially under the lock
- [ ] old key resolves through alias after re-key
- [ ] two diverged clones sync without losing issues