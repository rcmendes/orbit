---
title: 'orbit claim --worktree: add --base <ref> to choose the new branch''s base'
status: in_progress
key: ORBIT-166
type: task
priority: medium
parent: orbit-fy5zkh
component: cli
verification: cargo test claim_worktree
repository: orbit
assignee:
  name: devin
  kind: agent
lease:
  claimed_at: 2026-11-25T20:28:01.490361Z
  lease_until: 2026-11-25T20:58:01.490361Z
reporter: rodrigomendes
created_at: 2026-11-25T20:17:48.054449Z
updated_at: 2026-11-25T20:28:01.490361Z
---

## Problem

Upstream `implement-spec` requires each implementer's worktree to be based on the spec's integration branch. `orbit claim --worktree` always starts a new `ticket/<id>` branch from `git::default_branch()` (`src/commands/lifecycle.rs`). `git::worktree_add_new` already takes a `base` argument; only the CLI is missing it.

## Change

- Add `--base <ref>` to `orbit claim --worktree`, and to `orbit ready --claim` if it supports `--worktree`. It is valid only together with `--worktree`.
- When `--base` is given, a new `ticket/<id>` branch starts at `<ref>`. When omitted, behavior is unchanged.
- If `ticket/<id>` already exists, reuse it as today and do not rebase. If its merge-base with `<ref>` is not `<ref>`, add a warning to the output.
- An unknown ref fails before claiming, so no lease is taken.
- Document the `implement-spec` usage in `docs/agents/issue-tracker.md` (and in the generator from the setup task): `orbit claim <ID> --by <agent> --worktree --base <integration-branch>`.

## Acceptance criteria

- [ ] `--base feature/x` creates `ticket/<id>` at `feature/x`.
- [ ] Without `--base`, the existing behavior and tests are unchanged.
- [ ] `--base` without `--worktree` is rejected with a usage error.
- [ ] An unknown ref returns an error, and the Issue stays unclaimed.
- [ ] Reusing an existing branch with a different base warns and does not move the branch.
- [ ] `--help`, `docs/commands.md` and README are updated.
