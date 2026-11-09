---
title: Share one create-and-link path for GitHub create and auto-push
status: in_progress
type: task
priority: 1
depends_on:
- orbit-8h2smr
area: cli
claimed_by: claude
claimed_at: 2026-11-09T21:11:17.895574Z
lease_until: 2026-11-09T21:41:17.895574Z
created_at: 2026-11-09T14:13:20.279745Z
updated_at: 2026-11-09T21:11:17.895574Z
---

Architecture review candidate 1 (one publish module).

## Problem
`github/commands.rs::cmd_create` and `github/auto_push.rs::auto_create` hand-write the same sequence: build `CreateIssueInput` → `create_issue` → link + `set_baseline` → `persist_task` → `remember_created_issue`. `cmd_create` also closes terminal Tasks; `auto_create` does not (unreachable today because `orbit add` creates `todo` only). `cmd_create` calls `persist_task(...)?` after the Issue exists, so a link write failure aborts the whole batch and loses the created Issue number.

## Decisions
- New create-only function in `src/github/execution.rs`, taking `&dyn GitHubClient` and the commit message from the caller.
- It re-runs `require_repository_available` and the basic-mode `reject_basic_metadata` check; `cmd_create` keeps its early preview rejections.
- It closes the Issue when the Task is terminal, for both callers.
- Return a typed outcome: `Err` only when nothing was created; on success, the Issue plus which follow-up steps failed (link not persisted, close failed, catalog update failed).
- `cmd_create` records a link-persist failure as a per-Task failure with the Issue number and continues the batch.
- `cmd_create` uses `require_repository_available` instead of its inline catalog + `require_linked_repo` check (code stays `GITHUB_REPO_NOT_LINKED`; check tests asserting message text).
- `push_task` is out of scope.

## Acceptance
- Both callers use the shared function; the duplicated sequence is gone.
- In-process tests in `execution.rs` with `FixtureClient::load` on a temp fixture and a temp Board (`#[cfg(test)]` helper): plain create, terminal create + close, close failure, link-persist failure.
- `tests/github.rs` still passes.
- Docs: CHANGELOG + `docs/github-sync.md` for the no-abort behaviour of `orbit github create --apply`.
