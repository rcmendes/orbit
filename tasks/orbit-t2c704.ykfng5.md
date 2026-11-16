---
title: Changelog and event feed with cursor
status: in_progress
type: task
priority: 2
depends_on:
- orbit-t2c704.dveg77
parent: orbit-t2c704
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-16T21:12:44.018633Z
lease_until: 2026-11-16T21:42:44.018633Z
source_key: platform:feed
created_at: 2026-11-16T14:58:25.547861Z
updated_at: 2026-11-16T21:12:44.018633Z
---

Goal: Named events (issue.transitioned and similar) derived from the Board's git history with a monotonic cursor; orbit changes --since and orbit history.

Acceptance criteria:
- [ ] changes --since returns only newer events
- [ ] events carry actor and trace id
- [ ] history shows per-issue timeline