---
title: 'Board view: Clarify the completed issue window and older results controls'
status: in_progress
key: ORBIT-219
type: story
priority: medium
parent: orbit-ms0vw2
repository: orbit
assignee:
  name: ux-window
  kind: agent
lease:
  claimed_at: 2026-12-10T21:35:05.137504Z
  lease_until: 2026-12-10T22:05:05.137504Z
reporter: rodrigomendes
source_key: board-view-ux-review:2026-12-10:5
created_at: 2026-12-10T21:24:25.184358Z
updated_at: 2026-12-10T21:35:05.137504Z
---

Approved in the 2026-12-10 ui-ux-pro-max review of orbit board view. Deferred implementation; preserve the existing teal/slate palette, system fonts, and dependency-free UI.

Problem
Closed: 24 hours, Reset, and +207 older · show do not clearly explain their effects.

Acceptance criteria
- Use explicit completed-window wording such as Completed within: Last 24 hours.
- Rename Reset to Use team default when that is its actual behavior.
- Label older results actions with their count and meaning, such as Show 207 older completed issues.
- Explain the active window in relevant empty states and retain custom-window and team-default behavior.

Implementation scope
Review src/board_view/assets/index.html, app.css, app.js and relevant board-view tests. Update affected CLI help, templates, examples, and documentation where behavior changes. Implement in a dedicated Orbit worktree.

Verification
Exercise the relevant behavior in the running board, add focused regression coverage for nontrivial logic, and run the repository checks appropriate to the change.