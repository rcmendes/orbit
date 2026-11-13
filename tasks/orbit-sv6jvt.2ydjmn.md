---
title: Resolve Mapped fields from config without building a Remote Tracker client
status: in_progress
type: task
priority: 2
parent: orbit-sv6jvt
area: cli
verification: cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
claimed_by: devin
claimed_at: 2026-11-13T19:03:07.741422Z
lease_until: 2026-11-13T19:33:07.741422Z
created_at: 2026-11-13T15:17:20.348780Z
updated_at: 2026-11-13T19:03:07.741422Z
---

`triage::commands::publishability` calls `BoardResolver::new(board).adapter(..)` -> `GitHubAdapter::from_board` -> `client_from_env()` only to call `mapped_fields`, which depends only on `GitHubConfig.mode`. So `orbit triage context` probes `gh` or the fixture to answer a config question.

Acceptance criteria:
- Mapped fields (and other config-only facts the port exposes) resolve without constructing a client.
- `orbit triage context/review/apply` on a Linked Task works with no `gh` and no `ORBIT_GITHUB_FIXTURE`; add a test.
- No new trait with a single adapter; keep the change inside the existing port and adapter.
