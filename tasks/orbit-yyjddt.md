---
title: 'Board view: Closed window dropdown, custom range, older footer'
status: in_progress
key: ORBIT-172
type: task
priority: medium
links:
- type: blocks
  target: orbit-gwnmjs
- type: blocks
  target: orbit-ftn087
parent: orbit-banbzk
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-11-26T17:13:28.310723Z
  lease_until: 2026-11-26T17:43:28.310723Z
reporter: rodrigomendes
created_at: 2026-11-26T16:33:53.149412Z
updated_at: 2026-11-26T17:13:28.310723Z
---

Replace the 14-day constant and "Show all closed" checkbox in src/board_view/assets/app.js with a header "Closed:" dropdown (24 hours, 3 days, 1 week, 1 month, All, Custom...). Use resolved_at, falling back to updated_at. One window for Columns and Queue, done and canceled alike. Per-viewer choice in localStorage `orbit.closedWindow` with reset to team default; team default from the snapshot; a non-preset default appears as an extra entry. Custom = absolute from-to range, session only. Done column footer "+N older - show". Text search bypasses the window; Type/Epic/Assignee respect it. Hidden Issues still count in rollups, Blocked-by, Ready, Ready to close.
Acceptance: behaviour per ADR 0023 amendment, checked in the browser.
