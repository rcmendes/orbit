---
title: Board host and orbit board sync
status: done
key: ORBIT-54
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-fwq1tt.3xfxcm
parent: orbit-fwq1tt
created_at: 2026-11-12T01:48:53.088862Z
updated_at: 2026-11-12T12:10:58.304311Z
---

ADR 0019. A Board has no host (default) or one host: a member Repository or another URL; the Board pushes branch orbit there. init prompts (hidden/visible, host, which Repository) with --visible[=NAME] and --host[=REPO|URL] flags; defaults hidden and no host. orbit board host <repo|url> / --none (never deletes the remote branch). One Board per host; init joins an existing host branch, refuses a different Slug. orbit board sync = fetch, Orbit-aware merge, push; opt-in board.host_sync = auto at prime and after commits, warnings not errors. Merge: different Tasks/fields merge, Comments union, same-field conflict stops with --resolve FIELD=local|host, earlier Claim wins and loser is told, no rebase or force-push.
