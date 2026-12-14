---
title: Render richer Markdown in board descriptions
status: done
key: ORBIT-233
resolution: completed
type: task
priority: medium
checkpoint:
  by: codex
  at: 2026-12-14T22:14:08.051208Z
  progress: 'Implemented and pushed c4592f3: read-only checklists, nested lists, tables, richer inline formatting and docs. Browser Markdown regression passed; all 25 board integration tests passed.'
  next: Review and merge the PR; rebuild/restart the board server to use the embedded assets.
repository: orbit
reporter: rodrigomendes
properties:
  evidence:
    items:
    - at: 2026-12-14T22:14:17.795823+00:00
      by: codex
      commands:
      - cargo test --test board_view
      - node tests/board-view-markdown.cjs (installed Playwright and Chromium)
      commit: c4592f3
      exit_code: 0
      kind: agent
      note: PR https://github.com/rcmendes/orbit/pull/80. Browser checks passed in pane and modal; 25 board integration tests passed. Documentation reviewed and updated.
  orbit:
    review:
      rounds: 1
      submitted_at: 2026-12-14T22:14:17.795823+00:00
      submitted_by: codex
      submitted_kind: agent
created_at: 2026-12-14T21:57:59.630211Z
updated_at: 2026-12-14T22:21:39.659849Z
resolved_at: 2026-12-14T22:21:39.659849Z
---

Support read-only task checklists, tables, nested lists and richer inline formatting in the shared board description renderer. Preserve safe DOM rendering and cover the pane and expanded modal with browser tests.