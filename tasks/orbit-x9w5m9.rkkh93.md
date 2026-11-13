---
title: Compute the Legacy layout verdict once, in a single discovery pass
status: in_progress
type: task
priority: 3
depends_on:
- orbit-x9w5m9.q3ygha
parent: orbit-x9w5m9
area: board
verification: cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
claimed_by: devin
claimed_at: 2026-11-13T17:16:11.345968Z
lease_until: 2026-11-13T17:53:41.333581Z
created_at: 2026-11-13T15:16:48.100462Z
updated_at: 2026-11-13T17:23:41.333581Z
---

`Board::needs_migration(Option<&Discovery>)` (src/board.rs ~693) gives different answers depending on which discovery is passed, re-derives "anchored" with its own heuristic, and duplicates classification in `board_migrate::plan_layout`/`is_legacy_local_board`. `doctor::layout_issues` patches the difference (`needs_migration(...) && discovery.legacy.is_none()`).

Change: discovery returns one resolution that includes the authoritative Legacy layout verdict; `BoardAccess::open`, `doctor`, and `orbit migrate` consume it. Discovery takes an explicit start path instead of reading `env::current_dir` internally.

Acceptance criteria:
- `needs_migration` no longer takes an optional discovery; one classifier exists.
- Unit tests for discovery order and the verdict run in-process with temp dirs, without changing the process cwd.
- Optional: split discovery and pointer-file code out of src/board.rs; merge `read_link_file`/`read_pointer_file`.
