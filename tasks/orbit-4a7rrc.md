---
title: Keep board view controls visible beside Filters
status: in_progress
key: ORBIT-234
type: task
priority: medium
checkpoint:
  by: codex-toolbar
  at: 2026-12-14T22:30:26.515275Z
  progress: Implemented and pushed in PR https://github.com/rcmendes/orbit/pull/81. Build, Chrome toolbar check (desktop and narrow portrait/landscape), and diff checks passed; docs updated.
  next: Review and merge PR 81; worktree retained while review is pending.
repository: orbit
assignee:
  name: codex-toolbar
  kind: agent
lease:
  claimed_at: 2026-12-14T22:26:42.732816Z
  lease_until: 2026-12-14T22:56:42.732816Z
reporter: rodrigomendes
created_at: 2026-12-14T22:26:38.490062Z
updated_at: 2026-12-14T22:30:26.515275Z
---

Move Collapse empty lanes, Group into decks and keyboard shortcuts out of the Filters disclosure. Preserve responsive wrapping, state and accessibility; update toolbar browser checks and documentation.