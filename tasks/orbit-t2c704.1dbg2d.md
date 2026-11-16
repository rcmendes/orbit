---
title: Assignee, reporter and lease
status: in_progress
type: task
priority: 1
depends_on:
- orbit-t2c704.9pjabn
parent: orbit-t2c704
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-16T17:39:13.599675Z
lease_until: 2026-11-16T18:09:13.599675Z
source_key: platform:people
created_at: 2026-11-16T14:58:25.307119Z
updated_at: 2026-11-16T17:39:13.599675Z
---

Goal: Split claim into assignee (human or agent identity) plus optional lease; add reporter and identity kind.

Acceptance criteria:
- [ ] claim sets assignee and lease
- [ ] humans can be assignees without a lease
- [ ] reporter set at creation
- [ ] stale-lease takeover keeps checkpoint handoff