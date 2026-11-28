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
5. Records evidence (see "Per-ticket evidence and review" below) after the
   commit, before reporting.

### Per-ticket evidence and review (extends step 4; precedes stock step 5)

Skip this whole section when the ticket's `allowed_transitions` in
`orbit show <id>` (while claimed) does not list `submit`: the Board has no
review workflow, so follow the stock flow unchanged.

1. Implementer, after its final commit and a green verify run:
   `orbit submit <id> --by <by> --command "<test command>" --exit-code <code> --commit <sha> --file <path>...`
   (`--file` repeatable). Every ticket gets evidence, even when the exit code
   is non-zero. It then reports the branch and sha; it still does not run
   `orbit done`.
2. Reviewer, a separate subagent that receives the ticket id and nothing more.
   It reads `orbit show <id>` (evidence, acceptance criteria) and the diff, then
   records one of:
   - `orbit review <id> --by <reviewer> --verdict approve`
   - `orbit review <id> --by <reviewer> --verdict request-changes --reason "<what to fix>"`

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
5. `approve` closes the ticket, so stock step 8's `orbit done` is already
   satisfied for it; ticket merging (stock step 5) proceeds as before.
6. This per-ticket review replaces only the stock per-ticket review; the stock
   final `code-review` of the integration branch (stock step 7) still runs.

### Takeover: stale lease without losing work

When an implementer crashes or its lease lapses (`orbit prime` lists stale
claims), start a new implementer with the same ticket-id-only brief and a new
`<by>`. It runs `orbit claim <id> --by <by> --worktree --base <integration-branch> --steal`,
reads the latest checkpoint from the claim result or `orbit show <id>`, and
resumes at its `next` action. Existing `ticket/<id>` commits and the worktree
are reused, never reset; inspect `git status` and `git log` there and keep
uncommitted work. It then continues steps 2-4 above.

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
from the latest checkpoint exactly as in Takeover; the answer is read from
`orbit show <id>`, never pasted into the brief.

### Unchanged

Single-repo specs still produce one integration branch and one draft PR, and
steps 2, 3, 7, 8 and 9 (including the final `code-review`) follow the stock skill. Close tickets with `orbit done`
only at stock step 8, after the integration branch is merged.
<!-- END ORBIT INTEGRATION -->
