---
title: Query, search, fields, pagination, digest
status: in_progress
type: task
priority: 2
depends_on:
- orbit-t2c704.ykfng5
parent: orbit-t2c704
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-16T23:32:25.879866Z
lease_until: 2026-11-17T00:02:25.879866Z
source_key: platform:query
created_at: 2026-11-16T14:58:25.574881Z
updated_at: 2026-11-16T23:32:25.879866Z
---

Goal: Qualifier search (status:, assignee:, label:), JSON filters, --fields, cursor pagination, prime --max-tokens, per-issue digest and epic rollup.

Acceptance criteria:
- [ ] search returns snippets
- [ ] pagination is stable under writes
- [ ] prime respects the token budget
- [ ] rollup shows done/blocked counts