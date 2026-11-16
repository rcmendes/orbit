---
title: Components, repository, properties, external id
status: in_progress
type: task
priority: 2
depends_on:
- orbit-t2c704.v6cyff
parent: orbit-t2c704
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-16T16:31:11.653265Z
lease_until: 2026-11-16T17:01:11.653265Z
source_key: platform:fields
created_at: 2026-11-16T14:58:25.333371Z
updated_at: 2026-11-16T16:31:11.653265Z
---

Goal: Promote area and repo labels to component and repository fields; rename annotations to namespaced properties; add external_id.

Acceptance criteria:
- [ ] component and repository first-class and filterable
- [ ] properties namespaced by owner
- [ ] external_id unique per Board