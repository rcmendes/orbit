---
title: Renew lease implicitly on mutating commands
status: in_progress
type: task
priority: 1
parent: orbit-2tvrn2
claimed_by: codex-agent-opt-lease
claimed_at: 2026-11-15T13:35:56.702512Z
lease_until: 2026-11-15T14:15:21.826094Z
created_at: 2026-11-15T13:28:19.086077Z
updated_at: 2026-11-15T13:45:21.826094Z
source_key: agent-opt:implicit-lease
verification: 'cargo test; manual: claim, wait, checkpoint, confirm lease_until moved'
---

Goal: agents never lose a claim because they forgot `heartbeat`.

Scope: checkpoint, comment add and update by the claim holder renew the lease. JSON output of claim/show/ready includes `lease_remaining_seconds`. Errors carry an optional `error.hint` with the suggested next command; error codes are documented and enumerable.

Non-goals: a background daemon; `orbit run` wrapper (optional follow-up).

Acceptance criteria:
- [ ] checkpoint by the holder extends lease_until
- [ ] comment add by the holder extends lease_until; by others does not
- [ ] show/claim/ready --json include lease_remaining_seconds for claimed tasks
- [ ] LOCKED, claim-conflict and stale-claim errors include error.hint
- [ ] docs/commands.md lists all error codes