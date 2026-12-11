# Orbit

Orbit is a Git-native issue tracker and local work queue for coding agents. Its unit of work is an Issue stored as a human-readable file.

## Language

**Overlay**:
A skill Orbit ships beside a stock upstream skill (`overlays/<stock-skill>/SKILL.md`, installed as `orbit-<stock-skill>`) that says "follow the stock skill, except these steps" and swaps in Orbit features. Orbit never edits the upstream skill.
_Avoid_: fork, patch, plugin

**Upstream tested range**:
The half-open version range `[tested_from, tested_below)` of an upstream plugin (mattpocock-skills) that a profile's `[upstream]` table was tested against. `orbit doctor` and `orbit capabilities` warn when the installed version falls outside it.
_Avoid_: supported versions, compatibility matrix

**Issue**:
A single unit of work that one agent can claim and complete. An Issue may stand alone or group sub-issues as a Parent Issue.
_Avoid_: Task (pre-ADR-0022 name), ticket, bead, bean

**Slug**:
The Board's short name that prefixes every Issue ID, such as `teramigo` in `teramigo-32fdfd`. A Board has exactly one Slug at a time; `orbit slug show` reports it and `orbit slug migrate` rewrites every ID when the Board's identity changes.
_Avoid_: Project name, namespace

The Board may also accept legacy prefixes from imported Issues in `id.accepted_prefixes`; new Issue IDs continue to use the one primary Slug.

**Slug migration**:
An explicit, one-commit rewrite of every Issue and sub-issue ID from the Board's current prefix to a new Slug. It preserves random suffixes and rewrites structured `parent` and internal `links` targets, comment filenames, and Orbit comment headers. It never rewrites issue bodies, checkpoint text, comment text, Git history, or external links.
_Avoid_: Multi-prefix mode, alias table

**Sub-issue**:
An Issue that belongs to exactly one Parent Issue. A sub-issue is claimable and completable in its own right; it is not a checklist item.
_Avoid_: Child issue, checklist item, step

**Parent Issue**:
A role, not a kind: any Issue that has sub-issues. A Parent Issue's completion
depends on them, so an Issue can be a sub-issue and a Parent Issue at once.
_Avoid_: Epic (as a synonym for every Parent Issue), story

**Depth**:
How many `parent` hops an Issue sits below a top-level Issue: a top-level Issue is
depth 0, its sub-issue depth 1, that sub-issue's sub-issue depth 2.
_Avoid_: Level, nesting

**Issue Hierarchy**:
The Board setting `board.hierarchy`: the ordered levels of Issue types a
`parent` edge may cross. A child's type must sit on a strictly deeper level
than its parent's; the number of levels bounds the depth. Default:
`epic` > `story`/`task`/`bug` > `sub-task`.
_Avoid_: Max depth, nesting limit

**Close Candidate**:
A non-terminal Parent Issue with at least one sub-issue and no open sub-issues.
`orbit prime` reports Close Candidates. A Board's `[policy.close]` table may close
one automatically when its last descendant resolves (`auto`), report it with a
Comment (`suggest`), or leave it for an explicit `orbit done` (`off`, the default
when no close policy is configured).
_Avoid_: Completed parent, auto-close

**Type**:
The Issue type of an Issue, configured per Board under `board.types` (`epic`,
`story`, `task`, `bug`, `sub-task` by default; `board.default_type` picks the
default). The type decides where in the Issue Hierarchy the Issue may sit.
There is no separate structural kind: a child Issue is an Issue whose type
sits below its parent's, `sub-task` by default.
_Avoid_: Kind, category, label

**Component**:
An optional, single classification of where work primarily lands. Each Board defines its own Components; a Board that defines none accepts any short lowercase name. Component is shared metadata for filtering and agent routing; it is not personal or session-local state.
_Avoid_: Label, area tag, free-form tag

**Verification**:
Optional, concise checks or commands agents should run for an Issue, stored separately from narrative acceptance criteria in the body. Project-wide defaults live in [`docs/agents/project-guidance.md`](./docs/agents/project-guidance.md); Issue-level `verification` adds to or narrows those defaults.
_Avoid_: Acceptance criteria, comment, checkpoint

**Batch**:
A list of Issue operations that Orbit applies under one Board lock and publishes as one commit. Either every operation applies or none does.
_Avoid_: Transaction, script, bulk edit

