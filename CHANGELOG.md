# Changelog

## 0.21.2 - Unreleased

- The landing page presents Columns and Queue equally in a large, theme-selectable preview, with readable feature crops, outcome-led captions, accessible image enlargement, and a shorter introduction.
- Dependency highlighting uses a compact, user-controlled video with a static poster and captions instead of an uncontrolled animated PNG. Image links and the Queue screenshot remain usable without JavaScript.

## 0.21.1 - Unreleased

- Add a public landing page with installation commands, a demo Board screenshot, and an agent workflow walkthrough. GitHub Actions publishes only `site/` to GitHub Pages; project documentation and Issue files stay outside the artifact.

## 0.21.0 - Unreleased

- Board Columns support ascending and descending sorting by Board order, configured Priority, numeric Issue key, Created, Updated, and Title. Parent groups stay together; sort choices persist per Board and restore through URLs and browser history.
- The Board toolbar groups search and filtering, moves display preferences into View options, and provides contextual sort directions and a bordered keyboard-shortcuts button. Desktop controls align; phone and tablet layouts keep controls and open preferences within the viewport.

## 0.20.1 - Unreleased

- The Board details Overview shows the description's first section instead of looking for a User stories heading. An Issue's `overview` Property (`{"sections": [...]}`) names other sections to show, in order, within the 200-word preview.
- Deck cards always open Issue details when clicked or activated with Enter. Bottom-right expand/collapse icons on Parent cards control the pile, so Parent epic details remain accessible with **Group into decks** enabled.

## 0.20.0 - Unreleased

- Description headings have a clear type hierarchy, and sub-issue rows use status icons (including a check for completed work) alongside status text.

- Board Issue details use a compact overview before User stories, with **See more** opening a complete Issue modal containing the full description, sub-issues, comments, properties, and relationships. Compact navigation rows jump into the modal; narrow screens use a full-screen sheet.
- Move actions live in the Issue header menu; the repeated Move section and duplicate metadata/badges are removed. Claim timing stays with the assignee, while attention and next-step text share one contextual section.

## 0.19.3 - Unreleased

- Board details offer retry for failed description/comment loads and access to all comments. Wider panes, wrapping linked titles, a sticky header with Move/Close controls, grouped secondary metadata, and earlier checkpoints improve reading and navigation in Columns and Queue.

## 0.19.2 - Unreleased

- Board view keeps Collapse empty lanes, Group into decks, and keyboard shortcut help visible beside Filters, with wrapping on narrow screens. Queue explains that the disabled view preferences are available in Columns layout.

## 0.19.1 - Unreleased

- Board Queue puts all Issues needing attention first, including Pending human actions and Parents ready to close. Readiness counters distinguish agents and people from lane totals.
- Empty lanes can collapse automatically while keeping counts and drop targets. Mobile Queue keeps assigned identities visible.
- Completed Queue history starts collapsed and loads 50 Issues at a time; search and selected-Issue links reveal matching history. View completed brings its destination into view.
- Search and Filters remain visible at every width; secondary controls and the run-folder path sit behind Filters, with a compact Live indicator in the header.
- Board Columns always show an epic's same-lane sub-issues spread beneath it, even with the Decks switch off.

## 0.19.0 - 2026-12-11

**Breaking change for users of the `orbit setup mattpocock` overlays.** Orbit is an issue tracker; agent workflow belongs to the tools that use it ([ADR 0025](./docs/adr/0025-orbit-is-an-issue-tracker.md)).

- Removed the bundled overlays and their `.agents/skills` installation and `.claude/skills` links. Install and manage consumer workflow skills separately. Previously installed skill files are not migrated or removed automatically.
- Removed the built-in `mattpocock` profile. Boards that applied it keep their workflow in `config.toml`; setup does not migrate that configuration. File-based profiles remain supported through `orbit setup <path-or-name>`.
- Removed the `ORBIT MATTPOCOCK` ticket-creation block writer. Project setup now writes only the two tracker guides and generic `ORBIT INTEGRATION` instructions in `AGENTS.md`. Existing legacy blocks are not removed automatically.
- The tracker guides are neutral references: publish with `orbit add`, triage-role labels, and optional caller-provided parents and Dependencies. No epic hierarchy, batch plan, or custom triage transitions are required. Hold labels follow `board.non_ready_labels`; detailed native operations link to the command reference.
- `orbit doctor` and `orbit capabilities` no longer warn about installed mattpocock-skills versions.

## 0.18.0 - 2026-12-11

- Board view groups identity, summary counters, and layout in a compact header with aligned desktop filters and a responsive Filters disclosure. Counter details retains the individual filters without shifting the desktop Board.
- Completed-only Boards show an all-caught-up state and View completed action; the completed-window picker and older-results actions explain their effects.
- Narrow-screen Issue details contain keyboard focus, while larger text, wrapping labels, touch targets, card selection, and visible Move actions improve interaction.
- Board view URLs preserve filters, layout, completed windows, and selected Issues across reload and Back/Forward navigation; authentication remains separate from view state.

## 0.17.0 - 2026-12-11

- `orbit show` and `orbit comment list` render Markdown in Issue bodies and comments (headings, emphasis, lists, task lists, tables, links, code fences); `--json` still returns the raw Markdown.

## 0.16.1 - 2026-12-10

- Board view shows the run folder: the tab title leads with Orbit (`Orbit · <name>`), the header keeps the Orbit brand, and a full-width line under the header shows the folder name and absolute path.
- Board view renders Issue descriptions as markdown and opens them in a modal.
- Board view outlines a card's Parent and sub-issues on hover.
- Board view "Group into decks" switch piles a Parent Issue's same-lane sub-issues beneath its card (ADR 0023 amendment).

## 0.14.0 - 2026-12-09

