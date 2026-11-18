---
title: Components, repository, properties, external id
status: done
key: ORBIT-107
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-t2c704.v6cyff
parent: orbit-t2c704
verification: cargo test
repository: orbit
source_key: platform:fields
created_at: 2026-11-16T14:58:25.333371Z
updated_at: 2026-11-16T17:35:20.326757Z
---

Goal: Promote area and repo labels to component and repository fields; rename annotations to namespaced properties; add external_id.

Acceptance criteria:
- [ ] component and repository first-class and filterable
- [ ] properties namespaced by owner
- [ ] external_id unique per Board