**Source Key**:
An optional caller-chosen string that names an Issue in the system that asked for it. It is unique per Board; adding an Issue with a Source Key that already exists returns that Issue instead of creating another, so a retried add creates no duplicate.
_Avoid_: External ID, idempotency token, alias

**Project key**:
The Issue's sequential human handle, `PREFIX-N` such as `ORB-12`, allocated under the exclusive Board lock at creation and persisted in `keys.toml`. It resolves anywhere an Issue ID does — `orbit show ORB-12` works — but it is a handle, not the identity: the Issue ID (the file name) is immutable and never changes. Issues that predate keys have none.
_Avoid_: Issue ID, slug, issue number

**Key alias**:
A former project key recorded on an Issue's `key_aliases` when a Board sync re-keys it after a cross-clone key collision. An alias resolves only when no live key claims it, so the old key keeps reaching the Issue.
_Avoid_: Redirect, rename

**Property**:
Structured data that one tool attaches to an Issue under the tool's name, its owner. Orbit stores, returns, and shows it but never interprets it: a Property never affects Ready, Blocked, Claim eligibility, or Status, and it is never synchronized with a Remote Tracker.
_Avoid_: Metadata, custom field, namespace, extra

**Status**:
The stored lifecycle position of an Issue: a name defined by the Board's Workflow. Every Status belongs to a Status Category (`todo`, `active`, `done`, or `canceled`), which carries the derived semantics such as terminal and Ready eligibility.
_Avoid_: State, phase

**Workflow**:
The Board's declarative lifecycle definition in `config.toml`: named Statuses with categories, named Transitions between them, the initial Status, and exactly one Ready Status. Boards pick a shipped template (`minimal`, `standard`, `agentic`) or define `[workflow]` statuses and transitions directly.
_Avoid_: State machine, lifecycle config

**Status Category**:
The semantic bucket a Status belongs to — `todo`, `active`, `done`, or `canceled` — defined by the Workflow. Commands read the category, never the status name, to decide whether work is terminal, claimable, or closable.
_Avoid_: Status group, phase

**Transition**:
A named edge in the Workflow from one or more source Statuses to a target Status. `orbit show` lists the Transitions valid from the current Status as `allowed_transitions`; `orbit transition` runs one by name. A Transition into a closed Status records its Resolution on the Issue.
_Avoid_: Command, edge

**Resolution**:
The outcome a closing Transition records on the Issue — for example `completed` or `cancelled`. It is set when the Issue enters a `done` or `canceled` Status and cleared when it returns to an open Status.
_Avoid_: Close reason, result

**Priority**:
The stored ordering weight of an Issue: a name from the Board's ordered `board.priorities` list (`highest`, `high`, `medium`, `low` by default). Issues sort by the name's ordinal, so a Board can rename or reorder priorities.
_Avoid_: Rank, severity

**Label**:
A short lowercase string attached to an Issue for filtering or workflow state. A Label does not affect readiness unless it is a Hold Label.
_Avoid_: Tag, category

**Hold Label**:
A Label configured in `non_ready_labels` that makes an Issue not Ready while present. The defaults are `needs-triage`, `needs-info`, and `ready-for-human`.
_Avoid_: Blocked label, pause label

**Comment**:
An append-only, authored, timestamped note attached to an Issue.
_Avoid_: Note, message

**Link**:
A typed, directed edge stored in an Issue's `links`, pointing at another
Issue or at an external reference (`system:id`). Built-in link types include
`blocks`, `relates-to`, `duplicates`, and `waiting-on`; Boards may add custom
types. Links replaced the pre-ADR-0022 `depends_on`/`waiting_on` fields.
_Avoid_: depends_on, waiting_on, untyped edge

**Dependency**:
The readiness role of a `blocks` link: the linked Issue must reach a closed Status Category (`done` or `canceled`) before this Issue can become Ready; an open Dependency blocks it.
_Avoid_: Blocker, prerequisite, parent

**Ready**:

A condition of an Issue sitting in the Workflow's Ready Status — the one Status marked `ready` — with no Assignee, not Waiting, no Hold Label, no open Dependency, and no open descendant. Ready is derived, never stored.
_Avoid_: Unblocked, available, actionable

**Ready for a human**:
A condition of an Issue sitting in the Workflow's Ready Status with the `ready-for-human` Label, no Assignee, and no open Dependency: work meant for a person, who takes it with `orbit assign`. The Label keeps it out of the agents' Ready queue. Derived, never stored.
_Avoid_: Human-ready, human queue

