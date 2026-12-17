//! Long descriptions and examples printed by `orbit <command> --help`.
//!
//! The one-line summaries live as doc comments on the `Command` variants in
//! [`crate::cli`]. Everything here is attached as `long_about` or
//! `after_long_help`, so `-h` stays compact while `--help` explains the
//! semantics and shows copy-pasteable usage.

pub const ROOT_LONG: &str = "\
Orbit is a Git-native issue tracker for humans and coding agents. It keeps every
Issue as a Markdown file on a dedicated Git branch and serves it through this CLI.
Writes are serialized by one lock and published atomically, so several agents
can share a Board without a database server.

Run `orbit init` once per repository or Board anchor folder, then let agents take work
with
`orbit ready --claim`, hold it with `orbit heartbeat`, record a handoff with
`orbit checkpoint`, and finish it with `orbit done`. Every command accepts --json
and then prints exactly one JSON object on stdout.

Board discovery order: --dir or ORBIT_DIR, then the repository link pointer,
then the nearest .orbit walking up across Git boundaries, then the same walk
restarted from a worktree's main checkout, then nothing. A Board in the home
directory is an ordinary Board found by that walk; run `orbit init` in ~
to create or reuse it at ~/.orbit/board. There is no --global flag.

Run `orbit init <ANCHOR>` once on a folder that holds several repositories;
child repositories discover the Board across their Git boundary, and init
merges any child Boards it finds, keeping the children on disk as backups.
Repositories outside the anchor join with `orbit repo add`.";

pub const ROOT_EXAMPLES: &str = "\
Typical agent loop:
  orbit init
  orbit add \"Build the CLI router\" -p high --label ready-for-agent
  orbit ready --claim --by claude
  orbit heartbeat orb-a7b2c9 --by claude
  orbit checkpoint orb-a7b2c9 --by claude --progress \"Parser done\" --next \"Wire the CLI\"
  orbit done orb-a7b2c9 --by claude --comment \"Implemented and verified\"

Inspect work without changing it:
  orbit ready --limit 5
  orbit show orb-a7b2c9 --json
  orbit list --status in_progress --assignee claude

Change a Board's Issue-ID prefix:
  orbit slug show
  orbit slug migrate atlas --dry-run";

pub const BOARD_MIGRATE_LONG: &str = "Convert a pre-ADR-0019 Board into a standalone Board folder. Previews by default; --apply converts legacy layouts and worktree-mode Boards, rewrites github: links to remote:, [github] to remote project entries, repo:* labels to the repository field, and seeds board.components, in one commit.";

pub const BOARD_MIGRATE_EXAMPLES: &str = "\
Examples:
  # Preview the migration without writing anything
  orbit migrate

  # Convert the Board in place, preserving Issue history in one commit
  orbit migrate --apply

  # Migrate a specific Board directory
  orbit --dir ~/src/acme/.orbit migrate --apply";

pub const MODEL_MIGRATE_LONG: &str = "Convert a pre-ADR-0022 Board's Issues to the Issue model. Previews by default; --apply rewrites config.toml, every Issue file, and keys.toml in one validated commit: legacy status names map onto the Board workflow (todo becomes the Ready status), numeric priorities become Priority names, depends_on/waiting_on/claimed_by rewrite to links/assignee/lease, area/repo/annotations move to component/repository/properties, parented default-type Issues become sub-issues, and every Issue receives a sequential project key. Run `orbit migrate` first when the Board still uses a pre-ADR-0019 layout.";

pub const MODEL_MIGRATE_EXAMPLES: &str = "\
Examples:
  # Preview the model migration without writing anything
  orbit migrate model

  # Rewrite the Board to the Issue model in one commit
  orbit migrate model --apply

  # Migrate a specific Board directory
  orbit --dir ~/src/acme/.orbit migrate model --apply";

pub const INIT_LONG: &str = "\
Creates or reuses a Board. Every Board is its own Git repository on branch
`orbit` (ADR 0019). In a Git working tree, the default Board is the hidden
./.orbit/board folder inside the repository's Orbit folder, with the rebuildable
cache at ./.orbit/cache; the Orbit folder is hidden through .git/info/exclude.
Outside a Git working tree, the current directory is a Board anchor and the
Board is <ANCHOR>/.orbit/board; member Repositories are discovered below it.
The cache lives at <ANCHOR>/.orbit/cache and merged child Boards are kept as
backups under <ANCHOR>/.orbit/backups. A positional path or --dir/ORBIT_DIR can
name an anchor; an explicit Board directory remains accepted for existing
Boards. A path that is an existing Git working-tree root,
including `.`, means \"initialize here\" and uses that checkout's ./.orbit/board
(or the main checkout's from a linked worktree). Any other directory inside a
repository becomes a visible Board folder anchored by the repository's
.orbit/board pointer file; outside Git it is anchored by a sibling .orbit
folder. Pass --visible[=NAME] to choose a visible folder (default name
`board`) instead of the hidden layout, and --host[=REPO|URL] to set the
Board's host — a member Repository name/path or git URL whose remote stores
the Board's `orbit` branch; an existing host branch with a different Slug is
refused. A non-empty Board directory is refused with CONFIG_ERROR.

Inside an anchor folder, child repositories find the Board across their Git
boundary and need no `orbit repo add`. Repositories outside it can join with
`orbit repo add`. When init runs on an anchor that contains child Boards, it
previews and merges them: Issue IDs are preserved, child prefixes move to
id.accepted_prefixes, imported Issues record their Repository, and the child
Boards stay on disk as backups. Before importing, init checks every child for
Issue collisions; a collision leaves imports untouched. Retrying accepts Issues
already imported with their Repository attribution. Publication is atomic per
file; an interrupted import can leave partial results. An existing child Board
or an unrecognized .orbit layout is reported; init does not shadow or discard it. A
pre-ADR-0019 Board is refused with BOARD_NOT_MIGRATED; run `orbit migrate` to
convert it.

Init refuses to create a second repository-local Board: a link, an ancestor
.orbit, the main checkout's .orbit, or a legacy Board is reported before
anything is written.

The slug comes from the anchor or Board directory name. A home-directory
Board uses orb with a warning. Pass --slug to choose it explicitly. Re-running preserves
the stored prefix; an empty Board can change it, and a populated Board returns
SLUG_LOCKED pointing at `orbit slug migrate`.

Init then detects installed coding-agent harnesses (Claude Code, Cursor, Codex,
OpenCode, and Devin) and writes only the integrations that apply. Matt Pocock skills are
a separate compatibility integration and are not part of init harness detection.
Files carry a managed marker, so re-running reconciles integration instead of
failing. A hand-written docs/agents/issue-tracker.md without the marker is
reported as skipped and left alone. In a terminal, init asks which harnesses to
wire; without a terminal it writes no agent files and prints the `orbit setup`
hint. A preview (`--print`) uses detection to show what would change but never
prompts and never writes. Use --agents all, none, or a comma-separated list to
select harnesses without a prompt.

Every run prints a numbered summary of the Board, the coding-agent integration,
and the `orbit doctor` verification step, followed by the next commands.
`--print` shows the same summary in future tense and includes the generated
file contents.

MCP configurations record the absolute path of the running binary by default, so
GUI-launched editors do not need Orbit on PATH. Pass --portable-mcp to write the
bare `orbit` command instead; every editor or agent that launches the MCP server
must then find Orbit on its PATH. Generated configurations never record the
Board path; they rely on discovery or on --dir/ORBIT_DIR.";

pub const INIT_EXAMPLES: &str = "\
Examples:
  # Create a repository-local .orbit/board, or a Board anchored outside Git
  orbit init

  # Create a Board for the repositories under ~/src/acme, merging child Boards
  orbit init ~/src/acme

  # See every Board and agent file that would change, without writing
  orbit init --print

  # Choose the Issue-ID prefix explicitly
  orbit init --slug teramigo

  # Create the Board only; skip agent integration
  orbit init --agents none

  # Write the portable `orbit` command and rely on the editor's PATH
  orbit init --portable-mcp

  # Record an explicit absolute binary for GUI-launched editors
  orbit init --mcp-bin /usr/local/bin/orbit";

pub const REPO_LONG: &str = "\
Manage the Board's member Repositories. A Board has zero or more member \
Repositories: Git repositories discovered under the folder that anchors the \
Board, plus Repositories added explicitly. Issues record their Repository in \
the optional `repository` frontmatter field; `orbit add` fills it from the current \
Repository automatically.";

pub const REPO_EXAMPLES: &str = "\
Examples:
  orbit repo list --json
  orbit repo add ../api --name api
  orbit repo remove api
  orbit repo refresh --json";

pub const SLUG_LONG: &str = "\
A Board stores one slug as the literal `id.prefix` with a trailing dash, and every
Issue ID starts with it. This command inspects that identity or migrates it.

`slug show` is read-only. `slug migrate` is the explicit escape hatch for a
populated Board: it keeps every random suffix, rewrites Issue and sub-issue IDs plus
`parent` and `depends_on`, renames comment files and their Orbit header, updates
`id.prefix`, and records one Board commit. The Board then returns to the simple
one-prefix invariant.

Migration refuses an inconsistent Board, prefix collisions, and live claims
unless --force. It never rewrites free-form Issue bodies, checkpoint text,
comment text, Git history, or external references. Use --dry-run first.";

pub const SLUG_EXAMPLES: &str = "\
Examples:
  # Inspect the current slug and prefix
  orbit slug show

  # Preview every ID that would change
  orbit slug migrate atlas --dry-run

  # Rewrite the whole Board to atlas-…
  orbit slug migrate atlas

  # Proceed while agents hold live claims, then tell them to re-read
  orbit slug migrate atlas --force";

pub const SLUG_SHOW_LONG: &str = "\
Prints the bare slug, the literal `id.prefix`, the number of Issues and sub-issues,
and how many comment files the Board has. It does not validate or rewrite
anything, so it still reports the stored identity when the Board needs repair.

Use `orbit doctor` for health and `orbit slug migrate` to change the prefix.";

pub const SLUG_SHOW_EXAMPLES: &str = "\
Examples:
  orbit slug show
  orbit slug show --json
  orbit --dir ~/src/acme/board slug show";

pub const SLUG_MIGRATE_LONG: &str = "\
Rewrites every ID from the Board's current prefix to <SLUG>-. The random suffix is
preserved: orb-a7b2c9 becomes atlas-a7b2c9, and orb-a7b2c9.d4b3df becomes
atlas-a7b2c9.d4b3df. Parent and dependency references, comment filenames, the
Orbit-generated comment header, and id.prefix move with the IDs.

The operation is all-or-nothing: Orbit builds and validates the migrated Board in
a temporary Git worktree, commits once, then fast-forwards the real Board. It
refuses a Board that is not healthy and a target that would collide. Pending
heartbeat-only changes are committed first, so the migration commit is the single
rollback point. Live claims require --force because the holder still has the old
ID cached; affected holders are listed in the result.

Issue bodies, checkpoint text, comment text, Git history, pull requests, and external links are not
rewritten. Existing links to old IDs break; agents must re-read the Board. On an
empty Board this is equivalent to setting the prefix.";

pub const SLUG_MIGRATE_EXAMPLES: &str = "\
Examples:
  # See the counts, references, and affected claims
  orbit slug migrate atlas --dry-run

  # Get every ID mapping as JSON without writing
  orbit slug migrate atlas --dry-run --json

  # Apply once the plan looks right
  orbit slug migrate atlas

  # Migrate a Board whose issues are currently claimed
  orbit slug migrate atlas --force

  # Inspect the applied result without the human summary
  orbit slug migrate atlas --json";

pub const ADD_LONG: &str = "\
Creates an Issue in the todo state and prints its ID (use --json to capture
data.id). The body holds Markdown context and acceptance criteria; --body-file -
reads it from stdin so long bodies never hit shell quoting.

