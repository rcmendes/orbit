---
title: Make local cargo install resilient to unusable sccache wrapper
status: in_progress
type: task
priority: 1
labels:
- bug
verification: Reproduce the failure, verify the intended install flow works with the fix, and run relevant tests.
repo: orbit
claimed_by: opencode-agent
claimed_at: 2026-11-15T16:35:08.642953Z
lease_until: 2026-11-15T17:05:08.642953Z
created_at: 2026-11-15T16:35:04.877834Z
updated_at: 2026-11-15T16:35:08.642953Z
---

Investigate and fix `cargo install --path . --force` failing when the user-level Cargo config selects a sccache wrapper that returns `Operation not permitted`.