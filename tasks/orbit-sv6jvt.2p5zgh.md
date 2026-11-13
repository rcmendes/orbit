---
title: One typed Remote Tracker diagnosis shared by remote status and doctor
status: in_progress
type: task
priority: 2
depends_on:
- orbit-wc6fk4
parent: orbit-sv6jvt
area: cli
verification: cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
claimed_by: devin
claimed_at: 2026-11-13T19:03:07.957661Z
lease_until: 2026-11-13T19:33:07.957661Z
created_at: 2026-11-13T15:17:20.578375Z
updated_at: 2026-11-13T19:03:07.957661Z
---

`cmd_status` (src/remote/commands.rs ~44-413) and `doctor_issues` (~459-596) run the same checks (auth, scopes, repository access, reserved `orbit:in-progress` label, org Issue Fields) separately, and `render_status` re-reads the untyped `serde_json::Value` by key.

Change: one diagnosis returns a typed result; `remote status` JSON and human output and `doctor` findings are projections of it. Move it into its own module out of the ~3,200-line commands file; move `parse_remote_project`, `parse_issue_ref`, and `parse_issue_url` next to `RemoteProject`.

Acceptance criteria:
- Each health rule exists once.
- The JSON envelope of `orbit remote status --json` is unchanged (compare existing tests).
- Unit tests for the diagnosis and the `next_action` policy with a fixture client.