Priority is a name from the Board's `board.priorities` list, ordered most
important first (highest, high, medium, low by default); the default comes
from `board.default_priority`. --type sets the Issue type; the Board
configures the vocabulary under `board.types` and the parent hierarchy under
`board.hierarchy` (epic > story/Issue/bug > sub-Issue by default). The type
decides where in the hierarchy the Issue may sit. Blocking edges are added
with `orbit depend` or `orbit link add --type blocks`; `orbit link add
--type waiting-on --external SYSTEM:ID` records a blocker that lives
outside the Board.

--parent files the Issue under an existing parent when the Board hierarchy
allows the edge; without --type the child takes the leaf type (`sub-task` by
default). IDs are flat and never encode the parent. A spec or epic is a
top-level Issue created with --type epic; its issues sit below it in the
hierarchy. When an external tracker or skill says \"sub-issue\", use
--parent. Parentage is not a dependency: the parent waits for every
descendant to resolve, at any configured depth. A child can still have real
blocking `blocks` links. Closing a parent with open descendants is refused;
--force cancels them.

--source-key gives the Issue a caller-chosen identity, unique per Board. An add
whose Source Key already exists returns that Issue unchanged (meta.matched is
true) instead of creating a second one, so a retried add is safe.";

pub const ADD_EXAMPLES: &str = "\
Examples:
  # File a high-priority bug with a Markdown body
  orbit add \"Login rejects valid tokens\" -p high --label bug --body-file ticket.md

  # Create work, then mark a blocker with a typed link
  orbit add \"Publish the release\" -p high
  orbit depend <id> orb-a7b2c9

  # Make a scripted add safe to retry
  orbit add \"Step 3\" --source-key planner:plan-7:step-3

  # Record an external blocker as a waiting-on link
  orbit link add <id> --type waiting-on --external \"external:upstream-2.4\"

  # Create a top-level epic or spec
  orbit add \"Spec: SSO login\" --type epic --body-file spec.md

  # Break a feature into a sub-issue
  orbit add \"API: add the endpoint\" --parent orb-a7b2c9

  # Publish a ticket under a spec or epic parent
  orbit add \"web: login redirect\" --parent orb-a7b2c9 --label ready-for-agent";

/// `orbit list --help` prose is assembled from these fragments by
/// [`list_long`] and [`list_examples`], so the shared text exists once and the
/// Remote Tracker sentences are added only for Boards that have Remote
/// material (`remote::details_visible`).
const LIST_LONG_HEAD: &str = "\
Lists issues from a consistent snapshot of the Board. Done and cancelled issues are
hidden by default; pass --include-closed to include them, or name a terminal
status with --status. Filters combine, so --status in_progress --assignee
claude shows everything one agent is holding.

Inside a member Repository or one of its worktrees the list is scoped to that
Repository's Issues plus Board-wide Issues (issues with no repository); --all widens it
to the whole Board. At the Board's root there is no scoping.

Human output is an aligned table with ID, STATUS, P, TYPE,";

/// ISSUE column wording for a Board with Remote Tracker material.
const LIST_LONG_ISSUE: &str = " ISSUE, TITLE, LABELS,
and CLAIMED BY columns. ISSUE is `-` for a Local Issue, `#N` for a Linked Issue,
and `~#N` for detached provenance.";

/// Column list for a Board with no Remote Tracker material: no ISSUE column.
const LIST_LONG_PLAIN: &str = " TITLE, LABELS, and
CLAIMED BY columns.";

const LIST_LONG_TABLE: &str = " Long titles are shortened to 60 characters.
Root Issues are ordered by priority, then creation time and ID; each Parent Issue
is followed by its sub-issues, also ordered by priority. --group renders one
outlined table with a banner for each Parent Issue and its sub-issues beneath it;
issues with no parent follow in a final No parent section. The table is for
reading; use --json when another program consumes the result, because it returns
the full Issue objects in data.issues plus data.count.

";

/// `--linked`/`--local` filter docs; omitted on Boards with no Remote material.
const LIST_LONG_LINKED: &str =
    "--linked shows only Issues with an active Remote Issue link; --local shows only
Issues without one, including detached provenance. The ISSUE column and these
filters appear only while the Board has Remote Tracker material.

";

const LIST_LONG_FILTERS: &str =
    "--parent lists only the sub-issues of one Parent Issue. --type is repeatable and
matches any listed work shape; --exclude-type hides any listed shape. --label
is repeatable and every label must match; --exclude-label is repeatable and
hides an Issue carrying any of the named labels. --repository NAME filters on
the `repository` field; --component and --exclude-component filter on the
`component` field. For work an agent can start, use `orbit ready` instead of
filtering this list.

--filter takes a JSON object matched against each Issue's summary fields —
'{\"status\": \"ready\", \"labels\": [\"backend\"]}' — where every key must
match. --fields keeps only the named fields (comma-separated, dotted paths
allowed) on each returned Issue. --limit pages the result and the response's
next_cursor resumes the same ordering; a cursor stays valid while the Board
changes because it encodes the sort position, not a row number.";

const LIST_EXAMPLES_HEAD: &str = "Examples:
  # What is open right now?
  orbit list

  # Everything awaiting triage
  orbit list --label needs-triage

  # What is claude working on?
  orbit list --status in_progress --assignee claude

  # Full history, including closed work
  orbit list --include-closed --json

  # The pieces of one feature
  orbit list --parent orb-a7b2c9

  # Group Parent Issues and sub-issues in one outlined table
  orbit list --group

  # Everything for one repository, optionally with another label
  orbit list --repository api
  orbit list --repository api --label ready-for-agent

";

/// `--linked`/`--local` examples; omitted on Boards with no Remote material.
const LIST_EXAMPLES_LINKED: &str = "  # Only work linked to a Remote Issue, or only local work
  orbit list --linked
  orbit list --local

";

const LIST_EXAMPLES_TAIL: &str = "  # Only epics and specs
  orbit list --type epic

  # Hide epics and specs from the list
  orbit list --exclude-type epic";

/// Long help for `orbit list`. `remote` adds the ISSUE column description and
/// the `--linked`/`--local` filter docs; pass `crate::remote::details_visible`
/// so Boards with no Remote material get the local-only surface.
pub fn list_long(remote: bool) -> String {
    let mut help = String::with_capacity(4096);
    help.push_str(LIST_LONG_HEAD);
    help.push_str(if remote {
        LIST_LONG_ISSUE
    } else {
        LIST_LONG_PLAIN
    });
    help.push_str(LIST_LONG_TABLE);
    if remote {
        help.push_str(LIST_LONG_LINKED);
    }
    help.push_str(LIST_LONG_FILTERS);
    help
}

/// `Examples:` block for `orbit list --help`; `remote` adds the
/// `--linked`/`--local` examples.
pub fn list_examples(remote: bool) -> String {
    let mut help = String::with_capacity(2048);
    help.push_str(LIST_EXAMPLES_HEAD);
    if remote {
        help.push_str(LIST_EXAMPLES_LINKED);
    }
    help.push_str(LIST_EXAMPLES_TAIL);
    help
}

