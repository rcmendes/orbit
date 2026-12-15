---
status: accepted
---

# ADR 0023: The Board view is served by a foreground local server

`docs/SPEC.md` listed a Web UI as a v1 non-goal. We now add a Board view: a
kanban of the Board in a browser. `orbit board view` serves it on `127.0.0.1`
while the command runs in the foreground and stops on Ctrl-C. It opens the
default browser at the URL unless `--no-open` is given. The "no daemon or
background watcher" non-goal still holds, so nothing stays running after the
command exits. Like `orbit mcp`, the server is a bridge that spawns the `orbit`
CLI with `--json` for every read and write (ADR 0004). It never reimplements an
operation, so the Board lock, Workflow, policy, and auto-commit apply unchanged.

**Every Issue is a card, and a claimed Issue never moves.** Epics are cards too,
with a sub-issue rollup, and a sub-issue card shows its Parent's key. In v1 the
writes are drops and the two Stale-card actions below. A claimed card (an
Assignee holding a Lease, live or Stale) cannot be dragged. The server checks
this itself before running anything.

**Columns group Statuses by category, in a fixed order.** This replaces "one
column per Workflow Status" and works on any Workflow without configuration:

1. **Blocked**: every Issue in a `todo`-category Status with an open Dependency,
   plus any Status a Workflow names `blocked`. Blocked is still a derived
   condition, never stored; the column shows it. Nothing is dropped onto
   Blocked, and its cards cannot be dragged (their Move menu offers Cancel).
   They leave it on their own when their blockers close. An Issue in an
   `active` Status that gains a blocker stays where it is, with a chip.
2. **Todo**: every other `todo`-category Status except the Ready one (for
   example `todo`, `needs_human`, `needs_decision`). A card shows its Status
   as a chip when it is not the column's default.
3. **Ready**: the Workflow's Ready Status.
4. One column per `active` Status, in Workflow order (In progress, In review).
5. **Done**: the `done` and `canceled` Statuses. Cancelled cards are muted and
   marked. A drop runs `done`; Cancel is in the Move menu.

When a drop could reach more than one Status in a group, the viewer picks one.

**Two cross-column highlights.** **Needs a human** (glossary) tints the whole
card and adds a band naming the step a person must take: answer the Ask, decide
an Escalation, take over or release a Stale claim, triage, or add missing
information. Escalation holds are the targets of the Workflow's `ask` and
`escalate` Transitions, not fixed names. In Review and `waiting-on` Links do
not count: agents review too, and a `waiting-on` Link waits on a third party.
**Ready for a human** (glossary) stays a plain card in Ready with a "For a
human" tag: it is work to pick up, not an alarm.

**Filters.** Exclusive individual counter filters — **Ready for agents** (exactly the `orbit
ready` set), **Ready for a human**, **Needs a human**, **In progress**,
**Claimed**, **Stale**, and **Ready to close** — combine with the Assignee,
Type, Repository, and Epic filters.

**Two layouts.** A prototype compared three layouts; two were kept. **Columns**
is the kanban described above. **Queue** groups the same Issues into Needs
attention, In progress, Up next, Pending, Backlog, and Closed recently, with a detail pane beside the
list and keyboard moves. Both layouts use compact previews with an introductory Overview and **See more** opening a full Issue modal (full-screen on narrow screens). The modal contains the complete description, sub-issues, comments, properties, and relationships; a single header **Move…** menu supplies workflow actions. A switch in the
header changes layout, and the browser remembers the choice. Both layouts share
the filters, including one by Assignee. A swimlane layout (one row per Assignee)
was rejected: the Assignee filter covers that need with less screen.

**What a drop runs.**
- A drop onto a `done` or `canceled` Status runs `orbit done` or `orbit cancel`,
  keeping their Dependency and open-sub-issue gates.
