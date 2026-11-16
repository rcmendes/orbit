---
title: Named priorities
status: done
type: task
priority: 2
depends_on:
- orbit-t2c704.v6cyff
parent: orbit-t2c704
verification: cargo test
repo: orbit
source_key: platform:priority
created_at: 2026-11-16T14:58:25.257383Z
updated_at: 2026-11-16T16:41:55.272434Z
---

Goal: Replace 0-3 with named, ordered, configurable priorities (highest, high, medium, low).

Acceptance criteria:
- [ ] priority stored and sorted by ordinal
- [ ] names configurable per Board