---
title: 'Board view: Explain boards with no open work and surface recent completions'
status: in_progress
key: ORBIT-216
type: story
priority: high
parent: orbit-ms0vw2
checkpoint:
  by: ux-empty
  at: 2026-12-10T21:35:44.891885Z
  progress: Implemented and merged into integration/ORBIT-223; combined browser regression passes.
  next: Await final integrated review and repository checks.
repository: orbit
assignee:
  name: ux-empty
  kind: agent
lease:
  claimed_at: 2026-12-10T21:31:04.990219Z
  lease_until: 2026-12-10T22:01:04.990219Z
reporter: rodrigomendes
source_key: board-view-ux-review:2026-12-10:2
created_at: 2026-12-10T21:24:24.849847Z
updated_at: 2026-12-10T21:35:44.891885Z
---

Approved in the 2026-12-10 ui-ux-pro-max review of orbit board view. Deferred implementation; preserve the existing teal/slate palette, system fonts, and dependency-free UI.

Problem
With no open issues, five empty lanes dominate while seven recent completed issues are collapsed.

Acceptance criteria
- Show a board-level all-caught-up message when there is no open work, including the recent completed count.
- Provide a View completed action that exposes recent completed issues.
- Preserve the selected layout and distinguish no open work from no results caused by filters.
- Verify empty, completed-only, and filtered-out boards in Columns and Queue layouts.

Implementation scope
Review src/board_view/assets/index.html, app.css, app.js and relevant board-view tests. Update affected CLI help, templates, examples, and documentation where behavior changes. Implement in a dedicated Orbit worktree.

Verification
Exercise the relevant behavior in the running board, add focused regression coverage for nontrivial logic, and run the repository checks appropriate to the change.