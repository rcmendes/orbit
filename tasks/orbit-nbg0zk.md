---
title: Add sorting to Board view Columns
status: in_progress
key: ORBIT-240
type: task
priority: medium
checkpoint:
  by: codex-sorting
  at: 2026-12-15T22:01:50.041853Z
  progress: Implemented and committed as a61dda6. Five browser regression scripts, JS syntax, formatting and clippy pass. Independent Standards and Spec reviews both report zero findings. Full Rust suite running.
  next: Finish full suite, push branch and open PR; retain worktree for review.
repository: orbit
assignee:
  name: codex-sorting
  kind: agent
lease:
  claimed_at: 2026-12-15T22:16:21.557883Z
  lease_until: 2026-12-15T22:46:21.557883Z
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
  orbit:
    review:
      reason: User requested ascending and descending for every sort option and a redesigned sorting control.
      reviewed_at: 2026-12-15T22:13:19.414718+00:00
      reviewed_by: codex-sorting
      reviewed_kind: agent
      rounds: 2
      submitted_at: 2026-12-15T22:10:43.217594+00:00
      submitted_by: codex-sorting
      submitted_kind: agent
      verdict: request-changes
created_at: 2026-12-15T21:22:20.558960Z
updated_at: 2026-12-15T22:16:21.557883Z
---

# Board view sorting

Issue: ORBIT-240 (`orbit-nbg0zk`). Design confirmed; implementation authorized on 2026-12-15.
Agreed test seams: browser-visible card order, toolbar and URL behavior, and
the snapshot API for Board identity and configured priority metadata.

## Agreed behavior

Sorting helps the viewer choose the next Issue within each Columns lane. Column
order and Issue Statuses stay unchanged. Queue keeps its existing ordering.

The sort control offers:

| Choice | Order |
| --- | --- |
| Default | Existing ordering, including Epic precedence |
| Priority | Board-configured priority order, most important first |
| Issue key (ascending) | Visible Project key in numeric ascending order (ISSUES-2 before ISSUES-10); falls back to Issue ID when no key exists |
| Newest created | Creation time descending |
| Oldest created | Creation time ascending |
| Recently updated | Update time descending |
| Title A–Z | Title ascending, ignoring case |

Explicit sorts preserve existing Parent/descendant groups. Groups sort by their
Parent; children sort within their group. Explicit sorts give Epics no special
precedence. Existing eligibility for grouping stays unchanged, including when
Decks are off. Descendants in other lanes stay in those lanes.

Equal values use Issue key ascending as a deterministic tie-breaker. Missing
dates sort last in either direction. Priority follows the Board's configured
order rather than assuming the standard priority names.

The selected sort persists per Board in the browser and appears in shared URLs.
An explicit URL selection overrides the saved preference. Without a URL
selection, use the saved preference, then Default. An invalid URL selection
uses Default. Queue retains the selection for a return to Columns.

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
zoom on mobile browsers. The new option spells out ascending direction and
uses the visible Project key, in numeric order, as confirmed by the user.

Validation uses Chromium desktop and touch emulation; native Safari, physical
devices, and screen-reader speech were not tested. Review scope is the sorting
control, its toolbar placement, and its existing Queue interaction.
