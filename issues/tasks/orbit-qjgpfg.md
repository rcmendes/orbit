---
title: Once-a-day update notice at session start
status: done
key: ORBIT-158
resolution: completed
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-rqceh4
parent: orbit-30pqbg
repository: orbit
reporter: rodrigomendes
source_key: kinetic:h2:notice
created_at: 2026-11-19T12:28:55.931561Z
updated_at: 2026-11-19T15:54:04.886789Z
---

Goal: the session-start hook adds one line when a newer release exists, at most once a day, with a setting update_check: false to turn it off.

Acceptance criteria:
- [ ] one line, once a day
- [ ] setting turns it off
- [ ] never slows or fails the hook