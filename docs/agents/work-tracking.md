# Work tracking

Optional. Records a ticket's progress while it is being built, so another agent can pick it up. Access: the `orbit` CLI, same Board and `orbit_dir` setting as `issue-tracker.md`. `<key>` is the ticket reference and `<name>` the agent identity, the same on every call. Never edit Orbit's files directly.

## Operations

### claim
`orbit claim <key> --by <name>`. Starts a lease (30 minutes by default). Refused when the ticket has an open question, an unfinished blocker, or a hold label: report that, do not force it.

### claim in worktree
`orbit claim <key> --by <name> --worktree`: also creates `.worktrees/<id>` on branch `ticket/<id>` in the ticket's repo, started at the local default branch. Add `--base <ref>` to start it at another ref, for example a spec's integration branch; the ref must resolve or the claim fails before claiming. An existing `ticket/<id>` branch and its commits are kept, and its worktree is reused. Work inside that folder. The folder and branch use the ticket's lowercase `id` (from `orbit show <key> --json`, e.g. `.worktrees/board-x7k2p9` on `ticket/board-x7k2p9`), not its key.
- `NOT_A_REPOSITORY` means the ticket's repo is not a member of the Board (setup-project's "Board members" fixes it with `orbit repo add`). Do not change the Board yourself: run plain `claim`, create the worktree with `git worktree add` under the same `.worktrees/<id>` and `ticket/<id>` names, and say so in the report.

### heartbeat
`orbit heartbeat <key> --by <name>`. Extends the lease; run it between steps of long work.

### checkpoint
`orbit checkpoint <key> --by <name> --progress "<what is done> @<sha>" --next "<next action>"`. End the progress with `@` and the short sha of the commit it describes. Each call replaces the previous checkpoint; omitted fields keep their value. It survives release and takeover.
- Blocker: `--blocker "<what stops the work>"`.
- Resolved: `--clear-blocker`. Use `--clear-next` to drop the next action.
- Not allowed on a done or cancelled ticket; use `comment` there.

### ask
`orbit ask <key> "<question>" --by <name>`. Blocks the ticket until a human answers, so stop work on it and say so. Ask only what the ticket, spec, glossary and ADRs cannot settle.

### answer
`orbit answer <key> "<answer>" --by <name>`. Records the reply and lifts the block; the ticket returns to its earlier status. Errors when no question is open. Then `claim` again if the lease merely lapsed; use `takeover` only when someone else holds it or it is stale.

### finish
`orbit done <key> --by <name> --comment "<note>"`. Completes the ticket and releases the claim; run it after the work is merged and the tracker is closed.

### release
`orbit release <key> --by <name>`. Clears the claim and returns the ticket to ready, for work handed back deliberately; only the agent holding the claim can release it.

### takeover
For a ticket whose claim is stale or whose agent is gone.
1. `orbit show <key> --json`: read the checkpoint (progress, `@<sha>`, next, blocker).
2. `orbit claim <key> --by <name> --steal`; add `--worktree` if the folder is gone.
3. In the worktree, run `git status` and `git log`. Compare `git log` with the checkpoint's `@<sha>`; commits past it are unrecorded work, so read them before continuing.
4. If the folder was deleted, run `git worktree prune`, then claim with `--worktree` again; the branch and its commits survive.
5. Never reset, clean or discard a dirty tree: uncommitted changes are the previous agent's work. Read them, then continue or commit them.
6. Record a checkpoint with `--progress "taken over @<sha>"` before new work.

## Optional operations

Same rule as in `trackers/README.md`, with `docs/agents/work-tracking.md` as the project's copy. The review operations also need the Board's review workflow: no capability names it, so the same `orbit capabilities --json` output must list `submit`, `approve` and `request_changes` under `data.workflow.transitions` (a `minimal` workflow lists the `workflow` capability but has none of them).

### claim without overlap
Requires capability: scheduler

`orbit ready --parent <spec-key> --all --strategy critical-path,touches --claim --by <name> --exclude-label <names.kind.human> --json` claims the highest-priority ready ticket whose `touches` paths overlap no ticket another identity holds, claimed or submitted and awaiting review. It returns that ticket in `data`; `data: null` with `meta.reason` `NO_READY_TASKS` means nothing can be claimed now: wait until a held ticket is approved or released, never force. Plain `claim` does not check overlap. Tickets with no `touches` never conflict. Paths are compared without the repo, so the same path in two repos counts as an overlap (safe, but it may hold a ticket back). The claim has no worktree: run "claim in worktree" afterwards with the same `<name>`, which renews the lease.

### submit
Requires capability: workflow

`orbit submit <key> --by <name> --command "<verify command>" --exit-code <n> --commit <sha> --file <path> [--file ...] --note "<checks>" --json`. Moves the ticket from `in_progress` to `in_review` and records the evidence; it releases the claim, so the ticket stays held only through review. One `--file` per path the work changed (from `git diff --name-only <base>`). `<checks>` is one line per check from the ticket's own checks (its `verification` field) with its result, for example `grep README: pass`; without ticket checks, `no ticket checks`. Run it after the last commit, before reporting.

### review verdict
Requires capability: workflow

For a ticket in `in_review`, by the orchestrator that ran the review (`--by <name>`, its own identity, never the implementer's):
- Failed review: `orbit review <key> --verdict request-changes --reason "<findings>" --by <name> --json`. The ticket returns to `in_progress` assigned to its last submitter, with no lease. Re-dispatch under that submitter's name (ADR 0004): `orbit claim <key> --by <submitter-name> --worktree --base <integration-branch>`, a plain claim, since a claim by the current assignee renews its own lease. Then submit again.
- Approval: only after the ticket is merged into the integration branch and verify passed there: `orbit review <key> --verdict approve --by <name> --json`. It closes the ticket as `done`, so its dependents unblock; do not also run "finish".
- Attempts cap: the Board's `max_attempts` policy rule counts the request-changes verdicts. It is opt-in: setup-project question F2 writes it (`anvil-review-attempts`, see `orbit.policy-rules.md`), and a Board without it never escalates. The one past the cap returns `data.status` `needs_human` instead of `in_progress`: do not re-dispatch, report the ticket and the last reason to the user.
