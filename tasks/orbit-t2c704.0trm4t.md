---
title: Hooks and derived index (opt-in, only if measured)
status: in_progress
type: task
priority: 3
depends_on:
- orbit-t2c704.zc6pr7
parent: orbit-t2c704
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-17T13:08:03.895222Z
lease_until: 2026-11-17T13:38:03.895222Z
source_key: platform:hooks
created_at: 2026-11-16T14:58:25.624922Z
updated_at: 2026-11-17T13:08:03.895222Z
---

Goal: Local command hooks on events and a rebuildable search index, built only if a benchmark on a large Board shows the plain scan is too slow.

Acceptance criteria:
- [ ] benchmark documented before building
- [ ] index rebuilds from files and git
- [ ] hooks never block a write