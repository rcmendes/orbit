---
title: Changelog and event feed with cursor
status: done
type: task
priority: 2
depends_on:
- orbit-t2c704.dveg77
parent: orbit-t2c704
verification: cargo test
repo: orbit
source_key: platform:feed
created_at: 2026-11-16T14:58:25.547861Z
updated_at: 2026-11-16T23:32:22.786163Z
---

Goal: Named events (issue.transitioned and similar) derived from the Board's git history with a monotonic cursor; orbit changes --since and orbit history.

Acceptance criteria:
- [ ] changes --since returns only newer events
- [ ] events carry actor and trace id
- [ ] history shows per-issue timeline