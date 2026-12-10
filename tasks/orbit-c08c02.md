---
title: 'Board view: Improve board typography and touch target sizing'
status: in_progress
key: ORBIT-220
type: story
priority: medium
parent: orbit-ms0vw2
checkpoint:
  by: ux-type
  at: 2026-12-10T21:39:25.391237Z
  progress: Implemented title sizing, wrapping, coarse-pointer 44px controls including summaries; browser text/badge/focus contrast and geometry tests and 25 HTTP tests pass.
  next: Integrate ticket/orbit-c08c02 at 86243e5 and run final integrated checks.
repository: orbit
assignee:
  name: ux-type
  kind: agent
lease:
  claimed_at: 2026-12-10T21:35:40.277624Z
  lease_until: 2026-12-10T22:05:40.277624Z
reporter: rodrigomendes
source_key: board-view-ux-review:2026-12-10:6
created_at: 2026-12-10T21:24:25.299470Z
updated_at: 2026-12-10T21:39:25.391237Z
---

Approved in the 2026-12-10 ui-ux-pro-max review of orbit board view. Deferred implementation; preserve the existing teal/slate palette, system fonts, and dependency-free UI.

Problem
The board uses a 13px base font and many controls are approximately 25–29px tall.

Acceptance criteria
- Use 14px desktop issue titles and larger readable issue text on narrow screens while retaining useful desktop density.
- Increase coarse-pointer interactive hit areas to approximately 44 by 44 CSS pixels, including icon controls.
- Verify wrapped titles, long IDs, labels, and controls at 375px, landscape, and 200% zoom without hiding essential information.
- Check text and focus contrast in both light and dark themes; retain reduced-motion support.

Implementation scope
Review src/board_view/assets/index.html, app.css, app.js and relevant board-view tests. Update affected CLI help, templates, examples, and documentation where behavior changes. Implement in a dedicated Orbit worktree.

Verification
Exercise the relevant behavior in the running board, add focused regression coverage for nontrivial logic, and run the repository checks appropriate to the change.