**Needs a human**:
A condition of an open Issue that cannot advance until a person acts at some step: an unanswered Ask, a hold Status reached by Escalation, a Stale claim, or a `needs-triage` or `needs-info` Label. Each cause names the step the person must take. Derived, never stored.
_Avoid_: Blocked on human, waiting, needs attention

**Blocked**:
A condition of an Issue with at least one Dependency that is not in a closed Status Category. Blocked is derived, never stored.
_Avoid_: Blocked status, waiting

**Waiting**:
A condition of an Issue that cannot proceed because of something outside the dependency graph, such as a human decision, a credential, or a third party. Waiting is expressed as a `waiting-on` Link to an external reference, recorded separately from Status.
_Avoid_: Blocked, on hold

**Backlog**:
Issues parked by a deliberate decision: not started, not in the Ready Status, and not wanted yet. `defer` parks an Issue in the Backlog and `promote` returns it to Ready. The shipped Workflows store this as the `todo` Status. A parked Issue stays in the Backlog even when it is also Blocked.
_Avoid_: Todo (as a lane name), deferred, parked queue

**Pending**:
A condition of an open, not-started Issue outside the Backlog that cannot be claimed for at least one stated reason: Blocked, Waiting, or Needs a human. Each Pending Issue shows its reasons. Derived, never stored.
_Avoid_: Waiting (that is one reason), on hold, stuck

**Done**:
A Status in the `done` Status Category for an Issue whose work is complete. Counts as resolved for dependent Issues.
_Avoid_: Closed, complete

**Cancelled**:
A Status in the `canceled` Status Category for an Issue that was abandoned without completing its work. Counts as resolved for dependent Issues. The shipped templates name it `cancelled`; custom Workflows may use any name in the `canceled` category.
_Avoid_: Deleted, closed, wontfix

**Assignee**:
The human or agent identity responsible for an Issue. An assignee may hold a Lease or none — `orbit assign` sets one without a lease, which is how humans take work.
_Avoid_: Claimant, owner, holder

**Identity Kind**:
Whether an assignee is a `human` or an `agent`. Informational only; the lease, not the kind, decides claim semantics.
_Avoid_: Role, type

**Reporter**:
The identity that created an Issue, recorded at creation and never changed.
_Avoid_: Author, creator, submitter

**Claim**:
Taking responsibility for an Issue as its assignee together with a fresh Lease. Repeating a claim by the current assignee renews the lease; `--steal` takes over another assignee's lease.
_Avoid_: Assignment, lock, reservation

**Lease**:
The time window during which a claim's lease is valid; extended by heartbeat. An assignee without a lease cannot heartbeat.
_Avoid_: Timeout, TTL

**Checkpoint**:
The assignee's latest handoff note on an Issue: current progress, the next useful action, and any blocker. A Checkpoint survives release, takeover, and reopen, never affects readiness or Claim eligibility, and stays as archived history after the Issue is done or cancelled.
_Avoid_: Status update, progress log, assignment note

**Stale**:
A condition of an Issue whose assignee's Lease has expired but the assignment has not been released. A Stale Issue is not Ready; it can be released or stolen, and the previous assignee can still record a Checkpoint until takeover.
_Avoid_: Expired claim, abandoned

**Takeover**:
Replacing a claimed Issue's Assignee with a new one while keeping its Status
and Checkpoint. The new Assignee may take a fresh Lease (`claim --steal`) or
none (`assign`). The Board view offers Takeover only on Stale Issues.
_Avoid_: Heal, recover, unlock, reset

**Scheduler strategy**:
An opt-in rule that reorders or constrains the `orbit ready` queue, selected per call with `--strategy` or for the Board with `scheduler.strategy`: `default` keeps priority/age order, `critical-path` claims work that unblocks the longest dependency chain, `touches` refuses a claim whose declared `touches` Property paths overlap another assignee's, `capability` prefers Issues matching the agent's `[scheduler.capabilities]`, and `wip` caps how many Issues one agent may hold.
_Avoid_: Priority, triage order

**Agent**:
A process that reads and mutates Issues on behalf of a developer.
_Avoid_: Worker, bot, client

**Board**:
The versioned store of Issues and configuration shared by its member
Repositories. A Board may have no Repository, one, or many, and grows from one
to many without changing kind. A Board in the home folder serves as a personal
Board for any directory that has no closer one.
_Avoid_: Database, store, project, Workspace, Global Board

