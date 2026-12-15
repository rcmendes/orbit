---
title: Redesign board issue preview and expanded issue modal
status: done
key: ORBIT-237
resolution: completed
type: task
priority: medium
checkpoint:
  by: codex
  at: 2026-12-15T14:17:36.997405Z
  progress: Implemented approved compact preview and full issue modal; single Move CTA, overview fallback, section navigation, responsive focus restoration, live data, docs, and 0.20.0 bump. Commit a6a3cae. All Board browser scripts passed across suite + isolated toolbar retry; 25 board_view tests passed.
  next: Create PR and retain worktree for review.
repository: orbit
reporter: rodrigomendes
properties:
  evidence:
    items:
    - at: 2026-12-15T14:19:09.543398+00:00
      by: codex
      commands:
      - cargo test --test board_view
      commit: a6a3cae
      exit_code: 0
      kind: agent
      note: PR https://github.com/rcmendes/orbit/pull/84. Approved redesign implemented; version 0.20.0 and docs included. All Board browser scripts passed (toolbar isolated retry), 25 board_view tests passed, build/syntax/version/diff checks passed. Light/dark screenshots inspected. Worktree retained for review. Full repository suite and manual screen-reader use not checked.
    - at: 2026-12-15T14:32:03.765159+00:00
      by: codex
      commands:
      - node tests/board-view-details.cjs; node tests/board-view-markdown.cjs
      commit: bb7b5a6
      exit_code: 0
      kind: agent
      note: 'PR #84 updated after user verification. Fixed description heading specificity with a 22/20/17/15px type scale; peer headings match. Added open, active, checked-done, canceled SVG icons with visible status text. Both browser checks passed, including light/dark typography and all four icons. Rebuilt and restarted Anvil preview on port 50348; docs and changelog updated.'
  orbit:
    review:
      rounds: 2
      submitted_at: 2026-12-15T14:32:03.765159+00:00
      submitted_by: codex
      submitted_kind: agent
created_at: 2026-12-15T12:38:43.699854Z
updated_at: 2026-12-15T14:35:13.636666Z
resolved_at: 2026-12-15T14:35:13.636666Z
---

