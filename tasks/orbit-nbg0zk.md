---
title: Add sorting to Board view Columns
status: done
key: ORBIT-240
resolution: completed
type: task
priority: medium
checkpoint:
  by: codex-sorting
  at: 2026-12-15T22:17:48.894951Z
  progress: 'Committed 3ce1cd6: separate Sort by and Order controls, ascending/descending for all fields, legacy URL/storage migration. Five browser scripts plus Anvil desktop/touch light/dark UI review passed.'
  next: Wait for full Rust suite and final review, then push and update PR 88.
repository: orbit
reporter: rodrigomendes
source_key: board-view-sorting-design
properties:
  evidence:
    items:
    - at: 2026-12-15T22:02:34.734967+00:00
      by: codex-sorting
      commands:
      - cargo test --all
      - cargo clippy --all-targets -- -D warnings
      - cargo fmt --all -- --check
      commit: a61dda6
      exit_code: 0
      kind: agent
      note: 'PR https://github.com/rcmendes/orbit/pull/88. 999 Rust tests passed, 1 ignored. Five browser scripts and JS syntax checks passed. Standards and Spec reviews: zero findings each. Worktree retained for review.'
    - at: 2026-12-15T22:10:43.217594+00:00
      by: codex-sorting
      commands:
      - cargo test --all
      commit: 5d75950
      exit_code: 0
      kind: agent
      note: 'PR https://github.com/rcmendes/orbit/pull/88 updated with numeric visible-key sorting and 16px touch select text. Sorting and toolbar browser checks, syntax checks, and Anvil UI/UX Pro Max light/dark desktop/touch review pass. Full Rust suite: 999 passed, 1 ignored. Preview restarted on port 62722.'
    - at: 2026-12-15T22:19:23.260765+00:00
      by: codex-sorting
      commands:
      - cargo test --all
      - cargo test --test board_view
      commit: b528fe3
      exit_code: 0
      kind: agent
      note: 'PR https://github.com/rcmendes/orbit/pull/88 updated: every field supports asc/desc; native Sort by + Order design reviewed on Anvil at desktop/phone portrait/landscape in both themes. Legacy links/preferences migrate. Five browser scripts passed; full Rust suite 999 passed, 1 ignored; all 26 board_view tests rerun after accessibility-label fix. Standards and Spec reviews: zero remaining findings. Preview running on port 62722.'
    - at: 2026-12-15T22:46:14.238797+00:00
      by: codex-sorting
      commands:
      - cargo test --all
      - cargo test --test board_view
      commit: e2b92be
      exit_code: 0
      kind: agent
      note: PR https://github.com/rcmendes/orbit/pull/88 updated with all five screenshot review fixes. Full Rust suite 999 passed,1ignored; board_view26 passed; five browser suites and final toolbar geometry tests pass. Anvil desktop/touch light/dark review passes including open-panel bounds; independent review zero remaining findings. Preview running on port62722.
  orbit:
    review:
      rounds: 4
      submitted_at: 2026-12-15T22:46:14.238797+00:00
      submitted_by: codex-sorting
      submitted_kind: agent
created_at: 2026-12-15T21:22:20.558960Z
updated_at: 2026-12-15T23:00:38.256163Z
resolved_at: 2026-12-15T23:00:38.256163Z
---

# Board view sorting

Issue: ORBIT-240 (`orbit-nbg0zk`). Design confirmed; implementation authorized on 2026-12-15.
Agreed test seams: browser-visible card order, toolbar and URL behavior, and
the snapshot API for Board identity and configured priority metadata.

## Agreed behavior

Sorting helps the viewer choose the next Issue within each Columns lane. Column
order and Issue Statuses stay unchanged. Queue keeps its existing ordering.

Sorting uses two adjacent, visibly labelled native controls: **Sort by** and
**Order**. Every field supports Ascending and Descending. Changing the field
retains the chosen direction.

| Field | Ascending | Descending |
| --- | --- | --- |
| Board order | Existing priority order, with Epic precedence | Reverse existing priority order, with Epic precedence |
| Priority | Board-configured order, most important first | Reverse Board-configured order |
| Issue key | Numeric ascending visible Project key (ISSUES-2 before ISSUES-10) | Numeric descending visible Project key |
| Created | Oldest first | Newest first |
| Updated | Oldest update first | Newest update first |
| Title | A–Z, ignoring case | Z–A, ignoring case |