**Repository**:
A Git repository that is a member of a Board. A Repository joins either by
living inside the folder that holds the Board's Orbit folder, or by being added
explicitly from elsewhere. Every worktree of a Repository is that same
Repository, wherever the worktree lives. An Issue belongs to at most one Repository: an Issue
without one is Board-wide, such as an epic spanning Repositories, and a sub-issue
may belong to a different Repository than its Parent Issue. A Repository may name
one Remote Project where its new Issues are published.
_Avoid_: Linked Repository, project, submodule, workspace member

**Orbit folder**:
The `.orbit/` folder that anchors a Board. Orbit finds a Board by finding the
nearest Orbit folder at or above the current directory, crossing Git
boundaries. It holds the Board folder and the Board cache, or a pointer to the
Board folder when that folder is visible.
_Avoid_: Workspace root, data directory, hidden worktree

**Board folder** (DIR):
The folder that holds the Board's `config.toml`, `tasks/`, and `comments/`. It
is `.orbit/board` by default, or a visible folder with a chosen name, such as
`board/`, next to the Orbit folder. The Board folder keeps its own history,
separate from every code repository: Issue changes never enter code branches or
code pull requests.
_Avoid_: Orbit folder, data directory, storage mode

**Board host**:
The one Git repository whose remote stores a Board's history. A Board has no
Board host (the default: its history never leaves the machine) or exactly one,
which may be one of its Repositories or another repository. The host can be set,
changed, or cleared later; clearing it never deletes the history already stored
there. A Repository can host at most one Board, and cloning a hosted Repository
lets a teammate join that Board instead of creating a second one. Being hosted
is independent of having a Remote Tracker.
_Avoid_: Tracked Board, synced Board, published Board

**Board cache**:
The rebuildable, never-versioned local data in the Orbit folder: the Repository
inventory from the last explicit refresh and the Remote Issue catalog. It is a
snapshot; nothing polls or rescans it, and deleting it loses nothing a refresh
cannot rebuild.
_Avoid_: Board, issue store, Workspace cache

**Board view**:
The kanban rendering of one Board in a web browser, one card per Issue across
all member Repositories. Columns, left to right: Backlog, Pending, the Ready
Status, each `active` Status, then the closed ones.
Moving a card
between columns runs a Transition; the Board view is a front door onto the
Board, never a second copy of it.
_Avoid_: Dashboard, web UI, kanban app, ticket board

**Deck**:
A Parent Issue's card in the Board view with the sub-issues that share its lane
piled beneath it, drawn only while the viewer has Decks turned on. Sub-issues in
other lanes stay loose cards there. A Deck is a display grouping only: every
Issue in it keeps its own Status, claim, and moves, and a Deck never hides that
one of its Issues needs a human or is Stale.
_Avoid_: Stack, pile, group, epic group

**Closed window**:
How far back the Board view draws closed Issues, measured from each Issue's
`resolved_at`. A duration (`24h`, `3d`, `1w`, `30d`) or `all`. The Board sets a
team default (`[board_view] closed_window`, built-in `14d`); each viewer can
override it with the **Completed within:** picker, return with **Use team default**,
and may pick an absolute date range kept in the URL for reload and browser
history (never in localStorage). It is a display filter only: hidden closed Issues still count in
rollups, Blocked-by lists, and Ready logic.
_Avoid_: Retention, archive threshold, history limit

**Resolved at**:
The time an Issue last entered a `done` or `canceled` Status from a non-closed
one. Moving between closed Statuses keeps it; `reopen` clears it. Issues closed
before it existed fall back to `updated_at`.
_Avoid_: Closed date, completed at

**Remote Tracker**:
An external issue tracker a Board may connect to, such as GitHub Issues, GitLab,
Linear, or Jira. Orbit is local-first: a Board works fully without one, and
connecting is an explicit opt-in. Orbit talks to every Remote Tracker in Orbit's
own vocabulary; each tracker's terms stay at its boundary.
_Avoid_: Provider, backend, integration, remote

**Remote Project**:
The container of Remote Issues in a Remote Tracker that a Board is connected to:
a GitHub repository, a GitLab project, a Linear team, or a Jira project. A Board
may connect to several Remote Projects, on the same or different Remote Trackers.
_Avoid_: Remote repository, linked repository

**Remote Issue**:
An item in a Remote Project, known to the Board as a cached summary. It is not a
Issue, is never claimable, and stays outside the Board until an explicit import
creates or links an Issue. Its full content is fetched on demand when inspected.
_Avoid_: Issue, claimable Issue

