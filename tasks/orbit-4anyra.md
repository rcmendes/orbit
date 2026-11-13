---
title: Fix two-axis review findings from 8ae6fe8..HEAD
status: in_progress
type: task
priority: 1
labels:
- enhancement
checkpoint:
  by: devin
  at: 2026-11-13T21:08:01.870534Z
  progress: 'All findings fixed in PR #24; fmt+stable clippy+full tests green'
  next: 'Merge PR #24 after review/CI, then orbit done'
  blocker: none
verification: cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
claimed_by: devin
claimed_at: 2026-11-13T21:01:49.647032Z
lease_until: 2026-11-13T21:31:49.647032Z
created_at: 2026-11-13T21:01:45.411052Z
updated_at: 2026-11-13T21:08:01.870534Z
---

Two-axis review of `git diff 8ae6fe8...HEAD` (epics orbit-x9w5m9, orbit-sv6jvt and related bugs). Findings to fix:

Code:
- `src/github/adapter.rs`: `GitHubAdapter::client()` lazily calls `client_from_env` via `OnceLock` (orbit-wc6fk4 said `client_from_env` only at command edges). Store the `Result<Arc>` eagerly at construction instead.
- `src/github/client.rs`: `resolve_issue_batch` detects throttling by substring (`"rate limit"`, `"403"`, `"secondary rate"`). Extract an `is_throttled` predicate with broader signatures (`rate limit`, `rate_limit`, `secondary rate`, `429`, `too many requests`, `403`) + unit tests.
- `src/github/diagnosis.rs`: `label_exists` probes every connected repo even when auto-push is off, but findings only emit under auto-push. Gate the probe on `auto_push`; `reserved_label_present` reports null without it.
- `src/github/diagnosis.rs` + `src/remote/commands.rs`: `doctor_issues` passes `strict_connected_projects: false`, so `connected_github_projects` errors are silently swallowed. Surface them as a `Finding` instead (`ConnectedProjectsFailed` kind).
- `src/board.rs` + callers: `Board::at_root` re-derives the Legacy verdict without discovery's inputs. Make `at_root_verdict` `pub(crate)` and use it where a `Discovery` already exists (remote.rs, board_migrate.rs, doctor.rs x2).
- `src/remote/commands.rs` + `src/github/adapter.rs`: parallel `fetch_refs`/`fetch_positions` and `batch`/`batch_positions` vectors — bundle into `Vec<(usize, _)>`.

Docs/comments:
- `src/board_host.rs`: `unlocked_for_network` doc says open "performs discovery and repair" — discovery is read-only now.
- `docs/commands.md`: add `orbit remote status --repo owner/repo` to the remote examples.

Not fixed (with reasons, recorded on close):
- `implicit_projects` removed from `RemoteAdapter` trait — unrequested but a correct simplification (member origins now via `remote::connected_projects`).
- rkkh93 optional items (`read_link_file`/`read_pointer_file` merge, discovery split) — marked optional in the spec.
- `orbit-v5znbj` 60-second teramigo timing — needs the real 582-link Board; not verifiable offline. Batching is bounded at 50/query.
- `FindingKind` consumed by status/doctor/rank projections — intentional; different projections of one typed diagnosis.
- The review's "stale `doctor --fix` docs" claim is a false positive: `doctor --fix` still re-attaches orphan worktrees (src/doctor.rs `fix()` -> `reattach_orphans`); only discovery-time auto-repair was removed. commands.md:953/1278, SPEC.md:500/699/864, README.md:942 are accurate.
