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

Ids: every `<id>` and `<spec>` below is the internal Issue id (the
`id` field of `orbit show <ticket> --json`, for example `orbit-23q4ea`), not the
`ORBIT-n` key. Branches, `.worktrees/<id>` and CLI arguments use the id; the
`ORBIT-n` key (`<key>`) appears only in `impl-<key>` and `rev-<key>` names.
The orchestrator also runs any `orbit batch`; implementers never do.

## Replaced steps

### Step 1 (frontier): `orbit ready --parent <spec>`

The frontier is the spec's Ready children: `orbit ready --parent <spec>`. Read
the graph with `orbit tree <spec>`. Stock steps 5 and 6 (merge, then re-check
the frontier) re-run that command after each merge.

### Step 4 (implementers): lease, heartbeat, checkpoint

The brief to an implementer is the ticket id and nothing else; everything else
is derivable. It reads the ticket with `orbit show <id>` and its parent spec
with `orbit show <spec>`. Two names are fixed by convention:

- `<integration-branch>` is `integration/<spec>`. The orchestrator creates it
  in every repo that has tickets, before any claim; implementers may assume it
  exists. In a multi-repo spec every repo uses that same name.
- `<by>` is `impl-<key>` (for example `impl-ORBIT-12`). A takeover
  implementer uses `impl-<key>-2`, then `-3`.

Each implementer:

1. Runs `orbit claim <id> --by <by> --worktree --base <integration-branch>` from
   the Repository the ticket belongs to, then works only in `.worktrees/<id>`.
   The claim replaces "confirm the worktree is based on the integration
   branch"; a `--base` warning means reset the branch onto it.
2. Calls the Skill tool with `tdd` (a docs-only ticket has no test to write:
   skip `tdd`; step 3's checkpoint then follows each logical edit instead of each
   cycle).
   Runs `orbit heartbeat <id> --by <by>` at
   least every 10 minutes and before long commands, so the lease does not lapse.
3. After each tdd cycle (one red-green-refactor), runs
   `orbit checkpoint <id> --by <by> --progress "<cycles done, tests green> @<sha>" --next "<next cycle>"`,
   where `<sha>` is the commit you just made (commit before each checkpoint),
   so a takeover can compare the worktree HEAD to the checkpoint.
   Use `--blocker "..."` when stuck; `--clear-blocker` once resolved.
4. Merges the integration branch tip into its branch, commits, and reports the
   branch and sha. It does not merge to integration and does not run
   `orbit done`; the merger and the orchestrator do.
5. Records evidence (see "Per-ticket evidence and review" below) after the
   commit, before reporting.

### Per-ticket evidence and review (extends step 4; precedes stock step 5)

After claiming, re-read `allowed_transitions` in `orbit show <id>`: the list
before the claim does not show `submit`. Skip this whole section when it does not list `submit`: the Board has no
review workflow, so follow the stock flow unchanged.

1. Implementer, after its final commit and a green verify run:
   `orbit submit <id> --by <by> --command "<test command>" --exit-code <code> --commit <sha> --file <path>...`
   (`--file` repeatable). With no test command (docs-only), pass the real check
   that was run, for example `--command "git diff --check"` with its exit code.
   Every ticket gets evidence, even when the exit code
   is non-zero. It then reports the branch and sha; it still does not run
   `orbit done`.
2. Reviewer, a separate subagent that receives the ticket id and nothing more
   (its name is `rev-<key>`). It reads `orbit show <id>` (evidence,
   acceptance criteria) and the diff, then either:
   - records `orbit review <id> --by <reviewer> --verdict request-changes --reason "<what to fix>"`, or
   - when the work passes, reports `pass: <id>` and records nothing yet.
   The orchestrator records `approve` after the merge (item 5).

   The reviewer name must differ from the implementer's when the Board's
   policy has `distinct_from = ["author"]`; a policy refusal is final, pick
   another reviewer name rather than `--force`.
3. On `request-changes` the ticket returns to its author (status
   `in_progress`, assigned to the submitter). The orchestrator re-dispatches an
   implementer with the same ticket-id-only brief; it takes the work over with
   `orbit claim <id> --by <by> --worktree --base <integration-branch> --steal`,
   reads the reason in `orbit show <id>`, fixes, and submits again.
4. The loop is bounded by `max_attempts`. When that is the only violation the
   ticket escalates to `needs_human` through the workflow's `escalate` edge;
   stop re-dispatching and surface it. No human wait exists beyond what the
   Board's workflow defines.
5. `approve` closes the ticket and so unblocks its dependents, in this repo and
   in others. Therefore the orchestrator merges a passing ticket into its
   repo's integration branch first (stock step 5), then runs
   `orbit review <id> --by <reviewer> --verdict approve`. Never approve before
   the merge. A closed ticket needs no `orbit done`.
6. This per-ticket review replaces only the stock per-ticket review; the stock
   final `code-review` of the integration branch (stock step 7) still runs.

### Takeover: stale lease without losing work

When an implementer crashes or its lease lapses (`orbit prime` lists stale
claims), start a new implementer with the same ticket-id-only brief and a new
`<by>`. It runs `orbit claim <id> --by <by> --worktree --base <integration-branch> --steal`
(`--steal` is always required for a takeover, live or lapsed lease; a lapsed
lease is still refused without it with `CLAIM_STALE`),
reads the latest checkpoint from the claim result or `orbit show <id>`, and
verifies the worktree before continuing. The checkpoint holds the last `@<sha>`:

