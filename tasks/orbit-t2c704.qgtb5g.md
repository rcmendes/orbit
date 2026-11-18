---
title: Project keys ORB-N with immutable internal id
status: done
key: ORBIT-108
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.k32rh2
parent: orbit-t2c704
verification: cargo test
repository: orbit
source_key: platform:keys
created_at: 2026-11-16T14:58:25.357537Z
updated_at: 2026-11-16T19:54:17.370817Z
---

Goal: Human and token-cheap keys allocated under the Board lock; the internal id never changes; collisions on board sync are re-keyed with a recorded alias.

Acceptance criteria:
- [ ] keys allocated sequentially under the lock
- [ ] old key resolves through alias after re-key
- [ ] two diverged clones sync without losing issues