---
title: Add [board_view] closed_window config, validation, doctor check
status: done
key: ORBIT-171
resolution: completed
type: task
priority: medium
links:
- type: blocks
  target: orbit-gwnmjs
parent: orbit-banbzk
repository: orbit
reporter: rodrigomendes
created_at: 2026-11-26T16:33:52.996078Z
updated_at: 2026-11-26T17:13:28.179029Z
---

Parse `[board_view] closed_window` (`<N>h|d|w` or "all"; built-in default 14d). A malformed or zero value falls back to 14d and `orbit doctor` reports it; the Board view still starts. The board view snapshot response carries the value.
Acceptance: parser tests (valid, "all", "0d", "soon"); doctor finding; snapshot includes closed_window.