- A drop onto an `active` Status makes the viewer the Assignee, without a Lease,
  but only on the Workflow's `claim` route. Any other move into an active Status
  runs the named Transition and keeps the Assignee.
  If someone else is assigned without a Lease, the viewer replaces them after
  confirming.
- Any other drop runs `orbit transition`. Leaving an `active` Status already
  clears the Assignee.
- Moves that need input (`submit` evidence, a `review` verdict, an Ask answer)
  are not drop targets.
- An Issue in review is never dropped onto a `done`-category Status, even where
  the Workflow lets `done` start from review. Approval goes through
  `orbit review`, so a drag cannot skip the review verdict.
- While a card is dragged, the columns it can drop on are highlighted; the
  rest fade and say why the move is refused.
- When more than one Transition reaches the target, the viewer picks one.

**Stale cards offer Take over and Release, after confirmation.** **Take over**
makes the viewer the Assignee without a Lease, keeping the Status and Checkpoint
(a Takeover). **Release** clears the claim and returns the Issue to the
Workflow's release target, like `orbit release`. Each action appears only when
its Transition (`claim` or `release`) is allowed from the card's Status;
otherwise the card says to release it from the CLI. A returning agent learns of
a Takeover through the existing `NOT_CLAIM_HOLDER` error, and no automatic
Comment is added.

**`--force` only with `--if-version`, after a check and a confirmation.**
Replacing another Assignee (Take over, Release, or an active drop over a
lease-free Assignee) needs `--force` in the kernel. The server passes it only
after it has checked the precondition itself (the claim is Stale, or there is no
Lease) and the viewer has confirmed in a dialog that names who is replaced.
Every write carries the card's `updated_at` as `--if-version`. A heartbeat or
claim updates `updated_at`, so an agent that comes back between the check and
the write makes the write fail with a retryable conflict instead of losing its
claim. The kernel's assign and release semantics do not change.

**One human actor per run.** `orbit board view --by <name>` (default
`ORBIT_AGENT`, then `USER`) is the identity every write records, with Identity
Kind `human`.

**Freshness by polling, not watching.** The browser polls one snapshot endpoint
(`orbit list --json --all --include-closed`) every few seconds; it takes about
60 ms on a 160-Issue Board. An ETag saves the transfer for an unchanged Board,
but not the read. The Change feed is not used for this, because lease-only
changes are not committed until `orbit sync`, so lease badges would go stale.

**Hand-rolled HTTP and an embedded page.** The server is a single-threaded
HTTP/1.1 loop on `std::net` with strict request-size limits, following ADR 0003.
It adds no Tokio and no HTTP crate. The page is plain HTML, JavaScript, and CSS,
embedded with `include_str!`, with no build step and no CDN.

**Local-only security.** The server binds to `127.0.0.1` on a random free port
unless `--port` is given. A per-run secret token travels in the URL fragment
(`#token=…`), so it never reaches a request line, a log, or a `Referer`. The
page reads it, keeps it in the tab's `sessionStorage` so a reload keeps
working (cleared on a 401), and sends it as a header on every API call. The server rejects any
request whose `Host` or `Origin` is not local. The HTML, JavaScript, and CSS are
served as separate same-origin routes, so the CSP can stay `default-src 'self'`
with no inline script or style. Responses also send `Referrer-Policy:
no-referrer`. All Issue text is rendered as text, never as HTML, because Issues
may come from a Remote Tracker.

## Considered options

- **Static HTML export** (`orbit export --html`). Rejected: it cannot run
  Transitions, and drag-and-drop is the core of a kanban.
- **Hosted multi-user service.** Rejected: it contradicts the "no hosted sync"
  non-goal and needs authentication. A Board host already covers sharing.
- **Calling `ops::*` in-process.** Rejected for v1: spawning the CLI gives exact
  parity with the CLI and MCP at the cost of one process per request. ADR
  0004's escape hatch applies here too.
- **Letting `assign` and `release` take a Stale claim without `--force`.**
  Rejected: it changes ADR 0022's frozen kernel contract for every caller, and
  `--if-version` already makes the server-side check race-free.
