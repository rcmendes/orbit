---
title: Hide remote details unless a Remote Tracker is configured
status: in_progress
type: task
priority: 1
depends_on:
- orbit-fwq1tt.mpac2y
parent: orbit-fwq1tt
claimed_by: devin
claimed_at: 2026-11-12T13:48:59.025767Z
lease_until: 2026-11-12T14:18:59.025767Z
created_at: 2026-11-12T01:48:53.557614Z
updated_at: 2026-11-12T13:48:59.025767Z
---

Human output shows the remote column, --linked/--local and the show remote line only when a Remote Project is configured or a link exists; JSON unchanged. Hide --no-sync from top-level help. Unconnected Boards keep existing links untouched, make no remote calls, and doctor warns once. orbit setup templates mention remote material only when connected and end with a reminder to commit the generated files.
