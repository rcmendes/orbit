---
title: Separate epic details from deck expansion on Board cards
status: in_progress
key: ORBIT-238
type: bug
priority: medium
repository: orbit
assignee:
  name: codex
  kind: agent
lease:
  claimed_at: 2026-12-15T15:16:20.131899Z
  lease_until: 2026-12-15T15:46:20.131899Z
reporter: rodrigomendes
properties:
  evidence:
    items:
    - at: 2026-12-15T15:13:54.523931+00:00
      by: codex
      commands:
      - node tests/board-view-epics.cjs && node tests/board-view-cards.cjs && node tests/board-view-details.cjs
      commit: ba1be2e
      exit_code: 0
      kind: agent
      note: PR https://github.com/rcmendes/orbit/pull/85. Cards consistently open details; separate deck disclosure supports click/Enter/Space and keeps focus. Browser checks, build, version-bump regression, syntax and diff checks passed. Version 0.20.1 with updated docs. Updated Anvil preview running on port 50348 from temporary binary; worktree retained for review.
  orbit:
    review:
      reason: User prefers an icon disclosure at the Parent card bottom-right instead of a separate full-width deck control.
      reviewed_at: 2026-12-15T15:16:20.031469+00:00
      reviewed_by: codex
      reviewed_kind: agent
      rounds: 1
      submitted_at: 2026-12-15T15:13:54.523931+00:00
      submitted_by: codex
      submitted_kind: agent
      verdict: request-changes
created_at: 2026-12-15T15:06:10.863900Z
updated_at: 2026-12-15T15:16:20.131899Z
---

