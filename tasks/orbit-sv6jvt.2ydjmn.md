---
title: Resolve Mapped fields from config without building a Remote Tracker client
status: done
key: ORBIT-74
type: sub-task
priority: medium
parent: orbit-sv6jvt
component: cli
verification: cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
created_at: 2026-11-13T15:17:20.348780Z
updated_at: 2026-11-13T19:58:22.948710Z
---

`triage::commands::publishability` calls `BoardResolver::new(board).adapter(..)` -> `GitHubAdapter::from_board` -> `client_from_env()` only to call `mapped_fields`, which depends only on `GitHubConfig.mode`. So `orbit triage context` probes `gh` or the fixture to answer a config question.

Acceptance criteria:
- Mapped fields (and other config-only facts the port exposes) resolve without constructing a client.
- `orbit triage context/review/apply` on a Linked Task works with no `gh` and no `ORBIT_GITHUB_FIXTURE`; add a test.
- No new trait with a single adapter; keep the change inside the existing port and adapter.
