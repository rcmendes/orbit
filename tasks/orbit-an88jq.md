---
title: Separate epic details from deck expansion on Board cards
status: done
key: ORBIT-238
resolution: completed
type: bug
priority: medium
repository: orbit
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
    - at: 2026-12-15T15:34:16.855184+00:00
      by: codex
      commands:
      - node tests/board-view-epics.cjs && node tests/board-view-cards.cjs
      commit: bbd3b25
      exit_code: 0
      kind: agent
      note: 'PR #85 refined per user feedback: single bottom-right SVG chevron inside the Parent card replaces full-width disclosure. Click propagation isolated; tooltip, accessible name, expanded state, focus, reserved footer spacing, and 44px mobile hit area verified. Build/syntax/diff and epic/card browser tests passed. Anvil preview refreshed and opened; version remains 0.20.1 in this PR.'
  orbit:
    review:
      rounds: 2
      submitted_at: 2026-12-15T15:34:16.855184+00:00
      submitted_by: codex
      submitted_kind: agent
created_at: 2026-12-15T15:06:10.863900Z
updated_at: 2026-12-15T15:46:35.903687Z
resolved_at: 2026-12-15T15:46:35.903687Z
---

