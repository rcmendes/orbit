---
name: orbit-implement-spec
description: "Orbit overlay for the stock implement-spec skill: use for multi-repository or large specs; single-repository small specs stay on the stock skill. Follow the stock SKILL.md except for the steps listed here."
---

<!-- BEGIN ORBIT INTEGRATION (managed by orbit setup) -->
# orbit-implement-spec (overlay)

Read the stock `implement-spec` SKILL.md and follow it unchanged, except for the
steps this overlay replaces. Never edit the stock skill.

## Routing

Count the repositories the spec touches and its tickets. Use the stock skill
when the spec touches one repository and has at most 5 tickets; use this
overlay otherwise. Subagents receive the Orbit ticket id and nothing more.

## Replaced steps

### Step 1 (frontier): `orbit ready --parent <spec>`

The frontier is the spec's Ready children: `orbit ready --parent <spec>`. Read
the graph with `orbit tree <spec>`. Stock steps 5 and 6 (merge, then re-check
the frontier) re-run that command after each merge.

### Step 4 (implementers): lease, heartbeat, checkpoint

The brief to an implementer is the ticket id and nothing else; it reads the
ticket with `orbit show <id>`. Each implementer, with a stable name `<by>`:

1. Runs `orbit claim <id> --by <by> --worktree --base <integration-branch>` from
   the Repository the ticket belongs to, then works only in `.worktrees/<id>`.
   The claim replaces "confirm the worktree is based on the integration
   branch"; a `--base` warning means reset the branch onto it.
2. Calls the Skill tool with `tdd`. Runs `orbit heartbeat <id> --by <by>` at
   least every 10 minutes and before long commands, so the lease does not lapse.
3. After each tdd cycle (one red-green-refactor), runs
   `orbit checkpoint <id> --by <by> --progress "<cycles done, tests green>" --next "<next cycle>"`.
   Use `--blocker "..."` when stuck; `--clear-blocker` once resolved.
4. Merges the integration branch tip into its branch, commits, and reports the
   branch and sha. It does not merge to integration and does not run
   `orbit done`; the merger and the orchestrator do.

### Takeover: stale lease without losing work

When an implementer crashes or its lease lapses (`orbit prime` lists stale
claims), start a new implementer with the same ticket-id-only brief and a new
`<by>`. It runs `orbit claim <id> --by <by> --worktree --base <integration-branch> --steal`,
reads the latest checkpoint from the claim result or `orbit show <id>`, and
resumes at its `next` action. Existing `ticket/<id>` commits and the worktree
are reused, never reset; inspect `git status` and `git log` there and keep
uncommitted work. It then continues steps 2-4 above.

### Unchanged

Single-repo specs still produce one integration branch and one draft PR, and
steps 2, 3, 7, 8 and 9 follow the stock skill. Close tickets with `orbit done`
only at stock step 8, after the integration branch is merged.
<!-- END ORBIT INTEGRATION -->
