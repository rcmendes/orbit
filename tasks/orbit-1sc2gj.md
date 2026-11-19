---
title: Check a run resumed in another harness
status: done
key: ORBIT-156
resolution: completed
type: sub-task
priority: medium
parent: orbit-30pqbg
repository: orbit
reporter: rodrigomendes
source_key: kinetic:h2:crossrun
created_at: 2026-11-19T12:28:55.892426Z
updated_at: 2026-11-19T16:42:20.377423Z
---

Goal: find out whether a run started in one harness can be resumed in another (the run is owned by a session id) and whether two harnesses' hooks acting on one run conflict. A test and a note first; a fix only if it fails.

Acceptance criteria:
- [ ] test of ownership across two harness ids
- [ ] result written in docs/smoke or the README