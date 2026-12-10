---
title: 'Board view: Prioritize actionable board counters'
status: in_progress
key: ORBIT-218
type: story
priority: medium
parent: orbit-ms0vw2
checkpoint:
  by: ux-counters
  at: 2026-12-10T21:37:20.694484Z
  progress: Implemented three primary union counters and secondary individual filters; browser red-green and 25 board-view tests pass. Commits 6e2b7a4 and 512a4db.
  next: Integrate and review
repository: orbit
assignee:
  name: ux-counters
  kind: agent
lease:
  claimed_at: 2026-12-10T21:35:01.974567Z
  lease_until: 2026-12-10T22:05:01.974567Z
reporter: rodrigomendes
source_key: board-view-ux-review:2026-12-10:4
created_at: 2026-12-10T21:24:25.076307Z
updated_at: 2026-12-10T21:37:20.694484Z
---

Approved in the 2026-12-10 ui-ux-pro-max review of orbit board view. Deferred implementation; preserve the existing teal/slate palette, system fonts, and dependency-free UI.

Problem
Seven equally prominent header counters compete for attention, including when every count is zero.

Acceptance criteria
- Prioritize Ready, Active, and Needs attention in the summary hierarchy.
- Expose claimed, stale, and ready-to-close detail through a secondary disclosure without losing existing filtering capabilities.
- Document precisely how aggregate counts map to existing issue states; avoid double counting within an aggregate.
- Make selected filters visually and semantically clear, including when their count is zero.

Implementation scope
Review src/board_view/assets/index.html, app.css, app.js and relevant board-view tests. Update affected CLI help, templates, examples, and documentation where behavior changes. Implement in a dedicated Orbit worktree.

Verification
Exercise the relevant behavior in the running board, add focused regression coverage for nontrivial logic, and run the repository checks appropriate to the change.