pub const READY_LONG: &str = "\
Shows issues that can start now: todo, unassigned, not waiting on an external
blocker, no hold label, and every dependency already done or cancelled. Results
are ordered by priority, then creation time.

With --claim, the first ready Issue is claimed atomically in the same command and
moves to in_progress with a lease; --by names the agent and requires --claim.
When nothing is ready the command still succeeds, with data null and
meta.reason NO_READY_TASKS, so a polling loop can wait and retry.

With --parent, only that Parent Issue's Ready sub-issues are considered. --repository NAME
and repeatable --label scope the queue to a repository or a set of labels;
repeatable --type keeps only listed work shapes, and --exclude-type hides them,
which is how an agent skips epics, specs, or other containers. --exclude-label
remains for legacy label-only boards. --component and --exclude-component filter
on the `component` field. Filters combine with --parent using AND.
Use them to scope an agent to one feature or one repository instead of the whole
Board.

Inside a member Repository or one of its worktrees the queue is scoped to that
Repository's Issues plus Board-wide Issues; --all widens it to the whole Board,
and --claim only ever takes an Issue inside the scope.

--strategy selects opt-in scheduler strategies (comma-separated, applied in
order): default keeps this order; critical-path claims work that unblocks the
longest dependency chain first; touches refuses a --claim whose `touches`
Property paths overlap another assignee's; capability prefers Issues whose
required capabilities the agent has under [scheduler.capabilities]; wip
refuses --claim past scheduler.wip_limit held Issues. scheduler.strategy in
config.toml sets the Board default; --strategy overrides it for one call.";

pub const READY_EXAMPLES: &str = "\
Examples:
  # See what is startable without taking anything
  orbit ready --limit 5

  # Atomically take the highest-priority ready Issue
  orbit ready --claim --by claude --json

  # Ask whether an agent should wake up
  orbit ready --json

  # Claim the next ready piece of one feature
  orbit ready --parent orb-a7b2c9 --claim --by claude

  # Claim the next Issue for one repository
  orbit ready --repository api --claim --by claude

  # Skip epics and specs while claiming normal work
  orbit ready --exclude-type epic --claim --by claude";

pub const SHOW_LONG: &str = "\
Prints the full Issue: frontmatter fields including type, Markdown body, labels,
dependencies, dependents, and every comment. `orbit show <id> --json` is the
machine-readable form and is how an agent should load a ticket before working on
it. --fields keeps only the named fields (comma-separated, dotted paths
allowed) on the returned object.";

pub const SHOW_EXAMPLES: &str = "\
Examples:
  # Read an Issue before starting work
  orbit show orb-a7b2c9

  # Load the ticket as JSON, including comments
  orbit show orb-a7b2c9 --json";

pub const TREE_LONG: &str = "\
Shows one Issue, its sub-issues at every level, and the blocking edges around them.
Unlike `list --group`, which shows the whole Board, and `list --parent`, which
shows only the children, `tree` always includes the root and its family. It is
the scoped view for an epic, spec, or feature; non-Issue types appear before the
title. The root may be any Issue with sub-issues, including a sub-issue that has its
own.

The depth `tree` shows is whatever the Board's `board.hierarchy` configures.
`--json` returns data.root, data.issues (root first, descendants
depth-first), and data.count; each row has the same shape as `list` and `ready`.
The root line shows resolved/total progress and is marked ready to close when
every sub-issue is done or cancelled.";

pub const TREE_EXAMPLES: &str = "\
Examples:
  # Inspect one epic or spec and its tickets
  orbit tree orb-a7b2c9

  # Load the family for an agent
  orbit tree orb-a7b2c9 --json";

pub const CLAIM_LONG: &str = "\
Claims one specific Issue instead of taking the top of the ready queue. The Issue
must be active and unassigned (a stale lease needs --steal), must not wait on an
external blocker or an unfinished dependency, and must carry no hold label such
as needs-triage or ready-for-human.

A claim sets the assignee and status in_progress, and starts a lease (30 minutes
by default, configurable in config.toml). Extend it with `orbit heartbeat`.
--steal takes over another assignee's claim even while its lease is live; hold
labels still block. A claim by the current assignee renews its own lease, live
or stale. The agent defaults to ORBIT_AGENT, then USER; --kind records whether
the assignee is an agent or a human.

--worktree also creates the Issue's worktree: .worktrees/<id> on branch
ticket/<id> in the Issue's Repository, falling back to the member Repository
containing the current directory. A new branch starts at the local default
branch (origin/HEAD's local branch, else main, master, or current branch),
without fetching; --base <ref> starts it at that ref instead and fails before
claiming when the ref does not resolve. Existing ticket/<id> commits are preserved; a
matching worktree is reused, and reusing a branch that does not contain --base
only warns. A branch checked out elsewhere is rejected before claiming.
If worktree preparation fails after claiming, CLAIM_WORKTREE_FAILED reports the
successful claim in error.details.claim and the original error in
error.details.cause. The claim remains active; fix the cause and retry, or
explicitly release it. Orbit never automatically releases an existing claim.";

pub const CLAIM_EXAMPLES: &str = "\
Examples:
  # Take a specific Issue from the backlog
  orbit claim orb-a7b2c9 --by claude

  # Recover an Issue whose agent crashed
  orbit claim orb-a7b2c9 --by claude --steal

  # Claim and create .worktrees/orb-a7b2c9 on ticket/orb-a7b2c9
  orbit claim orb-a7b2c9 --by claude --worktree

  # Base the new ticket branch on a spec's integration branch
  orbit claim orb-a7b2c9 --by claude --worktree --base feature/sso

  # Inspect the claim and its lease
  orbit show orb-a7b2c9 --json";

pub const ASSIGN_LONG: &str = "\
Assigns an Issue to a person or an agent without starting a lease — how humans
take work. The Issue moves to the claim transition's target status, but the
readiness gates (external blockers, unfinished dependencies, hold labels, open
sub-issues) do not apply: assignment is a deliberate act.

An assignee without a lease cannot heartbeat; the lease is what `orbit claim`
adds. Re-assigning the current assignee only updates the kind and keeps any
lease; assigning someone else requires --force and drops the old lease. The
kind defaults to human; pass --kind agent for agent identities.

To hand the Issue back, use `orbit release` (the assignee or --force).";

pub const ASSIGN_EXAMPLES: &str = "\
Examples:
  # Hand an Issue to a person
  orbit assign orb-a7b2c9 --to rodrigo

  # Assign to an agent without a lease
  orbit assign orb-a7b2c9 --to devin --kind agent

  # Take over from the current assignee
  orbit assign orb-a7b2c9 --to rodrigo --force";

pub const RELEASE_LONG: &str = "\
Clears the claim and returns the Issue to the workflow's release target (the
ready status in the shipped templates), so it becomes ready again. By
default only the agent holding the claim can release it; --force releases someone
else's claim. Terminal issues cannot be released.

Use release when work is handed back deliberately. Use heartbeat while still
working, and done or cancel when the work is over.";

pub const RELEASE_EXAMPLES: &str = "\
Examples:
  # Hand an Issue back to the queue
  orbit release orb-a7b2c9 --by claude

  # Clear a claim left by an agent that is gone
  orbit release orb-a7b2c9 --force";

pub const HEARTBEAT_LONG: &str = "\
Extends the claim's lease from now, proving the agent is still working. Only the
claim holder can heartbeat; a stale claim is recovered with
`orbit claim --steal`. Heartbeat writes are lease-only: they are not committed
until the next meaningful mutation or `orbit sync`.";

pub const HEARTBEAT_EXAMPLES: &str = "\
Examples:
  # Keep the claim alive during a long build
  orbit heartbeat orb-a7b2c9 --by claude

  # List the issues you currently hold
  orbit list --status in_progress --assignee claude";

pub const CHECKPOINT_LONG: &str = "\
Records or replaces the latest handoff checkpoint on an assigned Issue: the current
progress, the next useful action, and any blocker. The assignee owns the
checkpoint; a stale lease still counts until another agent takes over with
`orbit claim --steal`. The checkpoint survives release, takeover, and reopen, so
the next assignee can read it from `orbit show`, `orbit ready`, or a claim result.

The first checkpoint requires --progress. Later updates may pass only the fields
that changed; omitted fields keep their previous value, and --clear-next or
--clear-blocker removes one. Progress, next, and blocker are free-form text.

Checkpoints are execution state: they do not affect readiness, claim eligibility,
or dependencies, and they are not synchronized to an external issue tracker. On a
done or cancelled Issue the latest checkpoint stays in the task files as archived
history, but the command refuses new checkpoints there; use comments for notes
after closing.";

pub const CHECKPOINT_EXAMPLES: &str = "\
Examples:
  # Record progress and the next action while holding the claim
  orbit checkpoint orb-a7b2c9 --by claude \
      --progress \"Parser and tests pass\" --next \"Wire the CLI\"

  # Add a blocker, then clear it once resolved
  orbit checkpoint orb-a7b2c9 --by claude --blocker \"Waiting on review\"
  orbit checkpoint orb-a7b2c9 --by claude --clear-blocker

  # Release the Issue with a checkpoint the next agent can pick up
  orbit release orb-a7b2c9 --by claude
  orbit ready --json";

pub const DONE_LONG: &str = "\
Moves the Issue to done and records the completion. Unfinished dependencies always
block completion. A Parent Issue with open sub-issues is also refused; --force
cancels those sub-issues and then closes the parent, and also overrides a competing
live claim. Calling done on an already-done Issue is harmless, and with --comment
it appends another note.