- **Polling the Change feed.** Rejected: it misses lease-only changes.
- **`axum` + Tokio, or a SPA framework with a build step.** Rejected: both add
  runtime and build weight, and the view needs only a handful of routes on
  localhost.

## Consequences

- The "Web UI" line in `docs/SPEC.md` non-goals is replaced by a pointer to this
  ADR when the feature lands.
- `orbit board view` is a front door like `orbit mcp`: it is exempt from MCP
  parity in the command registry, listed in `docs/commands.md`, and reported as
  a `board-view` Capability. It is not a Board module.
- This build bumps the contract to 1.1.0, so Boards it creates or migrates are
  refused by orbit 1.0.x with `CONTRACT_VERSION_UNSUPPORTED`; existing 1.0.0
  Boards keep working.
- The HTTP parser is a trust boundary and gets its own tests.
- Issues had no close timestamp, so v1 showed closed Issues whose `updated_at`
  fell in the last 14 days. ADR 0024 adds `resolved_at`; the **Closed window**
  amendment below replaces that shortcut.

## Amendment: configurable Closed window

The fixed 14-day window and the "Show all closed" checkbox are replaced by a
**Closed window** (glossary).

- **One window, both layouts, both categories.** It governs the Done column in
  Columns and Closed recently in Queue, and `done` and `canceled` share it.
- **Header dropdown "Completed within:"** with `Last 24 hours`, `Last 3 days`,
  `Last week`, `Last month`, `All time`, and `Custom…`. Custom is an absolute from–to date range, kept in the URL for reload and
  history restoration, never in localStorage.
- **Three layers.** Built-in default `14d`; a team default in the Board config,
  `[board_view] closed_window = "14d"` (`<N>h|d|w` or `"all"`; a value outside
  the presets appears as an extra dropdown entry); and a per-viewer choice kept
  in `localStorage` (`orbit.closedWindow`) with "Use team default" to return to the team default.
  There is no CLI flag.
- **Delivery.** The server reads the config value and sends it in the snapshot
  response; the page falls back to `14d` if it is absent.
- **Invalid value.** A malformed `closed_window` falls back to `14d`;
  `orbit doctor` reports it. The Board view still starts.
- **Hidden is not gone.** The Done column ends with "Show N older completed Issues" for cards
  outside the window. A text search that matches an Issue shows it regardless of
  the window; the Type, Epic, and Assignee filters still respect it.
- **Display filter only.** Hidden closed Issues still count in Epic rollups,
  Blocked-by lists, Ready logic, and the Ready to close pill.

## Amendment (2026-12-09): Backlog and Pending lanes, collapsible lanes

The **Blocked** and **Todo** lanes are replaced by **Backlog**, **Pending**,
**Ready**, and every lane can collapse.

- **Lane order.** `Backlog | Pending | Ready | one per active Status | Done`.
- **Backlog** holds `todo`-category Statuses that are neither the Ready Status
  nor a hold Status (the `ask`/`escalate` targets and a Status named
  `blocked`) — the `todo` Status in the shipped Workflows. Backlog wins over
  Pending: a Backlog Issue with an open blocker stays put and shows its chip.
  A drop on it runs `defer`. The stored `todo` Status is unchanged; only the
  lane's label changed.
- **Pending** holds open, not-started Issues outside Backlog that can't be
  claimed: a `todo`-category hold Status, or the Ready Status with a Pending
  reason. The planner ships each Issue's reasons in the snapshot
  (`pending_reasons`): **Blocked** (open Dependency or a `blocked` Status),
  **Waiting** (a blocking Link to an external reference), **Needs a human**
  (the existing `needs_human` causes). Each renders as a chip. Nothing drops
  onto Pending, and an Issue with a Blocked reason moves only to a
  `canceled`-category Status — the same refusal the Blocked lane had.
