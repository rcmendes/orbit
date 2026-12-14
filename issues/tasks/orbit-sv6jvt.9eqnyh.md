---
title: One rule for which Remote Projects a Board is connected to
status: done
key: ORBIT-75
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-x9w5m9.r1q4n9
parent: orbit-sv6jvt
component: cli
verification: cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
created_at: 2026-11-13T15:17:20.465316Z
updated_at: 2026-11-13T19:58:23.078598Z
---

"Connected Remote Projects" is computed separately in `remote::configured_projects`, `github::adapter::effective_config` + `implicit_projects`, `remote::commands::cmd_status`, `doctor_issues`, and `cmd_auto_push`, with different ordering and dedup.

Change: one function owns the rule (`[remote] projects` + legacy `[github] repositories` + member Repository origins, case-insensitive dedup); every caller uses it.

Acceptance criteria:
- The ad-hoc merges in src/remote/commands.rs and src/github/adapter.rs are deleted.
- Unit tests cover the rule from config alone.
- Depends on the host-name / member Repository work (no `workspace::export_repositories`).
