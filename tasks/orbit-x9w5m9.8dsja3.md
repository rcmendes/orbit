---
title: One Board host module owns the host remote, orbit refspec, and lock-free network ordering
status: in_progress
type: task
priority: 1
parent: orbit-x9w5m9
area: board
verification: cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
claimed_by: devin
claimed_at: 2026-11-13T16:06:55.235185Z
lease_until: 2026-11-13T16:36:55.235185Z
created_at: 2026-11-13T15:16:47.862935Z
updated_at: 2026-11-13T16:06:55.235185Z
---

Today the Board host lifecycle is held together by caller sequencing across src/board_host.rs, src/board_sync.rs, src/git.rs, and src/commands/mod.rs: `ensure_remote` + unfiltered `git fetch` + `rev_parse refs/remotes/host/orbit` in `sync_once`, `ls_remote` + `fetch_head` in `set_host`, the `SUPPRESSED` atomic, and three open/release/sync sequences in commands/mod.rs.

Deepen into one module that owns:
- The correspondence between the resolved host URL and the host's `orbit` tip (fetch only `+refs/heads/<branch>:refs/remotes/host/<branch>`, or read the tip from FETCH_HEAD/ls-remote uniformly; never trust a tracking ref from an old URL).
- One way to read the host tip, used by both `board host` and `board sync`.
- The "no network I/O under the Board lock" rule and the auto-sync gate (suppression, `host_sync = auto`, host configured), so commands/mod.rs and `prime` call one entry point.

Delivers `orbit-1vds93` (stale tracking ref) and `orbit-3pxg1n` (fetches every branch); close those with this work.

Acceptance criteria:
- Both bugs' regression tests pass through tests/board_host.rs.
- commands/mod.rs no longer re-derives the host-sync gate or lock-release ordering.
- No behavior change beyond the two bug fixes; ADR 0019 unchanged.