- **Ready** keeps `ready-for-human` Issues with their "For a human" chip.
  `active` Issues keep their lane and show the chips too.
- **Collapsible lanes.** Any lane collapses to the strip Done already had;
  expanded lanes show a Hide button. Done starts collapsed, the rest expanded;
  the per-lane state persists in `localStorage` (`orbit.collapsed`). A
  collapsed lane still accepts drops under the same rules, and ←/→ skip it.
- **Queue** follows Needs attention, In progress, Up next, Pending, Backlog,
  Closed recently. The populated-board amendment below defines attention ordering.

## Amendment (2026-12-10): Decks, and the run folder in the title and header

**Decks** (glossary) pile a Parent Issue's same-lane sub-issues beneath its card.

- **One global switch, off by default.** A "Group into decks" switch sits in
  the toolbar's View options disclosure. The choice persists per browser in
  `localStorage` (`orbit.decks`). It has no Board config and no CLI flag. It
  applies to Columns only and is disabled in Queue.
- **Membership.** Any Parent Issue forms a Deck, whatever its Type. The Deck's
  top card is the top-most Parent in the lane. It holds every descendant reached
  through an unbroken chain of Parents in that same lane. A sub-issue whose
  chain breaks (its Parent is in another lane) stays a loose card. So do
  sub-issues whose Parent is in another lane: a Deck always has its Parent on
  top.
- **Built from visible cards.** Filters and the Closed window apply first. If
  the Parent is hidden, its sub-issues are loose cards. A Deck that holds a
  text-search match opens on its own.
- **Drawing and order.** The Parent card is on top, with offset edges behind it
  and a bottom-right disclosure icon whose tooltip and accessible name include the hidden-card count. The Parent's own rollup still
  counts every sub-issue on the Board. The Deck takes the Parent's slot in the
  lane's priority order.
- **Spreading.** An expand/collapse icon button at the bottom-right of the Parent card shows or hides the same-lane descendant cards in place. It announces the count and `aria-expanded`, supports Enter and Space, and keeps focus after toggling. Clicking any card, or pressing Enter on it, always opens Issue details. The card's Move control remains independent. Spread state is not saved. With grouping off, epic descendants remain spread and no disclosure control is shown.
- **Alarms surface.** A closed Deck shows the Needs a human band and the Stale
  marker if any card it hides has that state, so it never buries a step for a
  person.
- **Moves.** Dragging a closed Deck, or using a keyboard move on it, moves only
  the Parent, under the Parent's own drop rules. The drag image is the top card
  alone. The sub-issues stay where they are, so the Deck breaks up after the
  move. Cards in a spread Deck move one by one, as before. Nothing moves in bulk.

**Epics are anchors, not queue items** (amendment, 2026-12-11). An epic is a
container whose standing derives from its descendants, so its card differs:

- **Lane position (Board order sort).** Epic cards lead their lane ahead of loose cards; within
  the group priority order still applies. With the Decks switch on, epic Deck
  tops lead ahead of other Decks.
- **Epics always pile.** An epic shows its same-lane descendants spread
  beneath it even with the Decks switch off; the switch only decides whether
  other Parents pile.
- **Card.** The card carries a subtle epic tint and a head chip reporting
  `resolved/total` sub-issues in place of the status chip; the foot's rollup
  chip is dropped for epics to avoid the duplicate. An epic never shows the
  "Not ready" line — its descendants hold that state.
- **Queue layout is unchanged**; epic rows there keep the type glyph only.

**Run folder.** The **run folder** is the root of the Repository or worktree
that `orbit board view` runs in, or `--dir` when given. Outside any Repository
it is the current folder.

- **Tab title.** `Orbit · <run folder name>`, for example `Orbit · orbit`.
- **Header.** The `<h1>` keeps the Orbit brand ("Orbit board"), with the run
  folder name beside it. Filters contains the absolute path in monospace,
  without `~` shortening. Long paths clip from the left and expose the full
  path on hover.