- `orbit setup mattpocock` makes the `orbit-to-tickets` layout the default for creating tickets: the generated publish section in `docs/agents/issue-tracker.md` now prescribes one `orbit batch` plan — spec parent (`type: epic`), a Source Key and `repository` per ticket, `depend` edges, a `ready-for-agent` transition, and a `--dry-run` shown to the user before apply — plus a single-ticket `orbit add` path and a no-`batch` fallback. At project scope it also manages a `Creating Orbit tickets` block in `AGENTS.md` and `CLAUDE.md` under new `ORBIT MATTPOCOCK` markers, so agents turning prompt-driven work into tickets follow the same layout whether or not a skill is running; the block coexists with a harness's `ORBIT INTEGRATION` block in the same file (combined installs compose instead of conflicting), and `--remove` drops only it.
- Board view lanes rework: the Blocked and Todo columns become **Backlog** (`todo`-category Statuses that are neither the Ready Status nor a hold Status — drops still run `defer`) and **Pending** (open, not-started Issues outside Backlog that can't be claimed — a hold Status or the Ready Status with a reason). Each Issue in the snapshot carries its `pending_reasons` — Blocked (open Dependency or a `blocked` Status), Waiting (a blocking Link to an external reference), Needs a human — rendered as one chip per reason; Pending refuses drops and a Blocked-reason Issue still moves only to a `canceled` Status. Every lane now collapses to the Done-style strip (per-browser state in `localStorage`, drops unchanged, ←/→ skips collapsed lanes; only Done starts collapsed), and the Queue sections are Needs a human, In progress, Up next, Pending, Backlog, Closed recently.
- `[policy.close]` adds policy-driven closing of Close Candidates: when an operation newly lands an Issue in a closed Status (`done`, `cancel`, a named `transition`, `review` approve, or the same inside `orbit batch`), Orbit walks its ancestors and applies each eligible Parent Issue's mode — `auto` closes it through the Workflow's closing transition with an audit Comment, `suggest` records a Close Candidate Comment without closing, `off` (the default when the table is absent) changes nothing. Per-type overrides sit beside a `default` mode; the walk cascades upward, `[policy]` rules still enforce on auto-closed Parents, and a skipped Parent reports a warning instead of failing the triggering operation.

## 0.13.1 - 2026-12-02

- `orbit setup mattpocock` also exposes each overlay to Claude Code, which does not read `.agents/skills/`: `.claude/skills/<name>` is a relative symlink to `../../.agents/skills/<name>` (a managed copy where symlinks fail). Re-runs report `unchanged`, `--remove` deletes the links, and a hand-made `.claude/skills/<name>` is reported `skipped` and never overwritten. Setup no longer prints the "commit the generated files" hint when the root is not inside a git work tree (for example a Board anchor).

## 0.13.0 - 2026-12-01

- `orbit doctor` and `orbit capabilities` warn when the installed mattpocock-skills version is outside the `mattpocock` profile's tested range (`[upstream] tested_from`/`tested_below`, half-open); a malformed range is now a profile error. A conformance test (`tests/setup_conformance.rs`) executes every upstream tracker operation against a Board. The `implement-spec` overlay now defers `approve` until after the ticket's merge and fixes the integration branch (`integration/<spec-id>`) and implementer name (`impl-<ticket key>`) so the ticket-id-only brief is enough.

## 0.12.4 - 2026-11-27

- CI version bump checks use the pull request event's base and head commits, keeping reruns stable when `main` advances.

- Issues record `resolved_at` when they move into a `done` or `canceled` Status (kept across closed-to-closed moves, cleared on reopen) and `orbit list|show|ready --json` expose it (ADR 0024). The Board view's Closed columns now filter on it instead of `updated_at`, so editing a closed Issue no longer makes it look newly closed.
- Board view Closed window: a "Closed:" dropdown (24 hours, 3 days, 1 week, 1 month, All, Custom range) with a remembered choice, and a team default set by `[board_view] closed_window` (`<N>h|d|w` or `all`, default `14d`, read at startup). An invalid value falls back to `14d` and `orbit doctor` reports `CLOSED_WINDOW_INVALID`.

## 0.12.0 - 2026-11-24

- Added `orbit board view`: a kanban of the Board in your browser, served on `127.0.0.1` while the command runs (ADR 0023). Two layouts, Columns and Queue, switched from the header; filters for text, Type, Assignee, Repository and Epic; Needs a human, Stale and claim highlighting; and a keyboard Move menu (`m`). Dragging a card or picking a move runs the same `orbit` command a person would type, with `--if-version`, as the human named by `--by` (default `ORBIT_AGENT`, then `USER`); Take over and Release are offered only on Stale Issues and always ask first. Every API call needs the per-run token from the printed URL, and the page loads nothing from outside the binary. `--port` picks the port (default: any free one) and `--no-open` skips launching a browser. The capability vocabulary gains `board-view`.
- Board view polish: a flat console-style theme (dark palette with a tuned light mode) with a connected status strip and a live "Live · synced HH:MM:SS" / "Offline since HH:MM — retrying" line; the Queue groups its Ready section as "Up next" and keeps badges in their own column so long titles cannot clip them. Keyboard covers the whole board — `/` search, arrows or `j`/`k` between Issues and columns, Enter to open, `m` for the move menu, `?` for a shortcut sheet — and Esc closes the drawer or menu back to the element that opened it. Toasts sit bottom-centre, errors stay until dismissed, a banner offers "Clear filters" when filters hide Issues, the collapsed Done column is a real button, and the page serves `/favicon.svg`.
- The Board contract version is now `1.1.0`, so an `orbit` 1.0.x binary refuses a Board created or migrated by this build with `CONTRACT_VERSION_UNSUPPORTED`.
- `orbit changes`/`orbit history` batch their Git calls: the commit log carries `--name-status -z` (with `--diff-merges=first-parent` and `--root`) instead of one `git diff`/`diff-tree` per commit, and every `rev:path` blob the feed reads is fetched in a single `git cat-file --batch` shared with `read_tree_blobs`.
- `orbit ready --strategy critical-path` builds the blocking-dependent index in one pass over the links instead of scanning every Task per Task, so critical-path scoring is no longer quadratic on large Boards; ordering is unchanged.

## 0.11.0 - 2026-11-17

- `orbit changes --limit N` keeps the oldest events (whole commits) and returns a `cursor` at the last returned commit plus `truncated`, so paging forward never skips events; the feed range is pinned to the resolved head and diffs run with `--no-renames`.
- Policy: `distinct_from` now applies to closing transitions (the pre-transition holder is the actor, compared case-insensitively); `wip_limit` only gates a Task entering the limited status or category; the `orbit` and `evidence` property owners can no longer be set by hand (`property set` is refused) and `require_properties = ["evidence"]` needs a submitted evidence item. `submit` evidence keeps the newest items within the property size limit.
- `orbit list|ready --parent` accept project keys; `ready --claim` skips a candidate a claim policy refuses instead of failing the whole queue; `ready --limit 0` is rejected. Pagination cursors are bound to the query that produced them. Search treats double-quoted spans as phrases, matches assignees case-insensitively, and rejects a repeated `repository:`. `list`/`search` build summaries only for the returned page unless `--filter` is used; `prime --max-tokens` budgets the JSON payload as well as the text.
- `orbit answer` hands the Issue back to the claim holder recorded at ask time and no longer promotes an Issue the ask never moved. Remote pull/import use the workflow's resolution names, clear the claim on closed Issues, and import with the Board's default type.
- The derived index no longer rewrites itself on a fully cached read, re-reads files modified within two seconds of the last write, and is discarded when the binary version changes. `board sync` reads each revision with one `git cat-file --batch`. Scheduler `touches` paths are normalized (`./src/`, `..`, `.`), and work parked in review keeps its author's paths.
- **Breaking:** `[[hooks]]` commands now run only on machines that set `ORBIT_TRUST_HOOKS=1`, because `config.toml` is synced with the Board and hook commands are untrusted input on any machine that did not write them. Without it, writes warn `HOOKS_UNTRUSTED` and run nothing. Spawned hook processes are now reaped.
- `--idempotency-key` is bound to the request: reusing a key for a different command line fails with `IDEMPOTENCY_KEY_REUSED` instead of replaying the first result.
- A Board without `contract` in `config.toml`, or on an older major contract, fails with `MODEL_NOT_MIGRATED` and a hint to run `orbit migrate model`. `orbit migrate model --apply` now takes the Board lock before reading any Issue, allocates keys in creation order, and warns about problems that already existed.
- MCP tools pass positional values after `--`, so titles such as `--dir=/x` or `-1 fix` stay data; ids starting with `-` are rejected. `orbit show` renders links with their inward name (`is blocked by`).
- Board event hooks and the derived read index (ADR 0022 opt-in modules). `[[hooks]]` rules in `config.toml` bind feed event kinds (`issue.created`, `issue.transitioned`, ..., or `*`) to shell commands fired after a write commits — spawned detached via `/bin/sh -c` with `ORBIT_EVENT_JSON` and friends in the environment, so a hook can never block or fail a write; hook output appends to `cache/hooks.log`. `[index] enabled = true` turns on a rebuildable Task-parse cache at `<orbit>/cache/index.json` that `list`, `ready`, `search`, `show`, `tree`, `prime`, `digest`, and `export` load through, re-parsing only files whose length/mtime changed; Task files stay the only source of truth. `orbit index status` and `orbit index rebuild` (also MCP tools `index_status`/`index_rebuild`) inspect and rebuild it. `orbit capabilities` reports `hooks`/`index` modules and both join the binary's capability vocabulary. The module exists because the ADR 0022 gate benchmark measured the plain scan past one second on a 10k-Task Board; the numbers are in `docs/benchmarks.md`.
- Opt-in ready-queue scheduler strategies (ADR 0022): `orbit ready --strategy NAMES` or `scheduler.strategy` in `config.toml` selects comma-separated strategies applied after filtering — `default` keeps the kernel `(priority, created_at, id)` order; `critical-path` claims work that unblocks the longest dependency chain first; `touches` refuses a `--claim` whose `touches` Property paths (`{"paths": [...]}`) overlap another assignee's declared paths, so two agents never receive overlapping touches; `capability` prefers Tasks whose `capabilities` Property requirements (`{"requires": [...]}`) fit the claiming agent's `[scheduler.capabilities]` entry; `wip` refuses `--claim` past `scheduler.wip_limit` held Tasks with `meta.reason: "WIP_LIMIT"`. The `ready` MCP tool accepts `strategy`, `orbit capabilities` reports a `scheduler` module, and `scheduler` joins the binary's capability vocabulary.
- Query surface for Issue search and inspection: `orbit search <query>` matches free text plus repeatable `key:value` qualifiers (`status:`, `assignee:`, `label:`, `type:`, `priority:`, `component:`, `repository:`) and returns a `snippet` per hit; `orbit list` and `orbit search` paginate with a stable keyset cursor (`--limit`, `--cursor`, `data.next_cursor`) that does not shift under writes; both accept `--filter` (a JSON object of summary-field predicates, validated against the summary schema) and `--fields` (a comma-separated projection with dotted paths), and `show --fields` projects the detail object the same way. `orbit digest <id>` returns a compact Issue digest and, on parents, a subtree `rollup` with `done`/`cancelled`/`blocked`/`open`/`by_status` counts. `orbit prime --max-tokens N` caps the rendered context at roughly N tokens (~4 characters each), trimming listings first and reporting `budget.truncated` when the budget is exceeded. `search` and `digest` are also MCP tools.
- Orbit ships its first built-in profile: `orbit setup mattpocock` applies the declarative `mattpocock` profile (workflow `Triage`/`Needs Info`/`Ready`/`In Progress`/`Done`/`Cancelled`, role transitions for `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, and `wontfix` with resolution `Won't Do`, `ready-for-human` mapped to the `human` assignee kind, and `bug`/`enhancement` mapped to the `bug`/`story` Issue types) and regenerates the `docs/agents/issue-tracker.md` and `docs/agents/triage-labels.md` guides from that vocabulary. Re-running `orbit setup mattpocock` on a board without one (for example CI or a fresh clone) warns that the profile is not applied instead of failing.
- **Breaking:** the JSON error envelope gains the RFC 9457-style problem fields `type` (`orbit://problems/<kebab-code>`), `title`, `detail`, and `hint` alongside the unchanged `code`, `message`, `retryable`, and `details`; human-mode errors print a `hint:` line. `config.toml` now carries `contract = "<semver>"` and every Board open refuses a Board whose contract is newer than the binary's with `CONTRACT_VERSION_UNSUPPORTED`. `orbit capabilities [--json]` (also an MCP tool) is the handshake: it reports the binary's and Board's contract versions, `compatible`, the enabled modules (`remote`, `workspace`), and the Board's workflow — and still answers on a Board the version gate refuses. Golden tests in `tests/contract.rs` pin the `add`, `ready`, `claim`, `show`, `transition`, and `batch` envelopes.
- Child-Board consolidation checks all imports before publishing, so a late Task collision leaves earlier imports untouched. Retrying accepts unchanged Tasks already imported with Repository attribution while preserving existing Comments and source Board backups.
- SubTasks can nest past one level on Boards that opt in: `board.max_subtask_depth` (1–4, default 1) in `config.toml` caps parentage depth, Task IDs extend to more dot-separated segments, `tree` shows every level with any Task as root, `list --parent`/`ready --parent` accept a SubTask parent when the Board allows more than one level, and `done --force`, `cancel --force`, and `reopen` walk the whole chain. Boards at the default behave exactly as before; see ADR 0021.
- `orbit batch --file PATH|-` applies many task operations under one lock in one commit, all or none, with `--dry-run`; references may use `key:<source key>`. The MCP tool `batch` does the same. See ADR 0020.
- `orbit claim` by the current holder renews that holder's lease (live or stale) instead of failing with `ALREADY_CLAIMED`.
- `orbit claim --worktree` claims a Task and creates `.worktrees/<id>` on branch `ticket/<id>` in the Task's Repository (falling back to the member Repository containing the current directory), replacing the manual worktree routine. The result carries `data.worktree` with `repository`, `path`, `branch`, and `created`. Branches checked out elsewhere are rejected before claiming; a later preparation failure returns `CLAIM_WORKTREE_FAILED` with the successful claim and underlying cause in error details, leaving the claim active for an explicit retry or release.
- `orbit add --source-key KEY` records a caller-chosen Source Key; adding again with the same key returns the existing Task (`meta.matched: true`). `show`, `list`, and `export` return `source_key`; `doctor` reports duplicates as `DUPLICATE_SOURCE_KEY`.
- `orbit annotation set <id> <owner> --value <json>` and `orbit annotation remove <id> <owner>` write Annotations; the MCP tool `annotate` does the same.
- Tasks carry Annotations: tool-owned JSON objects keyed by owner slug, returned by `show`, `list`, and `export` and shown by human `show`. `orbit export` `schema_version` is now `3`. `doctor` reports malformed Annotations as `INVALID_ANNOTATION`.
- `orbit remote disconnect` of the last GitHub project now removes `[remote.github]`, so `orbit doctor` no longer reports `GITHUB_REPO_NOT_LINKED`; default `[github]`/`[github.issue_fields]` tables are no longer written to `config.toml`, so `orbit migrate` leaves no legacy `[github]` section behind.
- `orbit init` inside a code repository uses that repository's local `user.name`/`user.email` for the new Board repository when no global identity is set.
- `orbit board move DIR` relocates the Board folder and repoints the `.orbit/board` pointer, the `.git/info/exclude` entry, and member Repository links.
- A Board host given as a local repository path now pushes to that repository's `origin` remote when it has one, so a code repository hosts the Board on its tracker instead of in a local branch.
- Bare `orbit init --visible` (and the interactive name prompt) now names the visible Board folder `issues` instead of `board`.
- **Breaking:** replaced `orbit github` with the provider-neutral `orbit remote` command surface (ADR 0018). There are no aliases or compatibility flags; `orbit github` and `orbit workspace issues` are rejected. The GitHub adapter, client, and `[github]`/`[remote.github]` configuration are unchanged — only the command names moved.

  | Old | New |
  | --- | --- |
  | `orbit github status` | `orbit remote status` |
  | `orbit github connect` | `orbit remote connect` |
  | `orbit github setup [--validate-only\|--create-fields]` | `orbit remote connect --fields [--validate-only\|--create-fields]` |
  | `orbit github repo link OWNER/REPO` | `orbit remote connect [TRACKER:]OWNER/REPO` |
  | `orbit github repo unlink OWNER/REPO` | `orbit remote disconnect [TRACKER:]OWNER/REPO` |
  | `orbit github repo list` | `orbit remote list` |
  | `orbit github adopt TASK ISSUE` | `orbit remote link TASK REMOTE_ISSUE` |
  | `orbit github create TASKS [--repo P] [--apply] [--include-closed]` | `orbit remote create TASKS [--project P] [--apply] [--include-closed]` |
  | `orbit github sync [TASK] [--direction D] [--apply] [--resolve F=orbit\|github]` | `orbit remote sync [TASK] [--direction D] [--apply] [--resolve F=orbit\|remote]` |
  | `orbit github auto-push on\|off` | `orbit remote auto-push on\|off` (writes `[remote] auto_push`) |
  | `orbit workspace issues refresh` | `orbit remote issues refresh` |
  | `orbit workspace issues list` | `orbit remote issues list` (or bare `orbit remote issues`) |
  | `orbit workspace issues inspect ISSUE` | `orbit remote issues show ISSUE` |
  | `orbit workspace issues import ISSUES [--link I=T] [--apply]` | `orbit remote import ISSUES [--link I=T] [--apply]` |
  | `orbit workspace issues detach ISSUE [--apply]` | `orbit remote detach ISSUE\|TASK [--apply]` |
  | `orbit workspace issues reattach ISSUE [--apply]` | `orbit remote reattach ISSUE\|TASK [--apply]` |

  Remote Issue identities are provider-neutral: `TRACKER:PROJECT#ID` (for example `github:acme/widget#42`), `PROJECT#ID`, or a tracker Issue URL. Task links are stored as `remote:` frontmatter; legacy `github:` links keep working and are materialized on write.
- **Breaking:** every Board folder is now its own Git repository on branch `orbit` (ADR 0019); the `board.storage` modes and the code-repository `orbit` branch are retired. Run `orbit migrate` (previews by default, `--apply` converts) to convert a pre-revamp Board; commands on an unmigrated Board fail with `BOARD_NOT_MIGRATED`. The conversion also rewrites `github:` frontmatter links to `remote:`, `repo:*` labels to the `repo` field, `[github]` configuration into `[[remote.projects]]` + `[remote.github]`, and seeds `board.areas` — in one commit.
- **Breaking:** `orbit link`, `orbit unlink`, and `orbit workspace` are removed. A Board now has member Repositories: repositories discovered under the Board's anchor folder are members automatically, and `orbit repo add` joins a Repository from outside it (writing the `.git/orbit/link` pointer). `orbit repo remove|list|refresh` manage membership and the rebuildable `.orbit/cache/member-repositories.json` inventory. `orbit init <ANCHOR>` on a folder that contains child Boards previews and merges them, preserving Task IDs, recording each Task's Repository, moving child prefixes to `id.accepted_prefixes`, and keeping the children under `<anchor>/.orbit/backups/`.

  Other removed commands and flags, with no aliases:

  | Old | New |
  | --- | --- |
  | `orbit doctor --migrate` | `orbit migrate [--apply]` |
  | `orbit workspace migrate` | `orbit migrate [--apply]`, or `orbit init <ANCHOR>` to merge child Boards |
  | `orbit workspace status` / `refresh` | `orbit repo list` / `orbit repo refresh` |
  | `orbit workspace setup` | `orbit setup` in each Repository |
  | `orbit link BOARD` (from a repository) / `orbit unlink` | `orbit repo add PATH` (from the Board) / `orbit repo remove REPOSITORY` |
  | `orbit init --global` | `orbit init` in `~` (an ordinary Board) |
  | `orbit list --all` (show closed work) | `orbit list --include-closed`; `--all` now widens to the whole Board |
- Added an optional Board host (ADR 0019): `orbit board host` sets or clears the repository whose remote stores the Board's `orbit` branch, `orbit board sync` fetches, merges Orbit-aware (different Tasks/fields merge, Comments union, earlier Claim wins, `--resolve FIELD=local|host` for same-field conflicts), and pushes — never rebased or force-pushed. `board.host_sync = "auto"` also syncs at `orbit prime` and after commits; `--no-sync`/`ORBIT_NO_AUTO_SYNC=1` suppresses it.
- `orbit migrate --apply` commits a worktree Board's uncommitted edits before converting it. It also refuses an existing target, a staging folder left by an interrupted run, and a Board folder whose files an enclosing repository tracks, all before it changes anything. `orbit board sync` re-checks the host's Slug before merging, holds the Board lock only around local steps, retries once when a concurrent sync races it, and runs host git commands without credential, passphrase or host-key prompts, with an HTTP stall timeout and an SSH connect timeout. A merge that leaves a Task done or cancelled drops any Claim on it. Host specs that start with `-` are rejected.
- Remote Tracker configuration is provider-neutral (ADR 0018): `[remote] auto_push`, `[[remote.projects]]`, and `[remote.github]` adapter settings replace `[github]`; legacy `[github]` config keeps working until `orbit migrate` converts it.
- `orbit list` and `orbit ready` inside a member Repository now scope to that Repository's Tasks plus Board-wide Tasks; `--all` widens to the whole Board (the former `--all` behavior moved to `--include-closed`).
- Task `area` values are free-form lowercase slugs constrained by `board.areas` (the fixed Area enum is gone), and Tasks record their owning Repository in the `repo` frontmatter field; `orbit add` fills it from the current Repository.
- `init --visible[=NAME]` creates a visible Board folder anchored by the `.orbit/board` pointer file, and `init --host[=REPO|URL]` sets the Board host at creation.
- The MCP `issue_*` tools were removed; the server exposes 14 Task tools plus the `orbit://tasks/{id}` resource.
- Remote output details (Remote Issue columns and filters) are hidden unless a Remote Tracker is configured or Task links exist; `--no-sync` is hidden from top-level help.

## 0.10.10 - 2026-11-09

- Maintenance release. No source or behavior changes since v0.10.9; this version republishes the existing Orbit binary and installers.

## 0.10.9 - 2026-11-09

- Fixed `orbit github create --apply` aborting the whole batch, and losing the created Issue number, when the Task link could not be written after the Issue was created. The failure is now reported per Task (`created: true`, with the Issue and an `orbit github adopt` next step) and the remaining Tasks continue. Internal: `orbit github create` and auto-push share one create-and-link path; auto-push now also closes the Issue for a terminal Task.
- Fixed `orbit doctor` on Windows missing absolute `--dir` Board paths in MCP configs whose command name differs in case from `orbit`/`orbit.exe` (for example `C:\Tools\Orbit.EXE`). Doctor now uses the same case-insensitive orbit-command match as `orbit setup`.
- Changed `orbit workspace doctor` to find local Boards with the same walk as `orbit workspace migrate`: it now reports Boards in repositories nested more than one level under the Workspace, and no longer follows symlinked directories. Internal: Board directory names (`.orbit`, `board`, `.board`) used by Workspace discovery are named constants.

## 0.10.8 - 2026-10-31

- Added a `devin` harness to `orbit init --agents` and `orbit setup`: project scope writes `.devin/rules/orbit.md`, `.devin/skills/orbit/SKILL.md`, and a `.devin/mcp_config.json` `mcpServers` entry; `--hooks` also installs the SessionStart hook in `.devin/hooks.v1.json` (user scope nests it under the `hooks` key of `~/.config/devin/config.json`). `setup all`, `orbit workspace setup`, detection, refresh, and `--check`/`--remove` cover Devin like the other harnesses.
- Fixed `orbit workspace issues` ignoring custom Issue Field names: the remote catalog hardcoded `Area`/`Verification`, so repositories configured with different `area_name`/`verification_name` showed empty values.
- Internal: consolidated duplicated health checks, comment-header handling, GitHub basic-mode gating, and sync field enumeration behind single-owner interfaces. No workflow changes.

## 0.10.7 - 2026-10-30

- Fixed repeated no-op label pushes in `orbit github sync`: labels were compared in list order, so a Task whose labels were sorted differently than the Issue looked changed on every sync (and could turn into a false conflict once both sides reordered). Labels are now compared as a set.

## 0.10.6 - 2026-10-30

- Added `orbit github auto-push on|off` to toggle `[github] auto_push` without editing `config.toml`. The command writes and commits the Board config, reports the previous value, and warns when enabling with zero or multiple available repositories because new Tasks cannot infer a single Issue destination. Automatic push stays push-only; pulling still requires `orbit github sync --apply --direction pull`.
- Renamed `orbit github create --include-terminal` to `--include-closed`. The new name matches the Board's "closed work" language and GitHub's closed Issue state; `--include-terminal` remains accepted as a hidden alias, and the refusal message now points at `--include-closed`. Done Issues still close with `state_reason: completed` and cancelled ones with `not_planned`.

## 0.10.5 - 2026-10-30

- Fixed `orbit init .` and `orbit init <existing-repo>`: a target that is already a Git working-tree root now initializes that checkout's `./.orbit` instead of passing the populated checkout to `git worktree add` and failing with `GIT_ERROR`. A non-empty explicit Board directory now returns `CONFIG_ERROR` with an actionable message.
- Added opt-in GitHub auto-push (`[github] auto_push = true`). `orbit add` creates an Issue when exactly one repository is available; mapped title/body/label/status/`area`/`verification` changes push after local mutations, claims add the reserved `orbit:in-progress` label, and `done`/`cancelled` use native `state_reason`. Auto-push is push-only, synchronous, never overwrites a remote conflict, and leaves existing Local Tasks unlinked. `--no-sync` and `ORBIT_NO_AUTO_SYNC=1` suppress it. See [ADR 0016](./docs/adr/0016-opt-in-auto-push.md).

## 0.10.4 - 2026-10-29

- `orbit list` now has an `ISSUE` column: `-` for a Local Task, `#N` for a Linked Task, and `~#N` for detached provenance. New `--linked` and `--local` filters scope the table without `--json`, and `orbit show` prints the full `owner/repo#N` link.
- Fixed Task frontmatter parsing so an indented `---` line inside a YAML block scalar no longer ends the frontmatter early. Linking an Issue whose body contains a Markdown horizontal rule previously wrote `github.last_sync.body` with an indented `---`, after which `orbit list`, `orbit show`, and `orbit doctor` reported `CORRUPT_TASK` for that Task.
- Added a `Publish npm` workflow that publishes the npm asset from an existing GitHub Release when the release pipeline's artifact smoke jobs are skipped or cancelled.

## 0.10.3 - 2026-10-29

- `orbit setup` and `orbit workspace setup` now write through an `AGENTS.md` symlink instead of replacing it with a regular file. Repositories that keep `AGENTS.md -> CLAUDE.md` retain the link after setup.
- Fixed the Windows-only `tests/discovery.rs`, `tests/doctor.rs`, and `tests/workspace_migrate.rs` assertions so CI compares platform paths component-wise and canonicalizes with `dunce`.

## 0.10.2 - 2026-10-29

- `orbit workspace migrate` now carries the legacy Workspace Board's configuration into a newly staged `<workspace>/.orbit/board` instead of replacing it with defaults. `[github]`, `[workspace]`, and Board policy settings are preserved; only `id.prefix`, `board.storage`, and `board.branch` are adapted to the new layout. The plan reports the source as `configuration_source`, so a migration no longer silently drops the organization, linked repositories, and resolved Issue Field IDs that `orbit workspace refresh` needs.
- `orbit workspace refresh` now infers `[github].organization` from direct child repository origins when every repository shares one GitHub owner, saves it to the Workspace Board, and reports `organization_inferred`. Mixed-owner Workspaces still require an explicit organization.
- `orbit workspace refresh --json` now includes the resolved `organization` and `organization_inferred`, matching the documented Workspace status contract.

## 0.10.1 - 2026-10-29

- Packaging patch. The Orbit binary is functionally identical to 0.10.0; this release fixes the packaged onboarding smoke so the release pipeline can publish to npm. It includes the Workspace Issue catalog (`orbit workspace issues`), `orbit workspace migrate`, Workspace-aware `doctor`, batched `orbit github create`, and the GitHub Projects documentation from 0.10.0.
- Fixed `scripts/onboarding-smoke.sh` and `scripts/onboarding-smoke.ps1` to run `orbit github create --apply` and assert the batched `data.tasks[]` result.

## 0.10.0 - 2026-10-29

- This release adds the Workspace Issue catalog: `orbit workspace issues refresh`, `list`, `inspect`, `import`, `detach`, and `reattach` browse GitHub Issues across included repositories and import them only on explicit request. `orbit workspace migrate` consolidates legacy Workspace and child-repository Boards, `orbit doctor` understands Workspaces, and GitHub sync becomes Orbit-authoritative. GitHub Projects are documented as a downstream view over Issues.
- Added `orbit workspace migrate` to preview and consolidate legacy Workspace and child-repository Boards into `<workspace>/.orbit/board`. It preserves source Boards, Tasks, comments, claims, Checkpoints, and relationships; remaps only colliding IDs; retains source prefixes as accepted legacy prefixes; reports config differences; blocks duplicate GitHub Issue identities; and supports resumable application with validation and rollback guidance.
- `orbit github create` now previews selected Local Tasks by default, supports explicit batches and terminal-task opt-in, and applies each Issue independently before persisting its stable Task link and sync baseline. Workspace exports infer a single included repository; linked Tasks are directed to sync instead of being duplicated.
- `orbit doctor` is Workspace-aware. From the Workspace root or any child repository it names the resolved Workspace/Board and reports layout problems, unreachable/stale/removed repositories, partial Issue-cache refreshes, migration remnants, duplicate GitHub identities, orphaned links, sync conflicts, and managed agent setup drift or collisions. Findings include severity, affected repository/Task/Issue, cause, and safe next action; doctor stays read-only unless `--fix` or `--migrate` is explicitly requested.
- Workspace catalog repositories are usable by `orbit github adopt`, `status`, and `sync` without a separate `orbit github repo link`. Linked status now reconciles an open Issue with a terminal Orbit status, and a remote `wontfix` change is surfaced even while the Issue stays closed. Removing a previously synced dependency or SubTask link now removes the supported GitHub relationship on the next explicit sync.
- `orbit doctor` now treats ordinary non-Git child directories such as `docs/` or `notes/` as informational warnings instead of findings, so they no longer make a Workspace unhealthy or produce a removal action. A directory that previously held a repository is still reported as stale.
- A successful `orbit github create --apply` on a Workspace Board now upserts the new Issue into the local Remote Issue cache. `doctor` no longer reports `GITHUB_ORPHAN_LINK` and `orbit workspace issues list --linked` sees the new link before the next explicit `orbit workspace issues refresh`; the upsert does not advance the catalog's last-refreshed time.
- Documented GitHub Projects as a downstream view over Issues, with Project setup steps, GitHub CLI examples, create/import/finish/cancel flows, state mapping, draft and custom-field limits, and troubleshooting. Orbit does not request Project scopes or synchronize ProjectV2 membership, Status, views, or custom fields; Project auto-add and item added/closed/reopened workflows are the supported integration, and GitHub's separate Auto-close issue workflow is the only path from a card move to an Issue change.

## 0.9.4 - 2026-10-28

- Treat `admin:org` and `write:org` as satisfying the `read:org` requirement for full GitHub mode. Organization administrators no longer receive a false `GITHUB_SCOPES_MISSING` warning.

## 0.9.3 - 2026-10-28

- Fixed live GitHub GraphQL calls to use `gh api graphql` and a complete query document. Organization Issue Field discovery and creation now work against the real GitHub API; the previous release only worked through the local fixture client.

## 0.9.2 - 2026-10-28

- Fixed live GitHub organization Issue Field discovery. GitHub exposes the `IssueFields` union with concrete field types, so `orbit github setup` and `orbit github setup --create-fields` now query those concrete types instead of the non-existent `IssueField` type. This is required for organization-backed setup against the current GitHub GraphQL API.

## 0.9.1 - 2026-10-28

- Wayfinder children are SubTasks labelled `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling`, or `wayfinder:task`. Map membership is the parent edge (`orbit list --parent` / `orbit ready --parent`). Claims stay Orbit leases; GitHub assignees are not Wayfinder ownership.
- `orbit triage` rejects a proposal whose resulting labels would contain more than one state role (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`) or more than one category role (`bug`, `enhancement`). The error is `TRIAGE_INVALID_PROPOSAL` and names the conflicting roles. Proposals that do not add or remove labels still apply, and a Task may have neither role.
- Documented the boundary between Orbit and Matt Pocock's engineering skills in the tracker guide and triage workflow. Orbit tracks work; `orbit triage` only enriches `area`, verification text, and canonical labels. The skills own context gathering, claim verification, grilling, agent briefs, and `.out-of-scope/`. Added [the agent-brief template](./docs/agents/agent-brief.md).

## 0.9.0 - 2026-10-28

- This release includes `orbit github` and `orbit triage` in the default binaries, shell/PowerShell installers, and npm package. GitHub sync requires Orbit v0.9.0 or newer; personal-account repositories use basic mode, which syncs labels and GitHub-owned fields but does not sync `area` or `verification`.
- Expanded the artifact onboarding smoke on Linux, macOS, and Windows to exercise GitHub connect/status, adopt/create, sync preview/apply, and Triage review/apply with the local fixture client and no network access. Added a clear upgrade error for configured GitHub Boards loaded by builds without the default `github-provider` capability.
- Added claim checkpoints. `orbit checkpoint <id> --progress ... [--next ...] [--blocker ...]` records the claim holder's latest handoff state in the Task's frontmatter; later calls can update one field or clear the next action/blocker. The record survives `release`, `claim --steal`, and `reopen`, appears in `show`/`ready`/`list`/`prime`, MCP `get`, and `export`, and never changes readiness or claim eligibility. A done or cancelled Task keeps it as archived history (`checkpoint_archived: true`) but refuses new checkpoints. Exposed over MCP as `checkpoint`; not synchronized to external issue trackers.
- Updated the README, command guide, specification, architecture, glossary, tracker guide, ADR 0013, CLI/MCP help, generated agent guidance, and integration tests for checkpoints.

## 0.8.2 - 2026-10-26

- `orbit init` now prints a numbered setup report instead of a terse status line. It states the Board path, branch, storage mode, Task-ID prefix, and Git exclusion; the harnesses wired, MCP command mode, and every managed file; then `orbit doctor` and the next commands, each annotated with what it does. `--print` uses future tense (`would create`, `would list`), states that nothing was written, and keeps the generated file contents. A standalone Board always includes `orbit link DIR` in its next steps, and re-runs report unchanged MCP configs instead of omitting them.
- The `init` harness and MCP prompts now explain what each choice writes and what it requires, and the installer success message names `orbit init` as the next step for creating a Board and wiring agents.
- Orbit's description is now consistent in the README, Cargo metadata, CLI help, and generated agent instructions: a Git-native issue tracker for humans and coding agents, with an atomic work queue.

## 0.8.1 - 2026-10-26

Supersedes 0.8.0, which remains published and deprecated on npm after failing Windows CI. This release contains the Orbit-folder feature set from 0.8.0 plus:

- Hardened `doctor --migrate`: it refuses to remove a legacy Board when task or comment Markdown diverges, never removes a dirty worktree, re-attaches an orphan `orbit` worktree from any command, honors `--dir` in `doctor --fix`, warns when other repositories still link to a moved workspace, escapes Git exclude patterns, and prints the discovery trace when a repair fails.
- Legacy worktree moves now fall back to a directory rename that updates the worktree's `gitdir` pointer directly when Git for Windows refuses `git worktree move`, so migration works on Windows.
- Fixed Windows CI coverage for absolute Board paths and user-scope setup preview output. The suite now passes on macOS, Linux, and Windows.

## 0.8.0 - 2026-10-26

Superseded by 0.8.1 for Windows compatibility.

- `orbit init [DIR] [--slug SLUG] [--global]` is now the only Board-creation command. `orbit workspace`, `init --board`, and `init --local` are removed. `init` defaults to `./.orbit`, derives the slug from `DIR` (or its parent when named `.orbit`), refuses a second repository-local Board, writes the worktree exclusion entry when applicable, and prints the next step. `--global` targets `~/.orbit` in repository mode and conflicts with a positional `DIR` or `--dir`/`ORBIT_DIR`. `init` no longer writes a link pointer; use `orbit link DIR` to join a shared Board.
- `orbit link DIR` treats `DIR` as the Orbit folder, accepts a legacy workspace or board root with a `LEGACY_LAYOUT` warning that continues on later commands, and writes an absolute pointer in the Git common directory so every worktree shares the same Board and lock. It refreshes managed agent files without changing the configured MCP command mode and reports every shadowed local Board, including a legacy `<git-common-dir>/orbit/board`. A target that holds no Board returns `LINK_NOT_FOUND`. `orbit unlink` always refreshes managed files and falls back to the main checkout's `.orbit` when it exists.
- The Orbit folder resolver now treats `DIR` as the Board root. `DIR` defaults to `./.orbit`; a Board inside a Git working tree is a worktree on the `orbit` branch, `board.storage` records `worktree` or `repository`, and the data lock lives at `<DIR>/.lock`. Bare discovery walks the nearest `.orbit`, the main checkout, legacy layouts, and the existing global `~/.orbit`; `LEGACY_LAYOUT` and `AMBIGUOUS_BOARD` are reported as warnings. Init also prunes and re-attaches an orphaned worktree without losing Tasks.
- `orbit init` now offers the first-run MCP choice between the absolute Orbit binary path (default, for GUI-launched editors) and the portable `orbit` command, which requires Orbit on the editor's `PATH`. Both `init` and `setup` accept `--portable-mcp` for non-interactive and repair use; re-running with the flag is idempotent, an unflagged repair returns to the absolute-path default, and `link`/`unlink` refresh preserves the configured mode. Help text and docs explain the trade-off.
- `orbit setup` accepts `--scope project|user` (default `project`). Project scope writes repository files; user scope writes the harness's user-level instruction and MCP locations, and `--print`, `--check`, and `--remove` honor the chosen scope. Generated configs no longer record the Board path; they rely on discovery or `--dir`/`ORBIT_DIR`, so moving the Orbit folder does not stale them. Without `--agents`, `init` prompts only in a TTY; a non-TTY run writes no agent files and prints the `orbit setup` hint, while `--agents` and `--print` never prompt.
- `orbit doctor` now runs without a Board, prints the discovery trace, and reports `LEGACY_LAYOUT`, `AMBIGUOUS_BOARD`, `ORPHAN_WORKTREE`, `STORAGE_MISMATCH`, and `ABSOLUTE_BOARD_PATH`. `--fix` removes stale temp files and re-attaches an orphaned `orbit` worktree; `--migrate` moves a legacy hidden or workspace Board to the Orbit folder explicitly and resumably.
- Documented the Orbit folder design in [ADR 0012](./docs/adr/0012-orbit-folder.md) and updated the README, command guide, specification, architecture, glossary, tracker guide, releasing guide, and the amended ADRs 0001/0002/0006 and replaced ADR 0008. A Board lives in one delegated `DIR` (default `.orbit`); `orbit init [DIR]` becomes the only creation command; `orbit workspace`, `--board`, and `--local` are removed; discovery, path-free agent setup, and legacy migration are specified. Unified init, the resolver, scoped setup, and `doctor` migration have landed; removing legacy discovery remains the next release.
- Expanded the README and command guide with parameter-by-parameter `init` and `setup` guidance and concrete scenarios for local projects, shared workspaces, explicit DIR, global Boards, CI setup, joining existing Boards, and legacy migration.
- The packaged-install smoke now runs in an isolated project and home directory, wires harnesses detected by `orbit init --agents auto`, verifies the generated MCP command matches the Orbit binary under test, and completes an MCP initialize/tools-list handshake through that command.
- `orbit init --print` previews without writing or prompting. `--agents` selects integrations for automation; without a flag, a TTY asks and a non-TTY run only prints the next step.

## 0.7.0 - 2026-10-25

- Added `orbit slug show` and `orbit slug migrate <SLUG>`. `show` reports the bare slug, literal prefix, task/SubTask counts, and comment-file count. `migrate` keeps every random suffix and rewrites Task and SubTask IDs, `parent`/`depends_on`, comment filenames and Orbit headers, and `id.prefix` as one atomic board commit. It supports `--dry-run`, `--json`, and `--force`; refuses an unhealthy Board, prefix collisions, and live claims without `--force`; and is intentionally not exposed over MCP. Task bodies, comment text, Git history, and external links are not rewritten. `SLUG_LOCKED` now points to `orbit slug migrate`.
- Updated the README, command guide, specification, architecture, glossary, ADR 0011, CLI help, and integration tests for the slug migration workflow.

## 0.6.0 - 2026-10-25

- Added per-board Task-ID slugs. `orbit init` adopts the main checkout folder name, `orbit workspace` adopts the workspace folder name, and `init --board` defaults to `orb`; `--slug` overrides on both commands. Re-runs preserve the prefix; empty Boards can change it, while populated Boards return `SLUG_LOCKED`. A hand-edited new-style prefix returns one `PREFIX_MISMATCH` instead of one error per file, and `export` carries `data.board.prefix` (schema 2).
- `orbit list` now renders an aligned table with `ID`, `STATUS`, `P`, `TYPE`, `TITLE`, `LABELS`, and `CLAIMED BY` columns. Root Tasks are ordered by priority, then creation time and ID; each Parent Task is followed by its SubTasks, also ordered by priority. `--group` renders one outlined table with a banner for each Parent Task, its SubTasks underneath, and a final `No parent` section. Titles are shortened to 60 characters in the table; `--json` remains unchanged and carries the full title and every field. The `--tree` flag was removed; use `--group` for the grouped view.
- Updated the README, command guide, architecture, specification, glossary, agent tracker guide, CLI help, generated agent instructions, and this changelog to describe the table view and the current command surface.

## 0.5.0 - 2026-10-24

- Added a first-class `type` field: `task` (default), `epic`, `spike`, `chore`, or `decision`. Type is metadata and does not affect readiness; `kind` remains `task`/`subtask`. `epic` is top-level only. Every save writes `type`, including `type: task`; pre-type files read as `task`.
- Added `--type` to `add`/`update`, repeatable `--type`/`--exclude-type` to `list`/`ready`, MCP `type`/`types`/`exclude_types`, JSON `type`, and non-task prefixes in human output. The `epic` label is now legacy: no backfill or inference, and `--exclude-label epic` still works.
- `orbit list` and `orbit ready` accept repeatable `--exclude-label`; MCP `list` and `ready` accept `exclude_labels`. A task carrying any excluded label is hidden, so agents can skip `epic`/`spec` containers without changing the board's hold-label configuration.
- Task JSON now carries `subtask_count`, `resolved_subtask_count`, `open_subtask_count`, and `eligible_for_close` in `show`, `list`, `ready`, and `export`. Export moves to `schema_version` 2.
- Added `orbit tree <id>`, a scoped view of one Parent Task, its SubTasks, resolved/total progress, and blocking edges. `--json` returns `data.root`, `data.tasks` with the root first, and `data.count`.
- `orbit prime` now reports `close_candidates`: non-terminal Parent Tasks with at least one SubTask and no open SubTasks. The human output marks each as ready to close; nothing is auto-closed.
- Documented the Beads and Matt Pocock compatibility mapping: Issue = Task, Sub-issue = SubTask, Epic/spec = top-level Task with `type: epic`. Added ADR 0009 and ADR 0010, the one-level hierarchy limit, the frontier command, and the `done --force`/`cancel --force` child-cancellation warning to the README, SPEC, glossary, tracker guide, setup templates, and CLI help.

## 0.4.0 - 2026-10-24

- `orbit workspace <folder>` creates an independent shared Board at `<folder>/board` for work that spans repositories. It only creates; each repository joins with `orbit link <folder>`, which now accepts a workspace root as well as a Board root. A workspace inside a Git working tree is rejected with `WORKSPACE_INSIDE_REPO`.
- Added SubTasks: `orbit add --parent <id>`, the `parent` frontmatter field, derived Parent Task readiness, `list --parent`/`--tree`, `ready --parent`, and `SUBTASKS_OPEN` guards on claim, done, cancel, and delete. `done --force` and `cancel --force` cancel open SubTasks first; `delete --force` removes the whole subtree; reopening a SubTask reopens a done parent. `doctor` reports `DANGLING_PARENT` and `NESTED_SUBTASK`. MCP `create`, `list`, and `ready` accept `parent`.
- Task IDs now use the dot hierarchy: `orb-a0b1c2` for a Task and `orb-a0b1c2.d4b3df` for a SubTask. Legacy `orb-xxxxxx` IDs remain valid Tasks. `id.prefix` is limited to lowercase letters, digits, and dashes, and `doctor` reports `PARENT_MISMATCH` when an ID and its `parent` field disagree.
- `orbit list`, `orbit ready`, and `orbit prime` accept repeatable `--label` and `--repo NAME` (shorthand for `repo:NAME`); every filter must match. `orbit export --json` adds a deterministic, schema-versioned snapshot of every task, including terminal work, comments, labels, and dependency/parent edges. MCP `list` and `ready` accept `repo` and `labels`.

## 0.3.0 - 2026-10-24

- Repository documentation now lives under `docs/`: `SPEC.md`, `GLOSSARY.md`, and `RELEASING.md` moved there, while `README.md`, `AGENTS.md`, and `CHANGELOG.md` remain at the root. The changelog stays at the root because cargo-dist discovers release notes there.
- The Wayfinder conventions in [the tracker guide](./docs/agents/issue-tracker.md) now model a map as a `wayfinder:map` Task and its children as `wayfinder:<map-id>` Tasks, reserve `orbit depend` for real Dependencies, and scope the frontier to the map's Ready children instead of the whole Board.
- `orbit setup opencode` now writes the OpenCode V2 `mcp.servers.orbit` entry with `type: local` and no `enabled` flag, and moves a legacy `mcp.orbit` entry to that location without duplicating the server. Removing the integration clears both forms and preserves unrelated servers.
- Added [architecture diagrams](./docs/ARCHITECTURE.md) covering the component map, board resolution, domain relationships, state machine, readiness gate, command flow, workspace initialization, task lifecycle, concurrent claims, and the MCP bridge.
- `orbit <command> --help` now carries a long description and copy-pasteable examples for every command and subcommand. The new [command guide](./docs/commands.md) explains when each command fits, with end-to-end scenarios and a common-errors table.
- `orbit done` and `orbit cancel` accept `--comment`/`--comment-file`, so the terminal status and its note are written and committed together. MCP `finish` accepts `comment` as well.
- `orbit setup` now generates the same `orbit done <id> --by <agent> --comment "..."` completion guidance as the checked-in `AGENTS.md`, and `orbit prime` emits that example too, so `setup --check` no longer reports the managed instruction block as stale. The Matt Pocock tracker instructions use the example as well.
- `orbit setup mattpocock` now leaves a hand-written `docs/agents/issue-tracker.md` without Orbit's managed marker untouched and reports it as `skipped`; `orbit init` reports the same file as skipped when it detects one. `--check` treats the custom doc as installed, `--remove` does not delete it, and agent refresh still recognizes it; tracker files with the marker update and remove normally.
- CI now runs `orbit setup opencode --no-mcp --check`, so the checked-in `AGENTS.md` managed block cannot drift from the generator. `--no-mcp` keeps machine-local MCP configuration out of the check.
- `orbit init` now creates the Board and wires the coding-agent harnesses it detects in one command. In a terminal it asks which harnesses to wire; without one it is deterministic. Running it again reconciles integration instead of returning `ALREADY_INITIALIZED`.
- `orbit init --board PATH` creates a shared Board and links the repository; `orbit link PATH`, `orbit unlink`, and `orbit setup --check` are new.
- A Workspace can span repositories. Discovery order is `--dir`, `ORBIT_DIR`, the repository link, then the repository's own Board; the link is shared by all linked worktrees.
- The Claude SessionStart hook records the absolute Orbit binary, so it works when `orbit` is not on `PATH`.
- `orbit init` and `orbit setup` refuse to record a binary inside npm's prunable `_npx` cache or a temporary directory, with guidance to install globally or pass `--mcp-bin orbit`.
- `orbit doctor` reports whether `orbit` is on `PATH` and warns when a configured Claude hook cannot find it.
- `.github/workflows/smoke.yml` installs the published artifacts on Linux, macOS, and Windows and exercises the onboarding sequence. The release workflow also runs an artifact smoke job before npm publication, so a broken binary blocks the npm release.

## 0.2.0 - 2026-10-23

- `orbit setup` now installs MCP configuration by default for Claude, Cursor, Codex, and OpenCode. MCP entries record the absolute path of the running Orbit binary, so editors launched outside a shell no longer need `~/.cargo/bin` on `PATH`. Use `--no-mcp` to install instruction files only, or `--mcp-bin orbit` for a portable command that relies on the editor's `PATH`.
- Labels on tasks, with configured hold labels excluded from readiness and claims.
- Append-only per-task comments with author and timestamp, available through `orbit comment`.
- `orbit label`, `list --label`/`--unlabeled`, and `doctor` checks for comments.
- MCP `label` and `comment` tools; 13 tools total.
- Triage integration: `docs/agents/triage-labels.md` and updated issue-tracker guidance.

## 0.1.0 - 2026-10-23

- Initial pre-alpha: Markdown board on a dedicated Git branch, atomic claims and leases, strict JSON CLI, agent setup recipes, and the stdio MCP server.
- Release tooling: cargo-dist, shell/PowerShell installers, and the `@rcmendes/orbit` npm package.
