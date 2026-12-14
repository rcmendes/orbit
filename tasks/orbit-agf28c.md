---
title: Render richer Markdown in board descriptions
status: in_progress
key: ORBIT-233
type: task
priority: medium
checkpoint:
  by: codex
  at: 2026-12-14T22:14:08.051208Z
  progress: 'Implemented and pushed c4592f3: read-only checklists, nested lists, tables, richer inline formatting and docs. Browser Markdown regression passed; all 25 board integration tests passed.'
  next: Review and merge the PR; rebuild/restart the board server to use the embedded assets.
repository: orbit
assignee:
  name: codex
  kind: agent
lease:
  claimed_at: 2026-12-14T21:58:04.241662Z
  lease_until: 2026-12-14T22:28:04.241662Z
reporter: rodrigomendes
created_at: 2026-12-14T21:57:59.630211Z
updated_at: 2026-12-14T22:14:08.051208Z
---

Support read-only task checklists, tables, nested lists and richer inline formatting in the shared board description renderer. Preserve safe DOM rendering and cover the pane and expanded modal with browser tests.