- **Delivery.** The server sends the name and path in the snapshot response,
  like `closed_window`. The page stays static, so the CSP is unchanged, and the
  path is only served behind the run token.

Considered and rejected:
- **A Decks switch per lane.** Spreading a single Deck already covers it, at
  the cost of one more control per lane header and saved state keyed by lane.
- **Moving a whole Deck in one drop.** That would be a bulk Transition with
  partial-failure handling. The Parent's open-sub-issue gate already refuses a
  Parent drop on Done.
- **Literal `pwd` as the run folder.** Running from `orbit/src` would title the
  tab "src". The Repository or worktree root tells two open tabs apart.

## Amendment (2026-12-10): compact toolbar

The header shows the run folder beside Orbit, a compact Live indicator, readiness counters, layout, and actor identity. Search and **Filters** form the left toolbar group. **View options** reveals **Collapse empty lanes**, **Group into decks**, and a short explanation of Board order; it closes on an outside click, Escape, or when keyboard focus leaves it. **Sort by**, **Order**, and the bordered keyboard-shortcuts (**?**) button form a separate group on the right. Desktop controls share a 32px height and center line; narrow screens keep sorting together with labels above the selects. View options overlays the Board without moving it. In Queue, the disabled view preferences show “Available in Columns layout.” **Filters** starts closed and reveals Type, Assignee, Repository, Epic, completed window, Counter details, and the full run-folder path. The button shows the number of active filters; **Clear filters** remains reachable when the panel closes. Counter details opens an overlay on desktop and expands inline on narrow screens. The Live indicator exposes its last-sync time on hover; offline errors remain visible.

The filter disclosure uses a native button with `aria-expanded` and `aria-controls`; hidden controls leave the keyboard order. Filter values remain unchanged when the panel closes. The panel starts closed at every width and preserves its disclosure state when resizing.
## Amendment (2026-12-10): completed-only and empty Boards

When the Board has no open Issues, both layouts show **All caught up** with the completed count for the current Closed window. **View completed** reveals those Issues without changing layout (and expands Done in Columns). A Board with no Issues shows a zero count; a filtered view with no matches instead offers **Clear filters**.
The message uses the entire Board to decide whether open work exists; filters never imply that the Board is caught up. The completed count respects the current Closed window, and older completed work remains reachable through the existing older-results action. The reveal choice is kept in the URL for reload and history restoration.

## Amendment (2026-12-10): narrow-screen detail focus

At widths up to 760px, the Issue detail drawer is a named modal dialog. The
Board behind it is inert, Tab and Shift+Tab stay within the drawer, and the
search shortcut does not focus the hidden Board. Nested dialogs keep their
own focus handling. Closing the drawer returns focus to its opener, or to the
Board when polling has removed that Issue. Crossing the breakpoint updates
modal semantics immediately; the desktop drawer stays nonmodal.


## Amendment (2026-12-10): readable issue text and touch controls

Issue titles use 14px type on desktop and 16px at widths up to 760px. Narrow
Queue titles wrap, as do long card keys and badges. Fine-pointer desktop
controls retain their compact density; coarse-pointer controls have at least
44px width and height, including icon buttons and disclosure summaries. Light and dark text, badge, and
focus colors retain their existing semantic tokens. Reduced-motion behavior is
unchanged.
## Amendment (2026-12-10): actionable summaries

The primary counters are **Ready for agents**, **Ready for a human**,
**Active** (any active-category Status), and **Needs attention** (needs a human,
a stale Lease, or ready to close). Each counter counts each Issue once, even
when several reasons apply; different counters may overlap. Counts describe the
full Board independently of filters. Selecting a counter filters the Board;
a selected zero-count counter stays pressed. **Counter details** includes the
combined Ready filter, Needs a human, Claimed, Stale, and Ready to close.
The Ready lane labels its total separately from agent and human eligibility.
Queue puts every Needs attention Issue first, including Pending human actions
and ready-to-close Parents; each Issue appears in one section. Up next sorts
eligible agent work before human work and other Issues in the Ready Status.
Mobile Queue retains assigned identities, including claimed work.


