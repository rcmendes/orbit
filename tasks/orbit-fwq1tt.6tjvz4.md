---
title: Board host and orbit board sync
status: in_progress
type: task
priority: 1
depends_on:
- orbit-fwq1tt.3xfxcm
parent: orbit-fwq1tt
claimed_by: devin
claimed_at: 2026-11-12T11:36:00.336844Z
lease_until: 2026-11-12T12:06:00.336844Z
created_at: 2026-11-12T01:48:53.088862Z
updated_at: 2026-11-12T11:36:00.336844Z
---

ADR 0019. A Board has no host (default) or one host: a member Repository or another URL; the Board pushes branch orbit there. init prompts (hidden/visible, host, which Repository) with --visible[=NAME] and --host[=REPO|URL] flags; defaults hidden and no host. orbit board host <repo|url> / --none (never deletes the remote branch). One Board per host; init joins an existing host branch, refuses a different Slug. orbit board sync = fetch, Orbit-aware merge, push; opt-in board.host_sync = auto at prime and after commits, warnings not errors. Merge: different Tasks/fields merge, Comments union, same-field conflict stops with --resolve FIELD=local|host, earlier Claim wins and loser is told, no rebase or force-push.
