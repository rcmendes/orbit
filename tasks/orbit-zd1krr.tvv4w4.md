---
title: Migrate existing kinetic runs and release
status: in_progress
key: ORBIT-131
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-zd1krr.xp8spy
- type: blocks
  target: orbit-zd1krr.acvzbb
- type: blocks
  target: orbit-zd1krr.cdgsrj
- type: blocks
  target: orbit-zd1krr.pn9m4y
- type: blocks
  target: orbit-zd1krr.9ezx6z
- type: blocks
  target: orbit-zd1krr.bm5pmb
- type: blocks
  target: orbit-zd1krr.gpqcr5
parent: orbit-zd1krr
verification: kinetic end-to-end run
repository: orbit
assignee:
  name: kinetic-release
  kind: agent
lease:
  claimed_at: 2026-11-18T12:21:48.987027Z
  lease_until: 2026-11-18T12:51:48.987027Z
source_key: kinetic:migrate
created_at: 2026-11-16T14:58:25.957185Z
updated_at: 2026-11-18T12:21:48.987027Z
---

Goal: Convert existing projects and runs to the new model, update README and docs, bump version, end-to-end run on a sample project.

Acceptance criteria:
- [ ] an old run opens and reports correctly after migration
- [ ] README tracker section rewritten
- [ ] end-to-end run passes