## Amendment (2026-12-10): URL view state

The URL preserves layout, search, Type, Assignee, Repository, Epic, counter filter,
completed window (including custom dates), completed-work reveal, and selected Issue.
Reload and browser Back/Forward restore that view. Explicit view changes add history
entries; search typing replaces the current entry. Invalid or stale filter/Issue
values are cleared, and malformed date ranges fall back to the saved/team window.
Custom dates are stored in the URL, not in localStorage. Opening a copied view URL
still requires the current server token in the tab: authentication remains in the
fragment/sessionStorage and API header, never query parameters.

The URL uses `layout`, `q`, `type`, `assignee`, `repository`, `epic`, `pulse`,
`window` (a duration, `all`, or `custom` with `from`/`to`), `issue`,
`detail=1` for an open drawer, and `completed=1` for revealed completed work.
Queue may select its first visible Issue without opening a drawer. Restoration
normalizes the current history entry and never adds another entry. Snapshot
refreshes normalize selection without adding history.
## Amendment (2026-12-10): card interaction states

Cards and Queue rows use a subtle hover tint in both themes without shifting
layout. The selected Issue has an inset accent border; dependency outlines
remain separate. Each Columns card has a visible **Move** button (also available
with `m`); it opens the move menu without opening the Issue details. Dragging
still uses the card, and Move remains unavailable while a write is pending.


## Amendment (2026-12-11): populated Boards and completed history

**Collapse empty lanes** remembers its choice in `localStorage`
(`orbit.collapseEmpty`). Empty lanes become narrow labelled strips with counts;
they retain the same drop rules. A strip can still be expanded manually. When
an automatically collapsed lane gains a visible Issue it expands, unless the
viewer explicitly hid it. Filtered counts determine which lanes are empty.

Queue's **Closed recently** history starts collapsed. Opening it renders the
first 50 Issues, newest first; **Load more** adds up to 50 and moves keyboard
focus to the first added Issue. **Hide completed history** collapses it again.
Search reveals matching completed work automatically, with the same paging.
A selected completed Issue restored from a URL reveals its page. The
`completed=1` URL value preserves the history disclosure; page size is
session-local. **View completed** expands and scrolls Done into view in
Columns, or opens and focuses completed history in Queue. The Closed window
still limits eligible history; **Show older completed Issues** widens the
window and opens completed work.


## Amendment (2026-12-15): Sorting within Columns

Columns uses adjacent, visibly labelled Sort by and Order controls. Fields are
Board order, Priority, Issue key, Created, Updated, and Title; every field supports
Ascending and Descending, and changing fields retains direction. Board order
ascending preserves prior priority ordering and Epic precedence; descending
reverses priority ordering while retaining Epic precedence. Explicit fields
position groups by their Parent without Epic precedence and sort children
within existing groups. Grouping eligibility and lanes stay unchanged.

Issue key uses numeric order on the visible Project key, falling back to Issue
ID. Priority ascending follows Board-configured order, most important first;
descending reverses it. Date ascending is oldest first, descending newest first.
Titles ignore case; both directions use Issue key ascending for ties and put
absent dates last. Live refresh immediately reapplies the selection.

The pair is saved per Board in browser localStorage (within the current
host/port origin) and included in the URL as sort and order=asc|desc. An explicit
URL sort wins; absent uses saved then Board order ascending, invalid uses Board order.
Legacy newest/oldest choices map to Created descending/ascending. Missing or
invalid directions use descending for Created/Updated and ascending otherwise.
Only choosing either control writes the saved preference. Back/Forward restores
both. Queue disables both controls, retains selections, and keeps its own order.
The authenticated snapshot supplies Board identity and configured priority order,
read at server startup alongside the Closed window default; restart the server
to pick up priority configuration changes.
