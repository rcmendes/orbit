---
title: 'Board view: Contain focus in the mobile issue detail drawer'
status: done
key: ORBIT-217
resolution: completed
type: bug
priority: high
parent: orbit-ms0vw2
checkpoint:
  by: ux-drawer
  at: 2026-12-10T21:35:45.157626Z
  progress: Implemented and merged into integration/ORBIT-223; combined browser regression passes.
  next: Await final integrated review and repository checks.
repository: orbit
reporter: rodrigomendes
source_key: board-view-ux-review:2026-12-10:3
created_at: 2026-12-10T21:24:24.963174Z
updated_at: 2026-12-10T21:51:40.245882Z
resolved_at: 2026-12-10T21:51:40.245882Z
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