Pass --comment or --comment-file to write the completion note in the same locked
transaction as the status change, so a note cannot be recorded before the Issue is
closed.

When this closes the last open descendant of a Parent Issue, the Board's
`[policy.close]` table decides what happens to each ancestor: `auto` closes it
through the same transition, `suggest` (the default for configured types)
records a Close Candidate comment, and `off` leaves it for `orbit prime` to
report.";

pub const DONE_EXAMPLES: &str = "\
Examples:
  # Finish with a note recorded atomically
  orbit done orb-a7b2c9 --by claude --comment \"Implemented and verified.\"

  # Read the completion note from a file (or stdin with -)
  orbit done orb-a7b2c9 --by claude --comment-file notes.md

  # See what the completion unblocked
  orbit ready --json

  # Close a feature whose remaining sub-issues are no longer needed
  orbit done orb-a7b2c9 --force --comment \"Deferred the remaining pieces\"";

pub const CANCEL_LONG: &str = "\
Abandons an Issue without completing it. Cancelled issues count as resolved for
dependents, so blocked work becomes ready. A Parent Issue with open sub-issues is
refused; --force cancels those sub-issues too, and also overrides a live claim from
another agent. Pass --comment to record the reason with the status change.

Like `orbit done`, resolving the last open descendant runs the Board's
`[policy.close]` sweep over the Issue's ancestors.";

pub const CANCEL_EXAMPLES: &str = "\
Examples:
  # Drop work that is no longer needed
  orbit cancel orb-a7b2c9 --by claude --comment \"Superseded by orb-f14c02\"

  # Cancel another agent's Issue after a handoff
  orbit cancel orb-a7b2c9 --force

  # Abandon a feature and its remaining sub-issues
  orbit cancel orb-a7b2c9 --force --comment \"Superseded\"";

pub const REOPEN_LONG: &str = "\
Returns a done or cancelled Issue to the workflow's reopen target and clears any
claim. Reopening a sub-issue of a done Parent Issue reopens the parent too.
Reopening is refused when a dependent Issue is already done, because that would
leave a completed Issue with an unfinished dependency; --force allows it. Doctor
reports the resulting historical warning, and a later completion of that
dependent still enforces its dependencies.";

pub const REOPEN_EXAMPLES: &str = "\
Examples:
  # A release regressed; reopen the fix
  orbit reopen orb-a7b2c9

  # Reopen even though a dependent was already completed
  orbit reopen orb-a7b2c9 --force

  # Reopen a sub-issue; its done parent reopens with it
  orbit reopen orb-a7b2c9.d4b3df";

pub const TRANSITION_LONG: &str = "\
Runs one named transition from the Board's workflow: the same edges `orbit show`
lists under allowed_transitions. Transitions into a done or cancelled status
record the transition's resolution on the Issue; transitions back to an open
status clear it. Built-in commands (claim, release, done, cancel, reopen) apply
their own guards on top of the same edges; transition runs the edge directly,
honoring the claim-holder check for transitions that require one. An unknown
name or an edge that does not start from the current status is an
INVALID_TRANSITION error that names the transitions valid from here.";

pub const TRANSITION_EXAMPLES: &str = "\
Examples:
  # Move an Issue from the backlog into the ready queue
  orbit transition orb-a7b2c9 promote

  # Park ready work until later
  orbit transition orb-a7b2c9 defer

  # Inspect which transitions an Issue allows first
  orbit show orb-a7b2c9 --json";

pub const SUBMIT_LONG: &str = "\
Submits an Issue for review: runs the workflow's `submit` transition into the
In Review status and records structured evidence — commands with their exit
code, the verified commit, touched files, and an optional note — on the
`evidence` Property. At least one evidence flag is required. `[policy]`
rules on the `submit` transition enforce after the evidence lands, so a
Board can require evidence before work enters review.";

pub const SUBMIT_EXAMPLES: &str = "\
Examples:
  # Submit with the verification that proves the work
  orbit submit orb-a7b2c9 --by devin --command 'cargo test' --exit-code 0 \
    --commit abc1234 --file src/lib.rs

  # Submit with a note only
  orbit submit orb-a7b2c9 --note 'manual QA passed on staging'";

pub const REVIEW_LONG: &str = "\
Records a review verdict on an Issue in the In Review status. `approve` runs
the workflow's `approve` edge and closes the Issue; `request-changes` runs
`request_changes` and sends the Issue back to its author, and requires
--reason. While `[policy]` validates, the reviewer stands in as the
assignee, so `distinct_from` rules compare the reviewer against the author
(`author` resolves to the last submitter, the reporter otherwise). When the
only violations are `max_attempts` and the workflow defines an `escalate`
edge, the Issue escalates — to `needs_human` in the shipped templates —
instead of failing.";

pub const REVIEW_EXAMPLES: &str = "\
Examples:
  # Approve the submitted work
  orbit review orb-a7b2c9 --verdict approve --by alice --kind human

  # Send it back with a reason
  orbit review orb-a7b2c9 --verdict request-changes --by alice \
    --reason 'missing regression test for the lease path'";

pub const ASK_LONG: &str = "\
Records an open Ask on an Issue and, when the workflow defines an `ask` edge
from the current status, moves it to the escalation hold (`needs_human` in
the shipped templates). The pre-ask status is kept as `return_to`. An open
Ask blocks readiness, `orbit claim`, `orbit done`, and every transition
except `answer` until `orbit answer` records the reply.";

pub const ASK_EXAMPLES: &str = "\
Examples:
  # Block the Issue on a question
  orbit ask orb-a7b2c9 'which environment should the migration target?'

  # Then resume work once someone answers
  orbit answer orb-a7b2c9 'staging first, then production' --by alice";

pub const ANSWER_LONG: &str = "\
Answers an Issue's open Ask: the reply is recorded on `orbit.ask`, the block
lifts, and the Issue returns to the status recorded when the Ask was raised
— or to the workflow's `answer`/Ready status when that status is gone.
Answering an Issue with no open Ask is an error.";

pub const ANSWER_EXAMPLES: &str = "\
Examples:
  orbit answer orb-a7b2c9 'staging first, then production' --by alice";

pub const UPDATE_LONG: &str = "\
Edits an Issue without changing its lifecycle. Use --title, --body/--body-file,
--priority, --type, --component/--clear-component, --repository/--clear-repository,
--external-id/--clear-external-id, or --verification/--clear-verification.
Status, claims, labels, comments, and links have their own commands. --type
must keep the Issue's parent and children edges valid under the Board's
`board.hierarchy`.";

pub const UPDATE_EXAMPLES: &str = "\
Examples:
  # Reprioritize work
  orbit update orb-a7b2c9 --priority highest

  # Change the work shape
  orbit update orb-a7b2c9 --type bug

  # Record that an external blocker is gone
  orbit link remove orb-a7b2c9 --type waiting-on --external \"external:upstream\"

  # Replace the body from a file
  orbit update orb-a7b2c9 --body-file refined-spec.md";

pub const BATCH_LONG: &str = "\
Applies a list of Issue operations under one Board lock and publishes them as one
commit. Either every operation applies or none does: operations run in order
against an in-memory snapshot, and nothing is written until all succeed. A
failure names the operation's index and op in error.details.

Operations: add, update, label, depend, undepend, link, unlink, claim, assign,
heartbeat, release, done, cancel, reopen, transition, submit, review, ask,
answer, comment, property. Each
takes the fields and follows the rules of its command. A reference (id, on,
parent, link `to`) is an Issue ID or
`key:` followed by a Source Key added earlier in the Batch or already on the
Board. An add whose Source Key exists matches that Issue instead of creating
another, a claim by the current holder renews it, and reopen of an open Issue
is a no-op, so re-running a Batch after a crash finishes it. Exceptions: comment
appends again, and an operation a later one invalidated (claim before done of
the same Issue) fails on the re-run.

The result lists the Source Key to Issue ID map, one result per operation, and
whether a commit was made. --dry-run validates and reports without writing. A
Batch of only heartbeats makes no commit.";

