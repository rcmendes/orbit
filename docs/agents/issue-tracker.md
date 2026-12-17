# Tracker adapter: Orbit

Access: the `orbit` CLI. No required setting; the Board is found from the working directory (see `orbit --help`). If the project's Board lives elsewhere, record `orbit_dir` and pass `--dir <orbit_dir>` on every call. Pass `--json` when you parse output: `data.key` is the issue reference, `meta.matched` says whether a create hit an existing source key. Never edit Orbit's files directly.

Hierarchy: the default Board orders `epic` > `story`/`task`/`bug` > `sub-task`. The spec issue is an `epic` and its tickets are `task`s, so always pass `--type task` on a ticket (`--parent` alone files a `sub-task`). Stories are headings inside the spec body, never issues. A Board with a custom `board.hierarchy` needs the types changed to match.

Body limit: none

I found no limit on issue bodies in Orbit's source; the 16 KiB `MAX_BODY` there is the board-view HTTP request limit, not issue bodies. This was read from the source, not tested against a Board.

Markdown: bodies are stored as given. Always pass them with `--body-file -` on stdin, never shell-escaped. How Orbit renders them is tracked in ORBIT-224.

Source keys: every create passes `--source-key anvil:<feature>:<id>`, where `<id>` is `spec` for the spec issue or the ticket id from the decomposition (for example `anvil:export-statements:01-export-endpoint`). A repeated create with the same key returns the existing issue unchanged (`meta.matched: true`) instead of making a duplicate, so a retry after a failure is safe: re-run the whole step and keep the returned `data.key`. Keys are unique per Board, so keep `<feature>` in them.

## Operations

### create spec
`orbit add "<title>" --type epic --source-key anvil:<feature>:spec --body-file -` with the whole spec (stories inline) on stdin. Keep `data.key` as the parent reference. Then, when `orbit capabilities --json` lists `properties`, choose the Board view's overview of the spec: `orbit property set <key> overview --value '{"sections":["Problem Statement","Solution"]}'` (tickets need none: their first section, What to build, is the default).

### create child
`orbit add "<title>" --type task --parent <parent-key> --source-key anvil:<feature>:<ticket-id> --label <names.kind.agent|human> --body-file -`, body on stdin: What to build, then a `- [ ]` acceptance checklist.

### link blocker
`orbit depend <blocked-key> <blocker-key>`: the blocked issue is not ready until the blocker is done or cancelled. Also add the edge label: `orbit label add <blocked-key> <names.edge.<snapshot|merge|release>>`. Cycles are rejected; report that to the user.

### link after
`orbit link add <later-key> --type after --to <earlier-key>`. Custom link types are non-blocking.

### link ships-with
Add the label `names.ships_with` with `<group>` substituted: `orbit label add <key> <label>` on every issue in the group.

### link related
`orbit link add <key> --type relates-to --to <other-key>`.

### set kind
`orbit label add <key> <names.kind.agent|human>` and `orbit label remove <key> <the other one>`. Both are idempotent.

### move status
Orbit has its own workflow, so status is native, not a label.
- `todo`: `orbit reopen <key>` if done or cancelled; `orbit transition <key> promote` if deferred.
- `running`: `orbit assign <key> --to <name> --kind agent` (no lease) or `orbit claim <key> --by <name>` (lease; then `orbit heartbeat`).
- `done` and `merged`: `orbit done <key> --by <name> --comment "<note>"`. A parent with open children is refused; never use `--force`, it cancels the children.
- `blocked`: add the blocker with `link blocker` when it is another issue. For anything else, use `block on external` when the project's copy has it and the Board reports it; otherwise `orbit transition <key> defer` and comment why (undo with `promote`).

### assign to user
`orbit assign <key> --to <user>`. The default kind is `human`, which fits human tickets.

### fetch
`orbit show <key> --json`: title, body, status, labels, links, parent, properties, comments. To list work: `orbit list --json`, or `orbit tree <parent-key>` for a slice.

### comment
`orbit comment add <key> --body-file -`.

### ticket reference
The issue key (for example `BOARD-12`) in PR bodies. Keys are stable; the lowercase `id` works too.