- Run `git status` and `git log` in `.worktrees/<id>`. If HEAD is not the
  checkpoint sha, the checkpoint is stale or later commits exist; trust `git log`.
- If the worktree directory is gone, run `git worktree prune` (a bare `rm -rf`
  leaves it registered and the claim fails with `CLAIM_WORKTREE_FAILED`; the
  steal still holds, so retry), then the same `--steal --worktree --base` claim
  rebuilds it from the existing `ticket/<id>` branch. Uncommitted edits in the
  deleted directory are lost; commits are kept.
- If it is dirty, keep the edits (never reset or clean) and say so in the next
  checkpoint (`--progress "... dirty: <files>"`).

Existing `ticket/<id>` commits are reused, never reset. Resume at the
checkpoint's `next` action, then continue steps 2-4 above.

### Orchestrator resume: a new orchestrator on an existing spec

Run `orbit prime` and `orbit tree <spec>`. Then:

1. For each `in_review` ticket, run
   `git merge-base --is-ancestor ticket/<id> integration/<spec>` in its
   Repository. On exit 0 it is already merged (a session died between merge and
   approve): only record `orbit review <id> --by <reviewer> --verdict approve`,
   never merge again. Otherwise the reviewer's pass may never have happened (a pass
   is recorded only by the approve), so run the reviewer again, then merge, then approve.
2. Treat every stale `in_progress` claim from `orbit prime` as a Takeover.
3. Then continue from the frontier (`orbit ready --parent <spec>`).

### Faster detection

After each merge and in every summary, the orchestrator reads the stale claims
from `orbit prime` and starts a Takeover for each, instead of waiting for the
lease to be noticed late. Orbit never auto-releases a claim.

## Blocked implementers: ask instead of guessing

### Implementer: file an ask

When an implementer cannot proceed (ambiguous acceptance, missing decision,
external dependency), it never guesses. It runs
`orbit checkpoint <id> --by <by> --progress "..." --blocker "..."` to record
where it stopped, then `orbit ask <id> "<one specific question>" --by <by>`,
and reports `blocked: <id>` (the id only) to the orchestrator. The ask moves
the ticket to the escalation hold (`needs_human`) and remembers the previous
status as `return_to`; the ticket leaves `orbit ready` and cannot be claimed,
done, or transitioned until answered.

### Orchestrator: keep going, report asks

1. Do not wait. Re-read the frontier (`orbit ready --parent <spec>`); the asked
   ticket is absent, so continue with the other frontier tickets. Tickets that
   depend on it stay blocked as usual.
2. List open asks with `orbit list --parent <spec> --status needs_human` and
   read each question with `orbit show <id>`.
3. Surface open asks to the user (ticket id, title, question) at every
   checkpoint (after each merge, stock steps 5 and 6) and in the final summary.
   A run is not finished while an ask is open.

### Answer: resume from the recorded status

The user's reply is recorded with `orbit answer <id> "<answer>" --by <name>`.
That lifts the block and returns the ticket to its recorded `return_to` status
(or Ready when that status is gone), so the frontier includes it again. The
next implementer is started with the usual ticket-id-only brief and resumes
from the latest checkpoint as in Takeover. The old claim's lease is usually
still live, so it runs
`orbit claim <id> --by <by> --worktree --base <integration-branch> --steal`.
`orbit answer` does not clear the checkpoint blocker, so it then runs
`orbit checkpoint <id> --by <by> --clear-blocker`. The answer is read from
`orbit show <id>`, never pasted into the brief.

## Multi-repo specs

Applies only when the Board has more than one member Repository
(`orbit repo list`) and the spec's tickets (`orbit tree <spec>`) span two or
more of them, read from each ticket's `repository` field. Otherwise skip this
section; one repo keeps one integration branch and one draft PR.

1. Group the spec's tickets by Repository. In each repo that has tickets,
   create one per-repo integration branch (`<integration-branch>`, see Step 4)
   from that repo's base branch.
2. Claim each ticket from its own Repository with
   `orbit claim <id> --by <by> --worktree --base <that repo's integration branch>`.
   Never base a ticket on another repo's branch.
3. Cross-repo `orbit depend` edges are Board-wide, so the frontier already
   honors them: read it with `orbit ready --parent <spec> --all` (plain
   `orbit ready` scopes to one repo) and never start a ticket whose blocker
   in another repo is not merged into that repo's integration branch.
4. Merge each ticket into its own repo's integration branch, then re-check the
   frontier. A blocker in repo A unblocks repo B's ticket only after A's
   merge and its closing (`orbit review ... --verdict approve` after the merge,
   or `orbit done` on a Board without review).
5. When the spec's tickets are done, run the stock `code-review` and stock
   `pr` once per repo, each against that repo's integration branch, producing
   one draft PR per repo.
6. Cross-link the PRs (cross-link every PR to the others): after all exist, add the other repos' PR URLs to each
   PR body (a "Related PRs" list) and note them with `orbit comment add`.
7. Clean up in every repo: remove each `.worktrees/<id>` and its
   `ticket/<id>` branch (`git worktree remove`, `git branch -d`) in the repo
   that owns it, not only the current one.

### Unchanged

Single-repo specs still produce one integration branch and one draft PR, and
steps 2, 3, 7, 8 and 9 (including the final `code-review`) follow the stock skill. Close each ticket right after
its merge into the integration branch (approve after merge, or `orbit done` when
the Board has no review workflow), so its dependents become ready; this replaces
the timing of stock step 8's `orbit done` for tickets.
<!-- END ORBIT INTEGRATION -->