**Remote Issue catalog**:
The rebuildable local cache of Remote Issue summaries for a Board's Remote
Projects. Refresh is explicit; a Remote Project whose refresh fails keeps its
previous snapshot, marked stale. Detached summaries are archived, never
claimable, and excluded from normal listing.
_Avoid_: Board, Issue list, mirror

**Mapped field**:
An Issue field that a given Remote Project can represent, and that therefore takes
part in sync. Which fields are mapped depends on the Remote Tracker and how the
Remote Project is configured; every other field stays local-only and is never
published or overwritten.
_Avoid_: Capability, synced field

**Linked Issue**:
An Issue actively paired with one Remote Issue by its stable identity. A new import
copies the Remote Issue's Mapped fields; linking an existing Local Issue keeps its
Orbit values and previews differences. Orbit owns the Issue's fields and
lifecycle; the Remote Issue changes only through an explicit sync or an enabled
**Auto-push**.
_Avoid_: Remote Issue, mirrored Issue

**Auto-push**:
An opt-in Board policy that publishes a Linked Issue's changed Mapped fields to
its Remote Issue after a local mutation. Auto-push is push-only: it never pulls,
never resolves a conflict by overwriting, and never creates a Remote Issue for an
existing Local Issue.
_Avoid_: Auto-sync, bidirectional sync, mirror

**Local Issue**:
An Issue not paired with any Remote Issue. Every Issue on a Board without a Remote
Tracker is a Local Issue. A detached Linked Issue becomes a Local Issue without
losing its Issue data and keeps Remote provenance.
_Avoid_: Unlinked Issue

**Remote provenance**:
The retained Remote Issue identity and last sync baseline on a Local Issue after
detach. It is not an active link, does not sync, and cannot be replaced by import
or export. Reattach previews the exact Remote Issue and its sync plan before
confirmation.
_Avoid_: Active link, inactive GitHub provenance

**Legacy layout**:
A Board stored anywhere other than a Board folder under an Orbit folder: a Board
directly in `.orbit/` (including the former `~/.orbit` Global Board), the hidden
worktree at `<git-common-dir>/orbit/board`, `<anchor>/board`, or
`<anchor>/.board`. A Legacy layout resolves only with a `LEGACY_LAYOUT`
warning; Board commands then refuse with `BOARD_NOT_MIGRATED` until a one-time
`orbit migrate` converts it to the current layout.
_Avoid_: Old mode, compatibility board

**Profile**:
A declarative TOML document that translates a plugin's vocabulary onto a Board:
its `requires`/`optional` Capabilities, a minimum contract version, a Workflow
template or custom `[workflow]`, hold and role names, vocabulary mappings, and
optional `board.*` overrides. `orbit setup <plugin>` resolves a Profile from the
shipped built-ins, `profiles/<name>.toml` in the Board, the Orbit folder, the
repository, `~/.config/orbit/profiles/`, or an explicit path, negotiates its
requirements, and applies it to `config.toml` idempotently. A Profile never adds
code.
_Avoid_: Preset, theme, plugin binary

**Applied Profile**:
The `[[profiles]]` record a Profile leaves in `config.toml`: its name, source,
minimum contract, required and optional capabilities, holds, roles, and
vocabulary. `orbit doctor` re-checks the record's requirements against the
running binary and reports `PROFILE_UNMET` when they are not met;
`orbit capabilities` lists applied profile names.
_Avoid_: Installed plugin, profile state

**Policy rule**:
A `[[policy.rules]]` entry in `config.toml` (or contributed by an applied
Profile) that guards Workflow transitions: required fields, required evidence
Properties, a WIP limit, a max-attempts cap, reviewer/assignee distinctness, a
readiness lint that also gates `ready` and `claim`, and post-functions that add
labels or Properties after a governed transition. Rules scope by transition,
target Status, Issue type, labels, and applied profiles; a violation fails the
operation with `POLICY_VIOLATION`.
_Avoid_: Guard clause, hook, validator function

**In Review**:
The `active`-category Status the `submit` transition lands on in the shipped `standard` and `agentic` Workflows. Work sits there until `orbit review` records an `approve` (closing the Issue) or `request-changes` (returning it to the author) verdict.
_Avoid_: Pending review, QA

