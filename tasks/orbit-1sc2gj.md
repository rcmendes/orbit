---
title: Check a run resumed in another harness
status: in_progress
key: ORBIT-156
type: sub-task
priority: medium
parent: orbit-30pqbg
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-11-19T16:40:34.319499Z
  lease_until: 2026-11-19T17:10:34.319499Z
reporter: rodrigomendes
source_key: kinetic:h2:crossrun
created_at: 2026-11-19T12:28:55.892426Z
updated_at: 2026-11-19T16:40:34.319499Z
---

Goal: find out whether a run started in one harness can be resumed in another (the run is owned by a session id) and whether two harnesses' hooks acting on one run conflict. A test and a note first; a fix only if it fails.

Acceptance criteria:
- [ ] test of ownership across two harness ids
- [ ] result written in docs/smoke or the README