---
title: Scope task lists to the current Repository and make Areas per-Board
status: in_progress
type: task
priority: 1
depends_on:
- orbit-fwq1tt.yq3fwx
parent: orbit-fwq1tt
claimed_by: devin
claimed_at: 2026-11-12T12:37:36.239450Z
lease_until: 2026-11-12T13:07:36.239450Z
created_at: 2026-11-12T01:48:52.981584Z
updated_at: 2026-11-12T12:37:36.239450Z
---

Inside a member Repository or its worktree, ready, ready --claim, and list default to that Repository's Tasks plus Board-wide Tasks; --all widens; no scoping at the Board's root. Replace the TaskArea enum with [board] areas; when unset, any lowercase slug is accepted; Orbit's own Board sets board/cli/mcp/setup/docs/release.
