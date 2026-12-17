<!-- BEGIN ORBIT INTEGRATION (managed by orbit setup) -->
## Orbit issue tracking

Orbit is the issue tracker for this project. Use the `orbit` CLI; never edit task files or YAML frontmatter directly.

From any member Repository, these commands resolve the shared Board across the Git boundary. Issues, dependencies, and claims are shared across its Repositories.

- `orbit ready --claim --by <agent>` claims the highest-priority ready Issue atomically.
- `orbit claim <id> --by <agent> --worktree` claims one Issue and creates `.worktrees/<id>` on `ticket/<id>` in the Issue's Repository; `--base <ref>` starts the branch at that ref, for example a spec's integration branch.
- `orbit assign <id> --to <name>` assigns an Issue to a person or agent without a lease.
- `orbit heartbeat <id> --by <agent>` extends the lease while you work.
- `orbit checkpoint <id> --by <agent> --progress "..." [--next "..."] [--blocker "..."]` records a handoff that survives release and takeover.
- `orbit done <id> --by <agent> --comment "..."` completes it and records the note with the status change; `orbit cancel <id> --by <agent>` abandons it.
- `orbit add "title" -p high` creates work; `orbit depend <id> <dep-id>` adds a blocker.
- `orbit add "title" --parent <id>` creates a child Issue. Issue types and the parent hierarchy are configured per Board under `board.types` and `board.hierarchy` (default: `epic` above `story`/`task`/`bug` above `sub-task`); a child must sit below its parent in the hierarchy, `--parent` without `--type` files a `sub-task`, and the parent waits for every descendant to resolve.
- Never use `done --force` or `cancel --force` on a parent with open sub-issues; it cancels them.
- Use `--type epic` or `--exclude-type epic` on `orbit ready` or `orbit list` to find or skip spec/epic containers. `--exclude-label epic` remains for legacy boards.
- Use `orbit tree <id>` to inspect one epic/spec with its sub-issues and blockers.
- Inside a member Repository, `orbit ready` and `orbit list` scope to it plus Board-wide Issues; `--all` widens to the whole Board.
- `orbit depend <id> <dep-id>` links work; cycles and unfinished dependencies are rejected.
- `orbit show <id>` reads the full body and acceptance criteria.
- Use `orbit label add/remove` for triage labels and `orbit comment add/list` for durable notes.
- `orbit batch --file plan.json` applies many changes in one commit, all or none; per-operation `key`/`if_version` make retries safe.
- Pass `--if-version <updated_at>` (from `orbit show`) on a mutation to fail with a retryable `VERSION_CONFLICT` on stale reads, and `--idempotency-key <key>` so a retry returns the first result instead of reapplying.
- Run `orbit prime` at session start for ready work, stale claims, and counts.
- `orbit list` prints a table for humans; parse `--json` in automation. `orbit ready`, `orbit search`, `orbit digest`, and `orbit tree` print compact summary lines; `list`/`search` page with `--limit`/`--cursor`.

Parse the JSON envelope: `ok`, `data`, `error.code`, and `error.retryable`. If a command returns `LOCKED`, retry after a short backoff. Never infer state from prose.
<!-- END ORBIT INTEGRATION -->

## Worktrees for Orbit tasks

Implement every Orbit task in a dedicated git worktree — never in the main
checkout, so parallel agent sessions and reviews stay undisturbed.

1. Claim the task and create its worktree in one step:

   ```bash
   orbit claim <task-id> --by <agent> --worktree
   ```

   This creates `.worktrees/<task-id>` on branch `ticket/<task-id>` in the
   Task's Repository, based on the repository's default branch — or on
   `--base <ref>` when the task belongs to a spec's integration branch.
   `.worktrees/` is gitignored.
2. Do all work — edits, builds, tests, commits — inside `.worktrees/<task-id>`.
   `orbit` commands resolve the shared board from inside the worktree.
3. Commit, push, and open the PR from the `ticket/<task-id>` branch.
4. Keep the worktree while review is pending; after merge or `orbit done`,
   remove it with `git worktree remove .worktrees/<task-id>`.


## Documentation

Always update the documentation after committing a change that affects behavior,
output, configuration, or workflow. A commit is not finished until the docs
describe what the code now does.

- Review `README.md`, `AGENTS.md`, and every document in `docs/` after every
  commit and update anything the change made stale.
- Update CLI `--help` text, generated setup templates, and examples when the
  CLI or agent workflow changes.
- If the code commit is already made, create an immediate follow-up docs commit.
  Do not leave `main` describing the previous behavior.
- Pure internal refactors with no user-visible effect do not need docs, but say
  so explicitly when closing the work.

## Agent skills

### Issue tracker

Orbit local CLI tracker; see `docs/agents/issue-tracker.md`.

### Triage labels

Canonical five roles plus `bug`/`enhancement`; see `docs/agents/triage-labels.md`.

### Domain docs

Single-context; see `docs/agents/domain.md`.

### Layout and work tracking

Single repo, worktree isolation; see `docs/agents/layout.md`. Claims, checkpoints and questions are recorded in Orbit; see `docs/agents/work-tracking.md`.
