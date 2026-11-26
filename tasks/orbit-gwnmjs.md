---
title: Record resolved_at when an Issue closes (ADR 0024)
status: in_progress
key: ORBIT-170
type: task
priority: medium
parent: orbit-banbzk
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-11-26T17:03:23.132253Z
  lease_until: 2026-11-26T17:33:23.132253Z
reporter: rodrigomendes
created_at: 2026-11-26T16:33:52.839745Z
updated_at: 2026-11-26T17:03:23.132253Z
---

Set `resolved_at` when a Transition moves an Issue from a non-closed Status into done/canceled; keep it on closed->closed; clear it on reopen / any move to a non-closed Status. Written in the same mutation/commit as the Status change. Expose in `orbit list --json` and `orbit show --json`. Old Issues have no value; no migration.
Acceptance: tests for set, keep, clear; JSON output includes the field; decide whether a contract bump is needed and note it in ADR 0024.
