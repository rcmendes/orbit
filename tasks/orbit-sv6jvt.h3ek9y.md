---
title: Consolidate Remote Tracker surface gating for help and tables
status: todo
type: task
priority: 3
parent: orbit-sv6jvt
area: cli
verification: cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
created_at: 2026-11-13T15:17:20.698507Z
updated_at: 2026-11-13T15:17:20.698507Z
---

Speculative; do only when this surface next changes. Hiding Remote Tracker material on local-only Boards spans `cli::pre_scan` (hand-rolled argv scan), `remote::details_visible_for` (full `Graph::load` just for help), duplicated `LIST_LONG`/`LIST_LONG_UNCONNECTED` and `LIST_EXAMPLES`/`LIST_EXAMPLES_UNCONNECTED` in src/help.rs, and the ISSUE column in src/commands/render.rs.

Acceptance criteria:
- `list` help prose and examples exist once, with the remote part added conditionally.
- The visibility check does not load and validate the whole Task graph.
- tests/remote_surface.rs and tests/help.rs keep passing unchanged.
