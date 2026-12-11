## Orbit

We use Orbit, a Git-native issue tracker. Issues and Board configuration live in a standalone Git repository at `<anchor>/.orbit/board`, shared by member Repositories and their worktrees. Commands discover the Board through member links and ancestor folders, including the main checkout of a worktree. A Board in the home folder is found when that folder is an ancestor; `--dir <path>` or `ORBIT_DIR` selects one explicitly. `orbit doctor` explains discovery problems.

Orbit records Issues and their relationships. The calling tool or skill decides the work breakdown, implementation, review process, and publication timing. `orbit capabilities --json` reports the available features and Board workflow; `orbit show <ID> --json` reports an Issue's `allowed_transitions`.

Full command details, flags, configuration, and examples are in the [Orbit command reference](https://github.com/rcmendes/orbit/blob/main/docs/commands.md).

## Conventions

- **Create:** `orbit add "Title" -p high --json`. The Board workflow determines the initial Status and available Issue types.
- **Read:** `orbit show <ID> --json` returns the Issue body, labels, relationships, comments, and allowed transitions. Commands accept an Issue ID or project key.
- **List:** `orbit list --json` lists Issues; `orbit ready --json` lists claimable work. Parse `data.issues`; member Repository scope includes Board-wide Issues, and `--all` widens it to the whole Board.
- **Sub-issue:** `orbit add "Title" --parent <PARENT_ID> --json` records parentage when the calling tool supplies a parent. The Board's type hierarchy controls valid parent/child types; a parent waits for its open descendants.
- **Blocking:** `orbit depend <ID> <DEP-ID>` records a Dependency when the calling tool supplies a blocker. The first Issue waits for the second to close; this is separate from parentage.
- **Count open blockers:** `orbit tree <ID>` shows sub-issues and Dependencies; `orbit ready --json` reports each Issue's `blocking` list.
- **Comment:** `orbit comment add <ID> --body "..." --by <agent>` appends a note; `orbit comment list <ID>` reads the thread.
- **Close:** `orbit done <ID> --by <agent> --comment "..."` or `orbit cancel <ID> --by <agent>`; the note is recorded with the status change. Merging a PR does not close an Orbit Issue automatically.

Never edit task frontmatter directly; it bypasses validation, leases, and the Board lock. JSON commands return an envelope: check `ok`, then read `data` or `error.code` and `error.retryable`.
- `orbit list` prints a table for humans; the `ISSUE` column is `-` for a Local Task, `#N` for a Linked Task, and `~#N` for detached provenance. Filter with `--linked` or `--local`; parse `--json` in automation. `orbit ready`, `orbit search`, `orbit digest`, and `orbit tree` print compact summary lines; `list`/`search` page with `--limit`/`--cursor`.

## When a skill says "publish to the issue tracker"

Create an Issue with the title, body, and triage role supplied by the calling skill. For example, work ready for an agent and work needing evaluation can be recorded as:

```bash
orbit add "<title>" -p high --label ready-for-agent --body-file - --json
orbit add "<title>" --label needs-triage --body-file - --json
```

Feed the Markdown body on stdin and read the new Issue ID from `data.id`. These are alternative examples. On a fresh Board with the standard workflow, the first Issue appears in `orbit ready`; the second is held by its `needs-triage` label. A `ready-for-agent` label does not override an open Dependency, an Assignee, or another hold.

If the calling skill provides a parent, add `--parent <PARENT_ID>` and an Issue type allowed by the Board's hierarchy. If it provides blockers, use `orbit depend <ID> <DEP-ID>` for each Dependency. Parentage and Dependencies are independent, and no parent or batch is required for a standalone Issue.

Triage roles are labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, and `wontfix`. Use `--label` when creating an Issue, or `orbit label add/remove` later. When replacing a role, remove the previous role's label as well. See [triage-labels.md](./triage-labels.md). Issue types and category labels are separate Board metadata.

## When a skill says "fetch the relevant ticket"

```bash
orbit show <ID> --json
```

The result includes the Issue body and acceptance criteria, comments, parent, Dependencies, and allowed transitions. `orbit list --all --include-closed --json` can locate Issues across the Board. `orbit ready --json` filters to unassigned Issues in the workflow's Ready Status with no open Dependency, open descendant, unanswered Ask, or hold label.

## Wayfinding operations

When a calling skill uses a map, Orbit can represent it as a Parent Issue labelled `wayfinder:map`; map membership is the parent edge. The skill decides the map and its children.

- **Map:** `orbit add "Wayfinder: <destination>" --label wayfinder:map --body-file - --json`. Find maps with `orbit list --label wayfinder:map --json`.
- **Child ticket:** `orbit add "<child title>" --parent <map-id> --label wayfinder:task --body-file - --json`. Other labels a calling skill can supply include `wayfinder:research`, `wayfinder:prototype`, and `wayfinder:grilling`; choose types allowed by the Board hierarchy.
- **Blocking:** `orbit depend <task-id> <dependency-id>` records a Dependency between children.
- **Frontier query:** `orbit ready --parent <map-id> --json` returns claimable children; `orbit list --parent <map-id> --json` also includes children that are not Ready.
- **Claim:** `orbit claim <id> --by <agent>` takes one Issue with a lease; `orbit ready --parent <map-id> --claim --by <agent>` selects and claims one ready child atomically.
- **Resolve:** `orbit done <id> --by <agent>` or `orbit cancel <id> --by <agent>` closes a child. Once all descendants are resolved, the parent is a Close Candidate; Board closing policy determines whether it closes automatically or awaits an explicit close.

## Native tracker features

These operations are available to tools and skills as needed. Board workflow and policy determine which transitions are valid; none of these features requires a particular skill or work breakdown.

- Claims: `orbit claim <ID> --by <agent>` takes a lease, `orbit heartbeat <ID> --by <agent>` renews it, and `orbit release <ID> --by <agent>` releases it. `--worktree` on claim prepares an isolated checkout; `--base <ref>` selects its starting commit. A `CLAIM_WORKTREE_FAILED` error means the claim remains active and preparation can be retried.
- Handoffs: `orbit checkpoint <ID> --by <agent> --progress "..." --next "..."` stores context that survives release and takeover, without affecting readiness.
- Evidence and review: `orbit submit <ID> --by <agent> --command "<verification command>" --exit-code 0` records verification evidence. `orbit review <ID> --verdict approve` or `--verdict request-changes --reason "..."` records a review and runs the corresponding Board transition.
- Questions: `orbit ask <ID> "<question>" --by <agent>` records an unanswered Ask that prevents readiness; `orbit answer <ID> "<answer>" --by <agent>` records the response. Workflow and policy control the resulting Status.
- Atomic changes: `orbit batch --file <path> --dry-run --json` previews a set of operations; omitting `--dry-run` applies the set all-or-none. Batch is optional. Source Keys, `--if-version`, and `--idempotency-key` support safe retries and concurrent callers; see the command reference for their distinct contracts.
- Queries and audit: `orbit digest --json` summarizes Issues, `orbit changes --json` reads the Board change feed, and `orbit history <ID> --json` reads one Issue's history.
- Relationships and tool data: `orbit link add <ID> --type relates-to --to <other-id>` records a typed relation. `orbit property set` stores a tool-owned JSON object on an Issue; Properties do not themselves alter readiness.
- Metadata triage: `orbit triage context <ID> --json` reads allowed metadata and guidance; `orbit triage review <ID> --proposal-file <path> --json` previews a proposal; `orbit triage apply <ID> --proposal-file <path> --approve --json` applies an approved proposal to Orbit. These commands do not verify the reported problem or choose an implementation process.