Issues without a Project key use their Issue ID. Equal values retain Issue key
ascending as their tie-breaker in both directions.

Explicit sorts preserve existing Parent/descendant groups. Groups sort by their
Parent; children sort within their group. Explicit sorts give Epics no special
precedence. Existing eligibility for grouping stays unchanged, including when
Decks are off. Descendants in other lanes stay in those lanes.

Equal values use Issue key ascending as a deterministic tie-breaker. Missing
dates sort last in either direction. Priority follows the Board's configured
order rather than assuming the standard priority names.

The selected field and direction persist together per Board in the browser and
appear in shared URLs as `sort` and `order=asc|desc`.
An explicit URL selection overrides the saved preference. Without a URL
selection, use the saved preference, then Board order. An invalid URL selection
uses Board order. Queue retains both selections for a return to Columns. Old
`newest` and `oldest` links/preferences map to Created descending/ascending.
Links without direction use descending for Created/Updated and ascending for
other fields. Invalid directions follow the same defaults. A fresh Board uses
Board order ascending.

Refreshed data immediately reorders cards under the selected sort. Updating an
Issue can move it to the top under Recently updated, subject to Parent grouping.

## Implementation reach and verification

Inspect the existing comparators and every caller, lane/group rendering,
toolbar controls, preference storage, URL restoration/history, and snapshot
priority metadata before editing. Reuse existing controls and state patterns.
Likely files are `src/board_view/assets/app.js`, `index.html`, toolbar styles,
and the existing board-view browser checks. Verify whether the snapshot already
supplies the Board's priority order before deciding whether server work is needed.

Cover each sort, ties, absent dates, custom priorities, Parent grouping with
Decks on/off, unchanged Queue ordering, URL precedence, per-Board persistence,
and live refresh. Run the relevant browser checks and repository-required checks
before closing the Issue. Update README and relevant Board view documentation,
including ADR 0023's behavior amendments, when the feature is implemented.

No new dependency or user-facing configuration is needed. No new glossary term
is required: sorting uses the existing Issue, Parent, Priority, Deck, and Board
view concepts. A separate ADR is unnecessary for this reversible display choice.

## UI/UX Pro Max review (2026-12-15)

Reviewed the rendered Anvil Board at 1440px desktop, 375px phone portrait, and
812px phone landscape in light and dark themes, with reduced motion enabled.
The Sort control has a visible label and 2px keyboard focus ring, stays within
the viewport, and is disabled with a Columns-only hint in Queue. Measured text
contrast is 6.83:1 in light mode and 8.81:1 in dark mode. Touch targets are 44px
high. Increased the touch select text from 13px to 16px to avoid small-input
zoom on mobile browsers. The Issue key option uses the visible Project key, in numeric order, as
confirmed by the user. The follow-up design separates field from direction
with two visible labels, instead of duplicating date choices or adding twelve
combined menu entries. Both controls use native keyboard interaction and share
the Queue-disabled hint. The accessible name Sort order includes its visible
Order label for voice control. The pair stays together when the toolbar wraps.

Validation uses Chromium desktop and touch emulation; native Safari, physical
devices, and screen-reader speech were not tested. Review scope is the sorting
control, its toolbar placement, and its existing Queue interaction.


## Screenshot-review refinements

Search and Filters are grouped on the left. Display preferences move into a
native View options disclosure with outside-click, Escape, and focus-leave dismissal; Escape
returns focus to its summary. Sorting and a bordered keyboard-help button form
a distinct group on the right. The View options panel anchors right on desktop
and tablet, left on phones, so it remains inside the viewport when open. Desktop inputs and buttons share a 32px height
and center line. On narrow screens the sort labels sit above their controls,
and touch controls retain a 44px minimum target.

The UI calls the existing default choice Board order; its URL/storage value
remains `default`. Its explanation states that Epic groups lead, then priority
sets the order. Direction labels retain Asc/Desc and show field-specific context:
Priority/Reverse priority, Highest/Lowest first, 1–9/9–1, Oldest/Newest first,
or A–Z/Z–A. Full Ascending/Descending wording is available in option tooltips.
