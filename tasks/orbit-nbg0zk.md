---
title: Add sorting to Board view Columns
status: in_progress
key: ORBIT-240
type: task
priority: medium
checkpoint:
  by: codex-sorting
  at: 2026-12-15T21:25:17.429250Z
  progress: All sorting decisions approved; recorded design in docs/plans/2026-12-15-board-view-sorting.md in task worktree.
  next: Obtain final shared-understanding confirmation, then implement and verify the documented design.
repository: orbit
assignee:
  name: codex-sorting
  kind: agent
lease:
  claimed_at: 2026-12-15T21:24:49.724363Z
  lease_until: 2026-12-15T21:54:49.724363Z
reporter: rodrigomendes
source_key: board-view-sorting-design
created_at: 2026-12-15T21:22:20.558960Z
updated_at: 2026-12-15T21:25:17.429250Z
---

Design interview in progress. Agreed: sorting helps choose the next Issue within existing Columns; status column order stays fixed. Choices: Default, Priority, Newest created, Oldest created, Recently updated, Title A–Z. Default preserves current behavior. Explicit sorts preserve Parent/descendant grouping and sort groups by their Parent, with children sorted within each group; Epics receive no special precedence under explicit sorts. Scope: Columns only; Queue retains its existing ordering. Selection persists per Board in the browser and is restored from shared URLs. Remaining decisions: deterministic ties, missing values, URL precedence, live updates, and final design confirmation. No implementation authorized until shared understanding is confirmed.