---
title: Use setup's orbit-command matcher in doctor
status: todo
type: task
priority: 2
labels:
- bug
area: setup
created_at: 2026-11-09T14:13:20.709565Z
updated_at: 2026-11-09T14:13:20.709565Z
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
