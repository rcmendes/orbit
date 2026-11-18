---
title: Scheduler strategies (opt-in)
status: done
key: ORBIT-117
type: sub-task
priority: low
links:
- type: blocks
  target: orbit-t2c704.b2rgvq
parent: orbit-t2c704
verification: cargo test
repository: orbit
source_key: platform:scheduler
created_at: 2026-11-16T14:58:25.599995Z
updated_at: 2026-11-17T13:08:01.136515Z
---

Goal: ready strategies: critical-path, touches overlap avoidance, capability claim, WIP limits.

Acceptance criteria:
- [ ] default strategy unchanged
- [ ] strategy chosen by flag or Board config
- [ ] two agents never receive overlapping touches