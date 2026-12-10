---
title: 'Board view: Preserve board filters and issue selection in the URL'
status: in_progress
key: ORBIT-222
type: story
priority: medium
parent: orbit-ms0vw2
repository: orbit
assignee:
  name: ux-url
  kind: agent
lease:
  claimed_at: 2026-12-10T21:44:12.863924Z
  lease_until: 2026-12-10T22:14:12.863924Z
reporter: rodrigomendes
source_key: board-view-ux-review:2026-12-10:8
created_at: 2026-12-10T21:24:25.522872Z
updated_at: 2026-12-10T21:44:12.863924Z
---

Approved in the 2026-12-10 ui-ux-pro-max review of orbit board view. Deferred implementation; preserve the existing teal/slate palette, system fonts, and dependency-free UI.

Problem
The URL currently reflects layout, but not filters or selected issue, so reload and browser Back lose context.

Acceptance criteria
- Represent selected issue and active filters in URL parameters, including the completed-window selection.
- Restore supported view state on reload and browser Back/Forward without navigation loops.
- Handle missing issues and invalid or stale parameter values gracefully.
- Keep authentication tokens out of URL query parameters and preserve the existing per-run authentication behavior.
- Define history behavior so typing search text does not create a history entry for every keystroke.

Implementation scope
Review src/board_view/assets/index.html, app.css, app.js and relevant board-view tests. Update affected CLI help, templates, examples, and documentation where behavior changes. Implement in a dedicated Orbit worktree.

Verification
Exercise the relevant behavior in the running board, add focused regression coverage for nontrivial logic, and run the repository checks appropriate to the change.