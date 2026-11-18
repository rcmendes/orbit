---
title: Assignee, reporter and lease
status: done
key: ORBIT-106
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.9pjabn
parent: orbit-t2c704
verification: cargo test
repository: orbit
source_key: platform:people
created_at: 2026-11-16T14:58:25.307119Z
updated_at: 2026-11-16T18:07:10.647245Z
---

Goal: Split claim into assignee (human or agent identity) plus optional lease; add reporter and identity kind.

Acceptance criteria:
- [ ] claim sets assignee and lease
- [ ] humans can be assignees without a lease
- [ ] reporter set at creation
- [ ] stale-lease takeover keeps checkpoint handoff