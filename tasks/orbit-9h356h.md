---
title: Use setup's orbit-command matcher in doctor
status: in_progress
type: task
priority: 2
labels:
- bug
checkpoint:
  by: claude
  at: 2026-11-09T15:35:38.710584Z
  progress: PR opened; fmt, clippy, tests pass on macOS
  next: Confirm Windows CI, merge, then orbit done
area: setup
claimed_by: claude
claimed_at: 2026-11-09T14:34:40.673394Z
lease_until: 2026-11-09T15:04:40.673394Z
created_at: 2026-11-09T14:13:20.709565Z
updated_at: 2026-11-09T15:35:38.710584Z
---

Architecture review candidate 6, narrowed.

## Problem
`doctor::is_orbit_command_text` (~631) and `setup::is_orbit_command` (~1908) both decide whether an MCP entry is the orbit command; setup's is Windows-aware, doctor's is not.

## Decisions
- Delete `doctor::is_orbit_command_text` and call `setup::is_orbit_command`.
- Moving all inspection into setup is dropped.

## Acceptance
- A test covering a Windows-style command path in doctor's absolute-board check.
- CHANGELOG entry (bug fix).
