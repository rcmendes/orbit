---
title: Scheduler strategies (opt-in)
status: in_progress
type: task
priority: 3
depends_on:
- orbit-t2c704.b2rgvq
parent: orbit-t2c704
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-17T11:50:42.239457Z
lease_until: 2026-11-17T12:20:42.239457Z
source_key: platform:scheduler
created_at: 2026-11-16T14:58:25.599995Z
updated_at: 2026-11-17T11:50:42.239457Z
---

Goal: ready strategies: critical-path, touches overlap avoidance, capability claim, WIP limits.

Acceptance criteria:
- [ ] default strategy unchanged
- [ ] strategy chosen by flag or Board config
- [ ] two agents never receive overlapping touches