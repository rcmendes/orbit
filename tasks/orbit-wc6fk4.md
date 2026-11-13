---
title: Construct the GitHub client once at the command edge
status: in_progress
type: task
priority: 2
depends_on:
- orbit-xmrnsq
area: cli
claimed_by: devin
claimed_at: 2026-11-13T16:41:56.073175Z
lease_until: 2026-11-13T17:11:56.073175Z
created_at: 2026-11-09T14:13:20.388275Z
updated_at: 2026-11-13T16:41:56.073175Z
---

Architecture review candidate 3.

## Problem
`client_from_env()` is called at ~15 sites (`github/commands.rs`, `issue_catalog.rs`, `auto_push.rs`, `workspace.rs`). Only `execution::synchronize` takes an injected `&dyn GitHubClient`, so the real two-adapter seam (GhCliClient, FixtureClient) is reachable only via env var + spawned binary.

## Decisions
- Build the client once at the command edge and pass `&dyn GitHubClient` down to `github::commands`, `auto_push`, `issue_catalog`, and `workspace` refresh.
- `client_from_env` stays only at the edge; `ORBIT_GITHUB_FIXTURE` stays (spawned tests use it).
- `FixtureClient` does not move out of `client.rs`.
- Keep lazy construction where a command may not need GitHub (e.g. previews without `--apply`).

## Acceptance
- `client_from_env` called only at command edges.
- Existing tests pass. Docs: no user-visible change; say so when closing.
