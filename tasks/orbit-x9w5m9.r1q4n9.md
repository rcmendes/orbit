---
title: Resolve Board host names through member Repositories, not the stale workspace catalog
status: in_progress
type: task
priority: 1
labels:
- bug
parent: orbit-x9w5m9
area: board
verification: cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
claimed_by: devin
claimed_at: 2026-11-13T17:02:05.959185Z
lease_until: 2026-11-13T17:39:22.864704Z
created_at: 2026-11-13T15:16:47.632358Z
updated_at: 2026-11-13T17:09:22.864704Z
---

`board_host::member_repo_url` (src/board_host.rs) resolves a host name through `workspace::catalog_for_diagnostics`, which reads `.orbit/cache/repositories.json`. Nothing in `src/` writes that file any more (`orbit repo refresh` writes `member-repositories.json`), so on a new Board a host named by Repository never resolves.

Acceptance criteria:
- `orbit board host <name>` and `orbit board sync` resolve a name through `repository::members` / the member inventory (by name or `owner/repo` origin, case-insensitive), falling back to the Repository path when it has no origin.
- A regression test in tests/board_host.rs sets a host by member Repository name on a Board with no `repositories.json`.
- `GitHubAdapter::project_available`/`implicit_projects` and `remote status`/`doctor` stop reading `workspace::export_repositories`; they use member Repository origins.
- `src/workspace.rs` keeps only what `[workspace]` config parsing still needs, or is deleted if nothing remains.
- The doc comment on `resolve_host_url` and docs (ARCHITECTURE.md, commands.md) describe the new resolution.