### ticket fields
The `anvil` property: `"properties": {"anvil": {"repo": "<repo>", "parent": "US-03", "delivers": ["US-04"]}}` in the ticket's batch `add`, or `orbit property set <key> anvil --value '<json>'` after `create child`. Leave out a field that does not apply. Read it from `properties.anvil` in `orbit show <key> --json`. A set replaces the whole object, so write all three fields together.

## Fallbacks

If `--parent` is refused as `INVALID_TYPE`, the Board's hierarchy differs: read `orbit show <parent-key>`, pick a child type below the parent's, and pass `--type`. Say so in the run log.

If the Board does not list the `properties` capability, write `ticket fields` as the trailer line defined in the adapters' `README.md` instead, and read it back from the body.

## Optional operations

### block on external
Requires capability: links

For a `blocked` status whose blocker is not another issue (a vendor, a decision, a date): `orbit link add <key> --type waiting-on --external "<system>:<id>" --url <url>` (`--url` optional). The issue leaves `orbit ready` while the link stands, and is not deferred or commented. Clear it with `orbit link remove <key> --type waiting-on --external "<system>:<id>"`; the issue returns to `orbit ready`. Use this in place of the defer-and-comment path in `move status`.

### record delivery
Requires capability: properties

Record where one repo's work was delivered, once per repo, on every ticket in that repo and on the spec: `orbit property set <key> delivery-<repo> --value '{"branch":"<branch>","pr":"<pr-url>"}'`. The owner `delivery-<repo>` is a lowercase slug of at most 40 characters (`<repo>` lowercased, other characters as `-`, cut to fit), so each repo has its own property and a re-run replaces it. Leave out `pr` when the repo has none.

### link artifact
Requires capability: links

Link an ADR, research note or prototype from the spec: `orbit link add <spec-key> --type <adr|research|prototype> --external file:<repo>/<path>`, with `<path>` relative to that repo's root. Repeating the same link changes nothing.

### frontier order
Requires capability: scheduler

`orbit ready --parent <spec-key> --all --strategy critical-path --json`: `data.issues` lists the unblocked, unclaimed tickets, the one that unblocks the longest dependency chain first. Use it only to order a frontier the skill already computed; it does not replace the frontier rules.

### spec rollup
Requires capability: hierarchy

`orbit digest <spec-key> --json`: `data.rollup` has `total`, `done`, `cancelled`, `blocked`, `open` and `by_status` over the whole spec subtree. Use the counts as given; do not recount from `orbit list`.

### publish batch
Requires capability: batch