**Review evidence**:
The structured proof `orbit submit` records on the `evidence` Property: commands with their exit code, the verified commit, touched files, and an optional note, each stamped with the submitter. `[policy]` `require_properties` rules can demand it before work enters review.
_Avoid_: Test output dump, logs

**Ask**:
An open question recorded on the `orbit` Property's `ask` entry by `orbit ask`, carrying the question, asker, and the Status to return to. An unanswered Ask blocks readiness, `claim`, `done`, and every transition except `answer` (`ASK_OPEN`) until `orbit answer` records the reply; when the Workflow's `ask` edge allows, the Issue also moves to the `needs_human` hold.
_Avoid_: Comment, blocker

**Escalation**:
Routing an Issue to a hold Status for human attention: `orbit ask` moves it to `needs_human` (or the Workflow's `ask` target), an agent's `escalate` transition lands on `needs_decision` in the `agentic` template, and a `request_changes` verdict whose only `[policy]` violations are `max_attempts` reroutes through `escalate` and records `orbit.escalation`.
_Avoid_: Blocked (a derived waiting condition), priority change

**Capability**:
A named feature an Orbit binary provides — `workflow`, `issue-types`,
`hierarchy`, `priorities`, `links`, `components`, `properties`, `external-id`,
`assignee`, `reporter`, `lease`, `keys`, `idempotency`, `batch`, `policy`,
`remote`, `workspace`, `mcp`, `setup`, `profiles`, `doctor`, `scheduler` — reported by
`orbit capabilities` and negotiated by Profiles through `requires`/`optional`.
_Avoid_: Feature flag, module (modules are Board-enabled subsystems)

**Change feed**:
The named events (`issue.created`, `issue.transitioned`, `issue.commented`,
`board.changed`, ...) that `orbit changes` and `orbit history` derive by
replaying the Board folder's Git history, oldest commit first. Every meaningful
Board mutation lands as one `orbit: <verb> <id>` commit, so the feed survives
Board-host merges across clones. `orbit changes --since <cursor>` returns only
events from commits newer than the cursor.
_Avoid_: Audit log, webhook stream, event store

**Board event**:
One entry of the Change feed: a kind, the Issue it touched (when any), the
actor, a trace id (the producing commit, shared by every event that commit
emitted), the commit itself, and kind-specific detail such as a status
transition's `from`/`to`.
_Avoid_: Notification, log line

## Compatibility vocabulary

Orbit's unit is the **Issue**; neighboring tools use overlapping words. An
issue in a Remote Tracker is a Remote Issue until explicitly imported:

- **Beads Issue** = Issue
- **GitHub, GitLab, Linear, or Jira Issue** = Remote Issue; after import, its linked Orbit work is an Issue
- **Sub-issue** = sub-issue, created with `--parent`
- **Epic** or **spec** = top-level Issue with `type: epic`
- **Task** / **SubTask** = pre-ADR-0022 names for Issue and sub-issue

The `epic` label is legacy. Orbit does not infer `type: epic` from it, and
`--exclude-label epic` still works for boards created before the Type field.

See [ADR 0022](./docs/adr/0022-issue-model-and-platform-architecture.md), which
supersedes [ADR 0009](./docs/adr/0009-keep-task-vocabulary.md): the platform rebuild
makes **Issue** the canonical vocabulary, with Issue types and a configurable
hierarchy replacing Task/SubTask. [ADR 0010](./docs/adr/0010-structural-type-field.md)
records the earlier Type field.

## See also

- [`SPEC.md`](./docs/SPEC.md) for behavior, commands, and the JSON contract.
- [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) for the component map, state machine, command flow, and sequence diagrams.
- [`docs/adr/0009-keep-task-vocabulary.md`](./docs/adr/0009-keep-task-vocabulary.md) for the Task/Issue naming decision (superseded by ADR 0022).
- [`docs/adr/0022-issue-model-and-platform-architecture.md`](./docs/adr/0022-issue-model-and-platform-architecture.md) for the platform rebuild: Issue vocabulary, workflow, keys, and layering.
- [`docs/adr/0010-structural-type-field.md`](./docs/adr/0010-structural-type-field.md) for the Type field.
- [`docs/adr/0012-orbit-folder.md`](./docs/adr/0012-orbit-folder.md) for the Orbit folder, storage modes, discovery, and legacy migration.
- [`docs/adr/0013-claim-checkpoints.md`](./docs/adr/0013-claim-checkpoints.md) for checkpoint storage and lifecycle.
