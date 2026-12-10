---
title: 'Board view: Contain focus in the mobile issue detail drawer'
status: in_progress
key: ORBIT-217
type: bug
priority: high
parent: orbit-ms0vw2
checkpoint:
  by: ux-drawer
  at: 2026-12-10T21:34:06.881279Z
  progress: Implemented and committed mobile modal focus containment, breakpoint handling, and safe opener fallback; browser regression and 25 board-view HTTP tests pass.
  next: Integrate commits 4208945 and 5a364ff, review together with remaining UX changes.
repository: orbit
assignee:
  name: ux-drawer
  kind: agent
lease:
  claimed_at: 2026-12-10T21:30:55.524384Z
  lease_until: 2026-12-10T22:00:55.524384Z
reporter: rodrigomendes
source_key: board-view-ux-review:2026-12-10:3
created_at: 2026-12-10T21:24:24.963174Z
updated_at: 2026-12-10T21:34:06.881279Z
---

Approved in the 2026-12-10 ui-ux-pro-max review of orbit board view. Deferred implementation; preserve the existing teal/slate palette, system fonts, and dependency-free UI.

Problem
The full-width mobile drawer moves focus inside, but background controls remain reachable by keyboard.

Acceptance criteria
- Expose the narrow-screen drawer as a named modal and make background content inert while it is open.
- Keep Tab and Shift+Tab within the open modal; retain a visible close button and Escape dismissal.
- Restore focus to the opener on close, with a safe fallback if polling removes the opener.
- Preserve desktop nonmodal detail behavior and verify focus during polling and nested dialogs.

Implementation scope
Review src/board_view/assets/index.html, app.css, app.js and relevant board-view tests. Update affected CLI help, templates, examples, and documentation where behavior changes. Implement in a dedicated Orbit worktree.

Verification
Exercise the relevant behavior in the running board, add focused regression coverage for nontrivial logic, and run the repository checks appropriate to the change.