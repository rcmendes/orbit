---
title: 'Board view: Make card interaction states and move actions discoverable'
status: in_progress
key: ORBIT-221
type: story
priority: medium
parent: orbit-ms0vw2
checkpoint:
  by: ux-cards
  at: 2026-12-10T21:45:46.746752Z
  progress: Implemented card hover and aria-current selected state plus visible Move action. Browser red-green verifies light/dark stable geometry, keyboard selection/restore, action separation, in-flight aria-disabled. 25 board-view tests pass. Commits 5873fd8 and 50b9dba.
  next: Merge and integrated review
repository: orbit
assignee:
  name: ux-cards
  kind: agent
lease:
  claimed_at: 2026-12-10T21:44:09.571794Z
  lease_until: 2026-12-10T22:14:09.571794Z
reporter: rodrigomendes
source_key: board-view-ux-review:2026-12-10:7
created_at: 2026-12-10T21:24:25.408087Z
updated_at: 2026-12-10T21:45:46.746752Z
---

Approved in the 2026-12-10 ui-ux-pro-max review of orbit board view. Deferred implementation; preserve the existing teal/slate palette, system fonts, and dependency-free UI.

Problem
Cards have no defined hover treatment, and the ellipsis action specifically means Move without making that intent visually apparent.

Acceptance criteria
- Add subtle, consistent card hover and selected states with no layout shift.
- Expose Move as visible action text where space allows and retain a meaningful accessible name in compact layouts.
- Keep card opening, dragging, and moving distinct and keyboard-operable.
- Verify states and action discoverability in both themes and during an in-flight write.

Implementation scope
Review src/board_view/assets/index.html, app.css, app.js and relevant board-view tests. Update affected CLI help, templates, examples, and documentation where behavior changes. Implement in a dedicated Orbit worktree.

Verification
Exercise the relevant behavior in the running board, add focused regression coverage for nontrivial logic, and run the repository checks appropriate to the change.