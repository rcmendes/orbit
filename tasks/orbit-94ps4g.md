---
title: Make local cargo install resilient to unusable sccache wrapper
status: done
type: task
priority: 1
labels:
- bug
verification: Reproduce the failure, verify the intended install flow works with the fix, and run relevant tests.
repo: orbit
created_at: 2026-11-15T16:35:04.877834Z
updated_at: 2026-11-15T16:40:03.251893Z
---

Investigate and fix `cargo install --path . --force` failing when the user-level Cargo config selects a sccache wrapper that returns `Operation not permitted`.