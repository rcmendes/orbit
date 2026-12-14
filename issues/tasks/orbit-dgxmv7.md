---
title: Fix Windows Clippy unused variable in setup
status: done
key: ORBIT-211
resolution: completed
type: task
priority: high
checkpoint:
  by: devin
  at: 2026-12-10T00:21:03.442850Z
  progress: 'After the Clippy fix, PR #62 exposed a second Windows-only test failure: setup_mattpocock_exposes_overlays... tried remove_file on the Windows directory fallback and got Access is denied. Fixed tests/setup.rs to remove either the symlink or generated directory, verified locally, committed b5233eb, and pushed release/0.14.0. PR #62 CI is rerunning.'
  next: 'Wait for the new PR #62 CI run to finish; inspect any remaining Windows-only failures.'
repository: orbit
reporter: rodrigomendes
created_at: 2026-12-09T22:20:31.233924Z
updated_at: 2026-12-10T00:35:36.692428Z
resolved_at: 2026-12-10T00:35:36.692428Z
---

