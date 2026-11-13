---
title: Put the Board sync merge engine behind an internal tree seam
status: in_progress
type: task
priority: 2
depends_on:
- orbit-x9w5m9.8dsja3
parent: orbit-x9w5m9
area: board
verification: cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
claimed_by: devin
claimed_at: 2026-11-13T17:02:06.134850Z
lease_until: 2026-11-13T17:34:25.337931Z
created_at: 2026-11-13T15:16:47.981514Z
updated_at: 2026-11-13T17:04:25.337931Z
---

`merge_trees` (src/board_sync.rs ~868) reads Git trees mid-merge via `git::tree_files`/`git::show_file`, so the ~670 lines of Task, Claim, and Comment merge rules (ADR 0019) are only testable through bare host repos and peer clones.

Change: read the three trees (base/local/remote) as path -> content maps up front, then run the merge as pure in-process code. This is an internal seam of the Board host module; its public interface does not grow.

Acceptance criteria:
- The merge implementation makes no Git calls.
- Unit tests cover the ADR 0019 rules directly from in-memory trees: different Tasks/fields merge, Comments union, same-field conflict + `--resolve`, earlier Claim wins with loser notice, create/delete conflict, unparseable Task.
- Integration tests in tests/board_host.rs that only exercised merge rules are reduced to a few end-to-end cases.
