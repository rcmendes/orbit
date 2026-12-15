---
title: Redesign board issue preview and expanded issue modal
status: in_progress
key: ORBIT-237
type: task
priority: medium
checkpoint:
  by: codex
  at: 2026-12-15T14:17:36.997405Z
  progress: Implemented approved compact preview and full issue modal; single Move CTA, overview fallback, section navigation, responsive focus restoration, live data, docs, and 0.20.0 bump. Commit a6a3cae. All Board browser scripts passed across suite + isolated toolbar retry; 25 board_view tests passed.
  next: Create PR and retain worktree for review.
repository: orbit
assignee:
  name: codex
  kind: agent
lease:
  claimed_at: 2026-12-15T14:26:01.242013Z
  lease_until: 2026-12-15T14:56:01.242013Z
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
  orbit:
    review:
      reason: 'User verification: strengthen Markdown section headings and replace sub-issue dots with status icons.'
      reviewed_at: 2026-12-15T14:24:22.803312+00:00
      reviewed_by: codex
      reviewed_kind: agent
      rounds: 1
      submitted_at: 2026-12-15T14:19:09.543398+00:00
      submitted_by: codex
      submitted_kind: agent
      verdict: request-changes
created_at: 2026-12-15T12:38:43.699854Z
updated_at: 2026-12-15T14:26:01.242013Z
---

