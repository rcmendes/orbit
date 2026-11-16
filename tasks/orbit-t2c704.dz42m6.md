---
title: Typed issue links with inward/outward names and external targets
status: in_progress
type: task
priority: 1
depends_on:
- orbit-t2c704.v6cyff
parent: orbit-t2c704
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-16T16:28:19.664401Z
lease_until: 2026-11-16T16:58:19.664401Z
source_key: platform:links
created_at: 2026-11-16T14:58:25.282682Z
updated_at: 2026-11-16T16:28:19.664401Z
---

Goal: Replace depends_on and waiting_on with link types (blocks, relates to, duplicates, discovered from, plus custom) carrying a blocking flag and attributes; links may target an external reference.

Acceptance criteria:
- [ ] blocking links drive readiness; others do not
- [ ] cycles rejected only for blocking types
- [ ] link attributes stored and returned
- [ ] external blocker expressed as an external link