pub const BATCH_EXAMPLES: &str = "\
Examples:
  # File a plan: an epic, two sub-issues, and a dependency, in one commit
  orbit batch --file plan.json

  # plan.json
  {\"operations\": [
    {\"op\": \"add\", \"key\": \"planner:plan-7:epic\", \"title\": \"Plan 7\", \"type\": \"epic\"},
    {\"op\": \"add\", \"key\": \"planner:plan-7:step-1\", \"title\": \"Step 1\",
     \"parent\": \"key:planner:plan-7:epic\"},
    {\"op\": \"add\", \"key\": \"planner:plan-7:step-2\", \"title\": \"Step 2\",
     \"parent\": \"key:planner:plan-7:epic\"},
    {\"op\": \"depend\", \"id\": \"key:planner:plan-7:step-2\",
     \"on\": \"key:planner:plan-7:step-1\"}
  ]}

  # Check a Batch without writing
  orbit batch --file plan.json --dry-run

  # Reserve a held Issue for one agent: remove the hold and claim in one step
  echo '{\"operations\": [{\"op\": \"label\", \"id\": \"orb-a7b2c9\", \"remove\": [\"needs-triage\"]},
        {\"op\": \"claim\", \"id\": \"orb-a7b2c9\", \"by\": \"planner-7\"}]}' | orbit batch --file -";

pub const PROPERTY_LONG: &str = "\
A Property is structured data that one tool attaches to an Issue under the
tool's name, its owner — the owner is the property's namespace. Orbit stores,
returns, and shows it but never interprets it: Properties never affect
readiness, claims, or status, and they are never synchronized with a Remote
Tracker.

`set` replaces the owner's whole Property with a JSON object of at most 8192
bytes; `remove` deletes it. Other owners' Properties are untouched. An owner
is a lowercase slug of at most 40 characters.";

pub const PROPERTY_EXAMPLES: &str = "\
Examples:
  # Record a CI result on an Issue
  orbit property set orb-a7b2c9 ci --value '{\"passed\":true,\"run\":412}'

  # Read it back
  orbit show orb-a7b2c9 --json | jq '.data.properties.ci'

  # Remove it
  orbit property remove orb-a7b2c9 ci";

pub const PROPERTY_SET_EXAMPLES: &str = "\
Examples:
  # Replace the ci Property on an Issue
  orbit property set orb-a7b2c9 ci --value '{\"passed\":true}'";

pub const PROPERTY_REMOVE_EXAMPLES: &str = "\
Examples:
  # Remove the ci Property from an Issue
  orbit property remove orb-a7b2c9 ci";

pub const LABEL_LONG: &str = "\
Labels are free-form lowercase slugs stored on the Issue. They are the triage state
and category mechanism: needs-triage, needs-info, ready-for-agent,
ready-for-human, wontfix, bug, enhancement.

Issues carrying a configured hold label (needs-triage, needs-info, ready-for-human
by default) are not ready and cannot be claimed until the label is removed.
Adding and removing labels is idempotent.";

pub const LABEL_EXAMPLES: &str = "\
Examples:
  # Mark a ticket ready for an agent
  orbit label add orb-a7b2c9 ready-for-agent

  # File it as a bug and clear triage
  orbit label add orb-a7b2c9 bug
  orbit label remove orb-a7b2c9 needs-triage

  # See which labels are in use and how many issues carry them
  orbit label list";

pub const LABEL_ADD_LONG: &str = "\
Adds labels that are not already present. Idempotent: existing labels are not
duplicated. Labels must be lowercase slugs.";

pub const LABEL_ADD_EXAMPLES: &str = "\
Examples:
  orbit label add orb-a7b2c9 bug needs-triage
  orbit label add orb-a7b2c9 ready-for-agent --json";

pub const LABEL_REMOVE_LONG: &str = "\
Removes labels from an Issue. Idempotent: removing a label the Issue does not carry
is not an error. Removing a hold label is what makes a triaged Issue ready again.";

pub const LABEL_REMOVE_EXAMPLES: &str = "\
Examples:
  orbit label remove orb-a7b2c9 needs-triage
  orbit label remove orb-a7b2c9 needs-triage needs-info";

pub const LABEL_LIST_LONG: &str = "\
Lists every label in use across the Board with the number of issues carrying it.
There is no label registry; a label exists while some Issue carries it.";

pub const LABEL_LIST_EXAMPLES: &str = "\
Examples:
  orbit label list
  orbit label list --json";

pub const COMMENT_LONG: &str = "\
Comments form an append-only per-Issue thread with an author and RFC 3339
timestamp. Comments on terminal issues are allowed. There is no edit or delete:
add a new comment that corrects the old one.

Use comments for triage notes, handoff context, and decisions that do not belong
in the Issue body.";

pub const COMMENT_EXAMPLES: &str = "\
Examples:
  orbit comment add orb-a7b2c9 --by claude --body \"Reproduced on macOS.\"
  orbit comment list orb-a7b2c9";

pub const COMMENT_ADD_LONG: &str = "\
Appends one comment to an Issue. The body can be passed inline, from a file, or from
stdin with --body-file -. The author defaults to ORBIT_AGENT, then USER.";

pub const COMMENT_ADD_EXAMPLES: &str = "\
Examples:
  # Record a triage decision
  orbit comment add orb-a7b2c9 --by claude --body \"Confirmed; needs a regression test.\"

  # Append a command's output
  cargo test 2>&1 | orbit comment add orb-a7b2c9 --by claude --body-file -";

pub const COMMENT_LIST_LONG: &str = "\
Lists an Issue's comments in the order they were appended. Use
`orbit show <id> --json` to get comments together with the Issue itself.";

pub const COMMENT_LIST_EXAMPLES: &str = "\
Examples:
  orbit comment list orb-a7b2c9
  orbit comment list orb-a7b2c9 --json";

pub const DEPEND_LONG: &str = "\
Creates a blocking `blocks` link: the first Issue will not be ready until the
second one is done or cancelled. This is shorthand for
`orbit link add <id> --type blocks --to <dep-id>`; use `orbit link` for other
types, external targets, or link attributes. The command rejects self-links,
missing issues, cycles, linking a terminal Issue, and parent/child edges.
Parentage is created with `orbit add --parent`, not with depend.

Use depend (or `orbit link add --type blocks`) when a blocker is discovered
after both Issues exist.";

pub const DEPEND_EXAMPLES: &str = "\
Examples:
  # \"Ship the API\" depends on \"Design the schema\"
  orbit depend orb-a7b2c9 orb-f14c02

  # Inspect the resulting graph
  orbit show orb-a7b2c9 --json

  # Parentage is not a dependency
  orbit add \"API: add the endpoint\" --parent orb-a7b2c9";

pub const UNDEPEND_LONG: &str = "\
Removes the blocking `blocks` link between two issues. Idempotent: removing a
link that is not there succeeds. Non-blocking links of other types are not
affected; use `orbit link remove` for those. The dependent Issue may become
ready immediately, unless other blocking links, an external blocker, or a hold
label still block it.";

pub const UNDEPEND_EXAMPLES: &str = "\
Examples:
  orbit undepend orb-a7b2c9 orb-f14c02
  orbit ready --json";

pub const LINK_LONG: &str = "\
Manage typed links between issues and external references. A link carries a
type (blocks, relates-to, duplicates, discovered-from, or a custom slug), a
target, a blocking flag, and arbitrary attributes.

Blocking links drive readiness: the Issue is not ready while a blocking link
points at an open Issue or an external reference. Only blocking links are
checked for cycles; relates-to and other non-blocking links can form cycles
freely. `orbit depend`/`undepend` are shorthand for adding/removing a blocking
`blocks` link between two issues.

The target is either an Orbit Issue ID (`--to`) or an external reference
(`--external SYSTEM:ID`, for example jira:PROJ-123).";

pub const LINK_EXAMPLES: &str = "\
Examples:
  # Design the schema relates to Write the spec (non-blocking)
  orbit link add orb-a7b2c9 --type relates-to --to orb-f14c02

  # Ship the API is blocked by an external Jira ticket
  orbit link add orb-a7b2c9 --type blocks --external jira:PROJ-123 --url https://jira.example.com/browse/PROJ-123

  # Track a duplicate with attributes
  orbit link add orb-a7b2c9 --type duplicates --to orb-f14c02 --attribute reason=\"same root cause\"

  # List every link on an Issue, or remove one
  orbit link list orb-a7b2c9
  orbit link remove orb-a7b2c9 --type relates-to --to orb-f14c02";

pub const LINK_ADD_LONG: &str = "\
Adds a typed link from the Issue to another Orbit Issue (`--to`) or an external
reference (`--external SYSTEM:ID`). The link type defaults to relates-to;
built-in types are blocks, relates-to, duplicates, and discovered-from, and
any other slug is a custom type. `--blocking`/`--no-blocking` override the
type's default blocking behavior. `--attribute KEY=VALUE` stores arbitrary
attributes on the link (repeatable; VALUE is parsed as YAML).";

pub const LINK_ADD_EXAMPLES: &str = "\
Examples:
  orbit link add orb-a7b2c9 --type relates-to --to orb-f14c02
  orbit link add orb-a7b2c9 --type blocks --external jira:PROJ-123 --url https://jira.example.com/browse/PROJ-123
  orbit link add orb-a7b2c9 --type duplicates --to orb-f14c02 --attribute reason=\"same root cause\"";

pub const LINK_REMOVE_LONG: &str = "\
Removes links on the Issue matching the given target and, optionally, link
type. Idempotent: removing a link that is not there succeeds.";

pub const LINK_REMOVE_EXAMPLES: &str = "\
Examples:
  orbit link remove orb-a7b2c9 --to orb-f14c02
  orbit link remove orb-a7b2c9 --type relates-to --to orb-f14c02
  orbit link remove orb-a7b2c9 --external jira:PROJ-123";

pub const LINK_LIST_LONG: &str = "\
Lists an Issue's links with their type, target, blocking flag, and attributes.
Each link is shown from the Issue's point of view: the stored inward name and
the outward name on the target's side.";

pub const LINK_LIST_EXAMPLES: &str = "\
Examples:
  orbit link list orb-a7b2c9
  orbit link list orb-a7b2c9 --json";

pub const DELETE_LONG: &str = "\
Permanently removes an Issue and its comment thread from the Board. By default it
refuses when dependents exist, when the Issue has sub-issues, or when another agent
holds a live claim; --force removes the ID from each dependent's dependency list,
deletes the whole sub-issue subtree, and deletes anyway.

Prefer cancel when the work should stay visible in history. Delete is for issues
created by mistake.";

pub const DELETE_EXAMPLES: &str = "\
Examples:
  # Remove a duplicate ticket
  orbit delete orb-a7b2c9

  # Remove an Issue that other issues still reference
  orbit delete orb-a7b2c9 --force

  # Remove a feature and every sub-issue under it
  orbit delete orb-a7b2c9 --force";

pub const PRIME_LONG: &str = "\
Prints the agent workflow instructions, Board counts, the top ready issues, open
Parent Issues ready to close, and stale claims. This is the context an agent
session starts with; the Claude and Devin SessionStart hooks call
`orbit prime --hook-json` automatically.

--repository NAME and repeatable --label scope the counts, ready issues, close
candidates, and stale claims to a repository or label set. --hook-json prints
the SessionStart hook envelope instead of the normal output and cannot be combined
with --json. --max-tokens caps the printed context at roughly that many tokens
(~4 characters each): Issue listings are trimmed to fit and the JSON `budget`
object reports the estimate and whether anything was dropped.";

pub const PRIME_EXAMPLES: &str = "\
Examples:
  # Start an agent session with Board context
  orbit prime --by claude

  # Inspect stale claims through JSON
  orbit prime --json

  # Scope the session context to one repository
  orbit prime --by claude --repository api";

pub const EXPORT_LONG: &str = "\
Emits a deterministic JSON snapshot of the whole Board: every Issue, including sub-issues,,
including terminal work, with type, labels, dependency and parent edges, derived
readiness, Properties, and comments. The snapshot is ordered by Issue ID and contains no
timestamps or machine-local paths, so the same board state always produces the
same data.

The top-level data object carries schema_version (5); consumers should pin it. Use
export to feed a knowledge base, archive a board, or diff two snapshots.";

pub const EXPORT_EXAMPLES: &str = "\
Examples:
  # Write a snapshot for a collector
  orbit export --json > board.json

  # Inspect the schema version and Issue count
  orbit export --json | jq '.data | {schema_version, issues: (.issues | length)}'";

pub const SEARCH_LONG: &str = "\
Searches the Board's Issues by free text and `key:value` qualifiers. Free-text
terms match the title, body, ID, project key, labels, status, type, assignee,
component, and repository case-insensitively; every term must match. A token
counts as a qualifier only when its prefix is known: status:, assignee:,
label:, type:, priority:, component:, and repository: (repo: works too).
Scalar qualifiers are repeatable with any-of semantics — status:ready
status:in_progress matches either — while every label: must be present.
Unknown `word:` prefixes stay free text, so phrases with colons still search.

Results come back best-first: title matches rank above metadata matches
(ID, key, labels, status) which rank above body-only matches, and ties keep
the `list` ordering. Every result carries a `snippet` quoting the match —
a window around the first hit, or the title when the query had no text.
--limit pages the results and `next_cursor` resumes the same ordering;
--filter applies the same JSON object filter as `list --filter`, and --fields
projects the returned objects.";

pub const SEARCH_EXAMPLES: &str = "\
Examples:
  # Free-text search across titles and bodies
  orbit search \"login redirect\" --json

  # Qualifiers combine with text; every label must match
  orbit search \"status:ready label:backend auth\" --json

  # Who is holding in-progress work right now?
  orbit search \"status:in_progress assignee:claude\" --json

  # Page through a broad query
  orbit search bug --limit 20 --json";

pub const DIGEST_LONG: &str = "\
Prints a compact digest of one Issue: identity, status and category,
priority, assignee and lease, reporter, labels, component, repository,
parent, blockers, children, checkpoint, and timestamps — without the full
body or comment thread (`orbit show` has those).

When the Issue has sub-issues the digest adds a rollup over the whole subtree:
total, done, cancelled, blocked, and open counts plus a per-status breakdown,
so an epic answers \"how is it going\" in one call. `blocked` counts Issues
still held by an open blocking link; `done` counts the done status category.
Direct children are listed with their own blocked flag.";

pub const DIGEST_EXAMPLES: &str = "\
Examples:
  # One-screen state of a ticket before picking it up
  orbit digest orb-a7b2c9

  # Epic rollup as JSON for a status report
  orbit digest ORB-4 --json";

pub const CHANGES_LONG: &str = "\
Lists the named change events derived from the Board's Git history, oldest
first: issue.created, issue.transitioned, issue.assigned, issue.commented,
issue.updated, issue.deleted, board.changed, and more. Each event carries its
kind, the Issue it touched, the actor, a trace id (the producing commit), and
the commit it came from.

The response's `cursor` is the Board head commit. Pass it back as --since to
fetch only events from newer commits; a cursor that is not an ancestor of the
Board head is rejected rather than silently skipping or repeating events.
--type filters by event kind (repeatable) and --limit keeps the oldest events
(whole commits) when the feed is longer than the limit, returns `truncated`, and
moves `cursor` to the last commit returned, so paging forward skips nothing.";

pub const CHANGES_EXAMPLES: &str = "\
Examples:
  # Everything that happened on the Board, oldest first
  orbit changes --json

  # Only what changed since the last cursor
  orbit changes --since 4f2c9ab --json

  # Only status transitions, first 20 events; page on with the returned cursor
  orbit changes --type issue.transitioned --limit 20 --json";

pub const HISTORY_LONG: &str = "\
Shows one Issue's event timeline from the Board's Git history: creation,
status transitions, assignment, comments, checkpoints, updates, and deletion,
oldest first. Accepts an Issue ID or project key and keeps working for deleted
Issues because the timeline comes from Git, not the live Board.";

pub const HISTORY_EXAMPLES: &str = "\
Examples:
  # The full timeline of one Issue
  orbit history orb-a7b2c9 --json

  # A project key works too; cap at the 10 newest events
  orbit history ORB-12 --limit 10 --json";

pub const SETUP_LONG: &str = "\
Installs or repairs one agent integration, or applies a profile. Each client
writes its instruction
file, skill, and MCP configuration as appropriate; Claude and Devin can also
receive the SessionStart hook with --hooks. Re-running is safe: only managed
sections are
rewritten. A hand-written docs/agents/issue-tracker.md without the marker is
reported as skipped and left alone; the skip warning names the headings the
skills look up there (Conventions, the publish/fetch sections, and Wayfinding
operations), so a missing one is visible instead of silent.

Any target that is not an agent integration (claude, cursor, codex, opencode,
devin, mattpocock, all) resolves as a profile: `<board>/profiles/`,
`<orbit>/profiles/`, `<repo>/profiles/`,
`~/.config/orbit/profiles/`, `./profiles/`, or an explicit path
(`orbit setup ./acme.toml`). A profile declares the capabilities it requires,
a workflow template or custom workflow, hold and role names, and vocabulary
mappings; `orbit setup <plugin>` negotiates the requirements — failing with
PROFILE_UNMET when this binary lacks them — then applies the profile to the
Board's config.toml idempotently and records it under `[[profiles]]` so
`orbit doctor` and `orbit capabilities` keep reporting it. A profile found
for a harness integration name (for example `codex`) applies alongside the
harness files. Profiles cannot be removed with --remove; edit config.toml or
apply a different profile.

Only one profile may own the Board's [workflow]. When a `[[profiles]]` record
shows another profile already set the workflow, applying a workflow-bearing
profile fails with PROFILE_CONFLICT naming the conflicting profile and a Next
action, and setup writes nothing — it never generates docs that describe a
workflow the Board does not run. The mattpocock guides carry the sections the
upstream skills read by heading: Conventions, the 'publish to the issue
tracker' and 'fetch the relevant ticket' sections, and Wayfinding operations,
Publishing uses orbit add with triage labels and optional parent/Dependency
links from the caller. The guides prescribe no work breakdown or batch layout;
detailed command behavior is in docs/commands.md.
At project scope, setup mattpocock also writes the generic ORBIT INTEGRATION
instructions in AGENTS.md. This target leaves Board configuration unchanged.

--scope project (the default) writes repository-level files. --scope user writes
the same managed content under the user's home: Claude memory, settings, and
~/.claude.json; Cursor rules, skill, and mcp.json; Codex global AGENTS.md, skill,
and config.toml; OpenCode's global config and AGENTS.md; Devin's global rules,
skill, mcp_config.json, and config.json hook; and the user-level
tracker guide. --print, --check, and --remove all operate on the selected scope.
Generated configs never record the Board path, so moving the Orbit folder does
not stale them.

Use init for first-time setup. setup is for adjusting one integration or
applying a profile later, checking
drift in CI with --check (non-zero when missing or stale), or removing Orbit's
content with --remove.

By default MCP configs record the absolute path of the running binary, which
works for editors launched outside a shell. Pass --portable-mcp to write the
bare `orbit` command instead; the editor or agent that launches the MCP server
must then find Orbit on PATH.";

pub const SETUP_EXAMPLES: &str = "\
Examples:
  # Add the Claude hook and MCP entry
  orbit setup claude --hooks

  # Write machine-wide instruction and MCP files
  orbit setup all --scope user

  # Write the portable `orbit` command and rely on the editor's PATH
  orbit setup claude --portable-mcp

  # Check that every integration is installed and current
  orbit setup all --check

  # See what would change without writing
  orbit setup cursor --print

  # Remove only Orbit-managed content
  orbit setup all --remove

  # Apply the acme profile to the Board (idempotent)
  orbit setup acme

  # Check whether the profile is applied and current
  orbit setup acme --check";

pub const MCP_LONG: &str = "\
Runs the Model Context Protocol server over stdio. Editors start this process from
their MCP configuration, so it is rarely run by hand. It exposes every command
`orbit schema` lists as an MCP tool (the full set is generated from the command
registry) plus the orbit://issues/{id} Markdown resource,
reusing the CLI's lock, atomic writes, and auto-commit. `create` accepts `parent`
to make a sub-issue and `type`, `component`, and `external_id` to set fields;
`update` accepts `type`, `component`, `repository`, and `external_id`; `checkpoint`
records the claim holder's handoff. `list` and `ready` accept `parent`, `repository`,
`components`, `exclude_components`, `labels`, `exclude_labels`, `types`, and
`exclude_types` to scope a feature, repository, or work shape.

Use `orbit mcp` as the command in a client configuration. Pass --dir globally to
serve a specific Board.";

pub const MCP_EXAMPLES: &str = "\
Examples:
  # Run the server (normally launched by the editor)
  orbit mcp

  # Serve a shared Board explicitly
  orbit --dir ~/src/acme-board mcp";

pub const DOCTOR_LONG: &str = "\
Runs without requiring a Board and prints the discovery trace: explicit DIR,
link, nearest .orbit, main checkout, legacy layout, and the global fallback. It
reports LEGACY_LAYOUT, AMBIGUOUS_BOARD, ORPHAN_WORKTREE, STORAGE_MISMATCH, and
ABSOLUTE_BOARD_PATH findings. When a Board resolves, it also checks malformed
issues, dangling dependencies, missing or nested parents, cycles, orphan or
corrupt comments, stale temp files, uncommitted changes, the checked-out branch,
and a SessionStart hook that cannot find the Orbit binary on PATH.

From a Board anchor or any member Repository it also reports the resolved
Board, Repository discovery and access failures, interrupted migrations and
local Board remnants, duplicate GitHub identities, orphaned links,
field-level sync conflicts, and missing or conflicting managed agent setup.
Every finding identifies severity, affected repository/Issue/Issue, cause, and
a safe next action.

Discovery never re-attaches orphan worktrees. Doctor is read-only unless
`--fix` is requested. --fix removes stale temp files and restores an orphan
orbit worktree; follow it with `orbit migrate` to convert the legacy Board. Boards that still
use a pre-ADR-0019 layout are reported with LEGACY_LAYOUT; convert them with
`orbit migrate`.";

pub const DOCTOR_EXAMPLES: &str = "\
Examples:
  # Health check after a crash or merge
  orbit doctor

  # Clean up stale temp files and re-attach an orphan worktree
  orbit doctor --fix

  # Convert a pre-ADR-0019 Board to a standalone Board folder
  orbit migrate

  # Inspect the discovery trace and reported issues as JSON
  orbit doctor --json

  # Diagnose the shared Board from a member Repository
  cd api && orbit doctor

  # List the Board's member Repositories
  orbit repo list";

pub const SYNC_LONG: &str = "\
Commits pending board changes, usually the lease updates written by heartbeat, to
the board branch. Heartbeats deliberately do not commit on every call; a later
mutation, or this command, persists them. This command never pushes: pushing to a Board host is `orbit board sync`, and Remote Issue auto-push is opt-in via `orbit remote auto-push on|off`.

Use sync after a long heartbeat-only period, or when doctor reports uncommitted
Board changes.";

pub const SYNC_EXAMPLES: &str = "\
Examples:
  orbit sync
  orbit sync --json";

pub const INDEX_LONG: &str = "\
Inspect or rebuild the derived read index — the opt-in `[index]` module
(ADR 0022). With `index.enabled = true` in config.toml, read commands
(`list`, `ready`, `search`, `show`, `tree`, `prime`, `digest`, `export`)
reuse cached Issue parses under `<orbit>/cache/index.json`, re-parsing only
the files whose metadata changed since they were indexed.

The index is a cache, never a source of truth: Issue files and Git history
always win. `orbit index status` reports its state; `orbit index rebuild`
forces a full rebuild from the Issue files.";

pub const INDEX_EXAMPLES: &str = "\
Examples:
  # Opt the Board in, then check what the index holds
  orbit index status --json

  # Force a rebuild from the Issue files
  orbit index rebuild";

pub const INDEX_STATUS_EXAMPLES: &str = "\
Examples:
  orbit index status
  orbit index status --json";

pub const INDEX_REBUILD_EXAMPLES: &str = "\
Examples:
  orbit index rebuild
  orbit index rebuild --json";

pub const REMOTE_LONG: &str = "\
Connects an Orbit Board to Remote Trackers. A Remote Tracker is an external
issue tracker behind Orbit's provider-neutral port; the built-in adapter is
GitHub. Each durable Issue can map one-to-one to a Remote Issue identified by
Remote Project and issue id. Orbit owns linked titles, bodies, statuses,
labels, and supported metadata. Sync is explicit unless the Board opts into
`[remote] auto_push = true`, which pushes mapped changes after a local
mutation; `orbit remote auto-push on|off` toggles that setting and commits it
to the Board. Auto-push is push-only: it never pulls, never overwrites a
remote conflict, and never creates an Issue for an existing Local Issue. It
detects field-level conflicts and never maps Remote assignees to Orbit
claims.

`orbit remote connect` detects the `origin` Git remote and configures the
GitHub adapter; for a personal-account origin it leaves the Board unchanged
and reports the exact `config.toml` entries to add. `orbit remote connect
--fields` resolves and stores the mapped organization Issue Fields; add
`--validate-only` to check without writing, or `--create-fields` to create
missing fields (requires organization administrator access). `orbit remote
disconnect` removes a Remote Project from the Board. `orbit remote list`
shows the connected Remote Projects; `orbit remote status` is a read-only
health report of authentication, scopes, Remote Projects, Issue Fields when
applicable, pending changes, conflicts, unsupported relationships, and the
next recommended action.

`orbit remote issues refresh` rebuilds the cached Remote Issue catalog for
every connected Remote Project; `orbit remote issues list` browses the cache
with filters and never fetches issue bodies; `orbit remote issues show` fetches
one Remote Issue live. `orbit remote import` previews selected Remote Issues
or, with `--apply`, creates Local Issues or links them to existing Issues via
`--link REMOTE_ISSUE=TASK`; the tracker is never written. `orbit remote link`
attaches an existing Local Issue to a Remote Issue. `orbit remote detach`
previews or applies detaching a Linked Issue from its Remote Issue while
keeping the identity as inactive provenance; `orbit remote reattach` reverses
it after review. `orbit remote create` previews one or more Local Issues by
default; pass `--apply` to create Remote Issues and persist their links; done
and cancelled Issues also require `--include-closed`. `orbit remote sync`
previews field-level synchronization for Linked Issues; pass `--apply` to
write. Conflict resolutions use `--resolve FIELD=orbit|remote`. `orbit
doctor` also checks Remote Tracker configuration when a tracker is enabled.
With auto-push enabled, priority, type, comments, claims, checkpoints, and
relationships do not trigger a push; use `orbit --no-sync <command>` or
`ORBIT_NO_AUTO_SYNC=1` for a local-only mutation.";

pub const REMOTE_EXAMPLES: &str = "\
Examples:
  orbit remote status
  orbit remote status --json
  orbit remote connect
  orbit remote connect --json
  orbit remote connect --fields
  orbit remote disconnect owner/repo
  orbit remote list
  orbit remote issues refresh
  orbit remote issues list --project owner/repo --state open --label bug
  orbit remote issues list --text authentication --unlinked
  orbit remote issues show owner/repo#42
  orbit remote import owner/repo#42 owner/repo#8
  orbit remote import owner/repo#42 --link owner/repo#42=orb-a7b2c9 --apply
  orbit remote link orb-a7b2c9 owner/repo#42
  orbit remote detach owner/repo#42
  orbit remote detach owner/repo#42 --apply
  orbit remote reattach owner/repo#42
  orbit remote reattach owner/repo#42 --apply
  orbit remote create orb-a7b2c9                 # preview only
  orbit remote create orb-a7b2c9 --apply
  orbit remote create orb-a7b2c9 orb-d4e5f6 --project owner/repo --apply
  orbit remote create orb-d4e5f6 --include-closed --apply
  orbit remote sync orb-a7b2c9
  orbit remote sync orb-a7b2c9 --apply
  orbit remote sync orb-a7b2c9 --resolve title=orbit --apply
  orbit remote auto-push on
  orbit remote auto-push off";

pub const REMOTE_STATUS_EXAMPLES: &str = "\
Examples:
  orbit remote status
  orbit remote status --repo owner/repo
  orbit remote status --json";

pub const REMOTE_CONNECT_EXAMPLES: &str = "\
Examples:
  # Detect the origin remote and connect its Remote Tracker
  orbit remote connect
  orbit remote connect --json

  # Connect an explicit Remote Project
  orbit remote connect acme/widget
  orbit remote connect github:acme/widget

  # Resolve and store the tracker's mapped fields
  orbit remote connect --fields
  orbit remote connect --fields --validate-only
  orbit remote connect --fields --create-fields";

pub const REMOTE_DISCONNECT_EXAMPLES: &str = "\
Examples:
  orbit remote disconnect acme/widget
  orbit remote disconnect github:acme/widget";

pub const REMOTE_LIST_EXAMPLES: &str = "\
Examples:
  orbit remote list
  orbit remote list --json";

pub const REMOTE_ISSUES_EXAMPLES: &str = "\
Examples:
  orbit remote issues
  orbit remote issues --state open --label bug
  orbit remote issues list --text authentication --unlinked";

pub const REMOTE_ISSUES_REFRESH_EXAMPLES: &str = "\
Examples:
  orbit remote issues refresh
  orbit remote issues refresh --json";

pub const REMOTE_ISSUES_LIST_EXAMPLES: &str = "\
Examples:
  orbit remote issues list
  orbit remote issues list --state open --label bug
  orbit remote issues list --project acme/widget --text authentication --unlinked
  orbit remote issues list --linked --json";

pub const REMOTE_ISSUES_SHOW_EXAMPLES: &str = "\
Examples:
  orbit remote issues show acme/widget#42
  orbit remote issues show github:acme/widget#42
  orbit remote issues show https://github.com/acme/widget/issues/42";

pub const REMOTE_IMPORT_EXAMPLES: &str = "\
Examples:
  # Preview selected Remote Issues; nothing is written
  orbit remote import acme/widget#42 acme/widget#8

  # Link one Issue to an existing Local Issue, then apply
  orbit remote import acme/widget#42 --link acme/widget#42=orb-a7b2c9 --apply";

pub const REMOTE_LINK_EXAMPLES: &str = "\
Examples:
  orbit remote link orb-a7b2c9 acme/widget#42
  orbit remote link orb-a7b2c9 https://github.com/acme/widget/issues/42";

pub const REMOTE_CREATE_EXAMPLES: &str = "\
Examples:
  orbit remote create orb-a7b2c9                 # preview only
  orbit remote create orb-a7b2c9 --apply
  orbit remote create orb-a7b2c9 orb-d4e5f6 --project acme/widget --apply
  orbit remote create orb-d4e5f6 --include-closed --apply";

pub const REMOTE_DETACH_EXAMPLES: &str = "\
Examples:
  orbit remote detach acme/widget#42
  orbit remote detach acme/widget#42 --apply
  orbit remote detach orb-a7b2c9 --apply";

pub const REMOTE_REATTACH_EXAMPLES: &str = "\
Examples:
  orbit remote reattach acme/widget#42
  orbit remote reattach acme/widget#42 --apply
  orbit remote reattach orb-a7b2c9 --apply";

pub const REMOTE_SYNC_EXAMPLES: &str = "\
Examples:
  orbit remote sync
  orbit remote sync orb-a7b2c9
  orbit remote sync orb-a7b2c9 --resolve title=orbit
  orbit remote sync orb-a7b2c9 --resolve title=orbit --apply
  orbit remote sync orb-a7b2c9 --apply --direction pull";

pub const REMOTE_AUTO_PUSH_EXAMPLES: &str = "\
Examples:
  orbit remote auto-push on
  orbit remote auto-push off
  orbit remote auto-push enable          # alias for on
  orbit remote auto-push disable         # alias for off";

pub const TRIAGE_LONG: &str = "\
Review Issues and apply approved metadata changes on the Orbit Board first.

Triage only touches Orbit-owned `component`, Issue-level `verification`, and canonical triage/category
labels. It works on Local Issues and Linked Issues alike; for a Linked Issue, only the Remote
Project's Mapped fields can be proposed, since those are the only fields a later sync publishes.
It does not change Issue title, body, status, or open/closed state, and it does not run
verification commands. After approving a review or `triage apply --approve` on a Linked Issue,
publish changes with `orbit remote sync`.

Agents draft a proposal JSON file and run `triage review` to see a field-by-field preview. With a
proposal file and both stdin and stdout connected to a terminal, review prompts for explicit
approval or cancellation; only `y` or `yes` applies changes. Without both terminals, review only
prints the preview and never waits for input. `--json` remains non-interactive, and
`--proposal-file -` reads JSON from stdin.

`orbit triage` rejects a proposal whose resulting labels contain more than one state role or more
than one category role, with `TRIAGE_INVALID_PROPOSAL`.

Review and apply change the Orbit Board only. A Remote Tracker is unchanged until an explicit
sync command. When evidence is insufficient, record `uncertainty` and leave
metadata unchanged.";

pub const TRIAGE_EXAMPLES: &str = "\
Examples:
  orbit triage context orb-a7b2c9 --json
  orbit triage review orb-a7b2c9 --proposal-file proposal.json
  orbit triage review orb-a7b2c9 --proposal-file proposal.json --json
  orbit triage review orb-a7b2c9 --proposal-file - --json < proposal.json
  orbit triage apply orb-a7b2c9 --proposal-file proposal.json --approve --json";

pub const TRIAGE_CONTEXT_EXAMPLES: &str = "\
Examples:
  orbit triage context orb-a7b2c9 --json";

pub const TRIAGE_REVIEW_EXAMPLES: &str = "\
Examples:
  orbit triage review orb-a7b2c9 --proposal-file proposal.json
  orbit triage review orb-a7b2c9 --proposal-file proposal.json --json
  orbit triage review orb-a7b2c9 --proposal-file - --json < proposal.json";

pub const TRIAGE_APPLY_EXAMPLES: &str = "\
Examples:
  orbit triage apply orb-a7b2c9 --proposal-file proposal.json --approve --json
  orbit remote sync orb-a7b2c9 --direction push --apply";

pub const BOARD_LONG: &str = "\
Manage the Board's host repository (ADR 0019). A Board has no host by default —
its history stays on this machine — or exactly one host whose remote stores the
Board's `orbit` branch. `board host` shows, sets, or clears the host;
`board sync` fetches, merges Orbit-aware, and pushes. Set `board.host_sync =
auto` (`orbit board host --sync auto`, or `orbit init --host=... --sync auto`) to also sync at `orbit prime`
and after every committed mutation; automatic failures are warnings, never
errors.";

pub const BOARD_EXAMPLES: &str = "\
Examples:
  orbit board host
  orbit board host ./host-repo
  orbit board host git@github.com:org/board-host.git
  orbit board host --none
  orbit board sync
  orbit board sync --resolve orb-a1b2c3.title=host --json";

pub const BOARD_HOST_LONG: &str = "\
Show, set, or clear the Board host. The host may be a member Repository name,
a local repository path, or a git URL; the Board's `orbit` branch is pushed
there. A member Repository name — or its `owner/repo` origin identity —
resolves to that Repository's `origin`, or its local path when it has none.
A local repository path resolves to its `origin` remote when it has one.
When the host already serves an `orbit` branch it must hold a Board with
the same Slug — one Board per host. `--none` clears the local configuration and
removes the local `host` remote; it never deletes the remote `orbit` branch.";

pub const BOARD_HOST_EXAMPLES: &str = "\
Examples:
  orbit board host
  orbit board host ../board-host
  orbit board host https://github.com/org/board-host.git
  orbit board host --none";

pub const BOARD_MOVE_LONG: &str = "\
Move the Board folder to DIR. The Board's Git history moves with it. Orbit
rewrites the `.orbit/board` pointer file to name the new folder — or, when DIR
is the anchor's `.orbit/board`, restores the hidden layout — adds DIR to the
enclosing repository's `.git/info/exclude`, and repoints member Repository
links. DIR must not exist or must be an empty directory, and must be on the
same filesystem. The Board host and `cache/` are unchanged.";

pub const BOARD_MOVE_EXAMPLES: &str = "\
Examples:
  orbit board move issues
  orbit board move ~/src/acme/hub/issues
  orbit board move .orbit/board";

pub const BOARD_VIEW_LONG: &str = "\
Serve the Board as a web page from a foreground local server. The server binds
127.0.0.1 only, prints a URL whose fragment carries a per-run token, and opens it
in the default browser unless --no-open is given. The page polls one snapshot
endpoint; it adds no state of its own. Stop it with Ctrl-C.";

pub const BOARD_VIEW_EXAMPLES: &str = "\
Examples:
  orbit board view
  orbit board view --no-open --port 4747 --by alice";

pub const BOARD_SYNC_LONG: &str = "\
Synchronize the Board with its host: commit pending changes, fetch the host's
`orbit` branch, merge, and push — never rebase, never force-push. Different
Issues merge, different fields of the same Issue merge, and Comments union.
Assignments resolve by the earlier lease start; the loser gets a comment telling
them their assignment lost. A same-field conflict stops the sync with
BOARD_SYNC_CONFLICT; rerun with `--resolve FIELD=local|host` (repeatable) to
pick a side per field. `config` resolves config.toml and `<task-id>` resolves a
whole Issue file.";

pub const BOARD_SYNC_EXAMPLES: &str = "\
Examples:
  orbit board sync
  orbit board sync --resolve orb-a1b2c3.title=local --resolve config=host
  orbit board sync --json";

pub const CAPABILITIES_LONG: &str = "\
Prints the contract handshake for this Board: the contract version this orbit
binary speaks, the contract version the Board declares in config.toml, whether
they are compatible, the optional modules the Board has enabled (Remote
Trackers, workspace scoping), and the Board's workflow — its template or
custom definition, initial status, statuses with categories, and named
transitions.

Unlike every other Board command, capabilities reads config.toml leniently and
still answers when the Board's contract is newer than this binary's; every
other command refuses such a Board with CONTRACT_VERSION_UNSUPPORTED. Use it to
negotiate the contract before running Board commands.";

pub const CAPABILITIES_EXAMPLES: &str = "\
Examples:
  orbit capabilities
  orbit capabilities --json | jq '.data.workflow.initial'";

pub const SCHEMA_LONG: &str = "\
Print the JSON Schema of the command registry: every public command with its
CLI path, summary, MCP tool mapping, argument schema, and safety annotations
(readOnly, destructive, idempotent). The registry in src/registry.rs is the
single description behind the MCP tools, this output, and the generated
section of docs/commands.md.

With COMMAND — a command path like `remote issues refresh` or a bare name like
`ready`, or an MCP tool name like `create` — prints just that entry. `--docs`
prints the generated docs/commands.md reference section instead of JSON.";

pub const SCHEMA_EXAMPLES: &str = "\
Examples:
  orbit schema
  orbit schema ready --json
  orbit schema remote issues refresh
  orbit schema create
  orbit schema --docs";
