---
title: Hide remote details unless a Remote Tracker is configured
status: done
key: ORBIT-58
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-fwq1tt.mpac2y
parent: orbit-fwq1tt
created_at: 2026-11-12T01:48:53.557614Z
updated_at: 2026-11-12T14:40:55.481581Z
---

Human output shows the remote column, --linked/--local and the show remote line only when a Remote Project is configured or a link exists; JSON unchanged. Hide --no-sync from top-level help. Unconnected Boards keep existing links untouched, make no remote calls, and doctor warns once. orbit setup templates mention remote material only when connected and end with a reminder to commit the generated files.
