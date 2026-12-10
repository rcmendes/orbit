---
title: 'Board view: Compact the board toolbar on narrow screens'
status: in_progress
key: ORBIT-215
type: story
priority: high
parent: orbit-ms0vw2
checkpoint:
  by: ux-toolbar
  at: 2026-12-10T21:35:44.627483Z
  progress: Implemented and merged into integration/ORBIT-223; combined browser regression passes.
  next: Await final integrated review and repository checks.
repository: orbit
assignee:
  name: ux-toolbar
  kind: agent
lease:
  claimed_at: 2026-12-10T21:30:47.721052Z
  lease_until: 2026-12-10T22:00:47.721052Z
reporter: rodrigomendes
source_key: board-view-ux-review:2026-12-10:1
created_at: 2026-12-10T21:24:24.710071Z
updated_at: 2026-12-10T21:35:44.627483Z
---

Approved in the 2026-12-10 ui-ux-pro-max review of orbit board view. Deferred implementation; preserve the existing teal/slate palette, system fonts, and dependency-free UI.

Problem
At 375px wide, the board starts about 452px below the viewport top because the header and filters wrap into many rows.

Acceptance criteria
- Keep board identity, search, and the Columns/Queue switch directly reachable on narrow screens.
- Place secondary filters behind a keyboard-operable Filters disclosure with expanded state and an active-filter summary.
- Retain filter values and provide an obvious clear action when the disclosure closes.
- At 375px and landscape widths, show board content in the initial viewport without page-level horizontal overflow.

Implementation scope
Review src/board_view/assets/index.html, app.css, app.js and relevant board-view tests. Update affected CLI help, templates, examples, and documentation where behavior changes. Implement in a dedicated Orbit worktree.

Verification
Exercise the relevant behavior in the running board, add focused regression coverage for nontrivial logic, and run the repository checks appropriate to the change.