Publish a whole breakdown as one all-or-nothing commit instead of one command per issue. Write the plan as JSON, `{"operations": [...]}`, in this order, every reference `key:anvil:<feature>:<id>` (the spec's key is `anvil:<feature>:spec`):

- one `add` per ticket: `{"op":"add","key":"anvil:<feature>:<id>","title":...,"type":"task","parent":"key:anvil:<feature>:spec","labels":[<names.kind.*>, <names.edge.*> if blocked],"body":...}`, plus its `ticket fields` and, when those operations apply, `touches` and `ticket checks` (both `anvil` and `touches` go in the one `properties` object);
- one `{"op":"depend","id":"key:...:<blocked>","on":"key:...:<blocker>"}` per blocking edge (the edge label goes in the blocked ticket's `labels`);
- one `{"op":"link","id":"key:...:<later>","type":"after","to":"key:...:<earlier>"}` per soft link (type `after` or `relates-to`), and `labels` entries for `ships_with`.

`orbit batch --file <plan> --dry-run --json` validates and reports without writing (`data.committed` is `false`). Show that result, and apply with `orbit batch --file <plan> --json` only after the user approves (`data.committed: true`, one Board commit). Any failing op names its index and op in `error.details` and writes nothing. The keys make a re-run safe: tickets already on the Board are matched, not duplicated, and an applied plan re-runs as a no-op (`committed: false`). A failed run leaves the Board unchanged, so fix the plan and run it again whole.

### touches
Requires capability: properties

The paths a ticket expects to edit, relative to its repo (a directory covers its children), as the `touches` property: `"properties": {"touches": {"paths": ["src/auth"]}}` in the ticket's batch `add`, or `orbit property set <key> touches --value '{"paths": ["src/auth"]}'` on an existing issue, which is how to set it per issue after `create child` when `publish batch` is not used. Set it only when the paths are known.

### ticket checks
Requires capability: batch

Checks that prove one ticket is done, beyond the repo's verify command, as Orbit's `verification` field: `"verification": "<checks>"` in the ticket's batch `add`, or `--verification "<checks>"` on `orbit add`. Orbit lists no capability for this field; it ships with the batch it is published in, so `batch` gates it.

### event history
Requires capability: workflow

One ticket's event timeline, oldest first: `orbit history <key> --json`; `data.events` lists `type`, `verb`, `actor`, `at` and `data` (the status change as `from` and `to`). Verbs: `claim` (an `issue.assigned` event with a different `assignee.to` than `from` is a takeover; a `claim` after a lapsed lease with no `release` is a stale lease), `release`, `submit`, `review` (back to `in_progress` is request-changes), `ask`, `answer`, `reopen` (reopen after done), `done`. Reasons and blocker text are in the ticket's comments and checkpoint, not in the events. Orbit lists no history capability: `workflow` is the nearest one, and an Orbit without the command fails; treat that failure as the capability being absent and take the path without it.

## Conventions

Pocock's stock skills (`triage`, `to-tickets`, `wayfinder`) read this section and the three below by heading. Each maps onto the operations above.

- **Create an issue**: `orbit add "<title>" --type task --body-file -`, body on stdin. Pass `--source-key` when the caller has a stable identity.
- **Read an issue**: `fetch`.
- **List issues**: `orbit list --json`, narrowed with `--label <name>` (repeatable, all must match), `--status`, `--parent <key>`; add `--include-closed` for done and cancelled.
- **Make an issue a sub-issue of a parent**: `orbit add "<title>" --type task --parent <parent-key> --body-file -`.
- **Comment on an issue**: `comment`.
- **Apply / remove labels**: `orbit label add <key> <label>` / `orbit label remove <key> <label>`. Both are idempotent.
- **Close**: `orbit done <key> --by <name> --comment "<note>"`; to abandon, `orbit cancel <key> --by <name>`.
- **Triage roles are labels, not statuses.** The role strings (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`, or the project's own in `triage-labels.md`) are applied with `orbit label add`. A triage state change removes the old role label and adds the new one. Orbit's own hold labels (`needs-triage`, `needs-info`, `ready-for-human` by default) keep those issues out of `orbit ready` until removed, which is the intent.

## When a skill says "publish to the issue tracker"

Create an Orbit issue with `create child` when a parent exists, else `orbit add "<title>" --type task --body-file -` (an `epic` for a spec, as `create spec`). Apply labels with `orbit label add`.

## When a skill says "fetch the relevant ticket"

Run `orbit show <key> --json`; it returns the body, labels, links, parent and comments.

## Wayfinding operations

Used by `/wayfinder`. The **map** is an `epic` issue with **child** issues as tickets.

- **Map**: `orbit add "<title>" --type epic --body-file -` plus `orbit label add <map-key> wayfinder:map`, holding the Notes / Decisions-so-far / Fog body.
- **Child ticket**: `orbit add "<title>" --type task --parent <map-key> --body-file -` plus `orbit label add <key> wayfinder:<type>` (`research`/`prototype`/`grilling`/`task`).
- **Blocking**: `orbit depend <blocked-key> <blocker-key>`. A ticket is unblocked when every blocker is done or cancelled.
- **Frontier query**: `orbit ready --parent <map-key> --json`. Orbit already drops blocked, held and claimed issues; first in the result wins.
- **Claim**: `orbit claim <key> --by <name>`, the session's first write.
- **Resolve**: `orbit comment add <key> --body-file -` with the answer, then `orbit done <key> --by <name> --comment "resolved"`, then append a context pointer (gist + link) to the map's Decisions-so-far: read the map body with `orbit show <map-key> --json`, add the line, and write it back with `orbit update <map-key> --body-file -`.

## Default names

```json
{
  "kind": {"agent": "kind:agent", "human": "kind:human"},
  "edge": {"snapshot": "edge:snapshot", "merge": "edge:merge", "release": "edge:release"},
  "after": "after",
  "ships_with": "ships-with:<group>",
  "related": "relates-to",
  "status": {"todo": "ready", "running": "in_progress", "done": "done", "merged": "done", "blocked": "todo"}
}
```
