---
title: Add sorting to Board view Columns
status: ready
key: ORBIT-240
type: task
priority: medium
repository: orbit
reporter: rodrigomendes
source_key: board-view-sorting-design
created_at: 2026-12-15T21:22:20.558960Z
updated_at: 2026-12-15T21:22:20.558960Z
---

Design interview in progress. Agreed: sorting helps choose the next Issue within existing Columns; status column order stays fixed. Choices: Default, Priority, Newest created, Oldest created, Recently updated, Title A–Z. Default preserves current behavior. Explicit sorts preserve Parent/descendant grouping and sort groups by their Parent, with children sorted within each group; Epics receive no special precedence under explicit sorts. Scope: Columns only; Queue retains its existing ordering. Selection persists per Board in the browser and is restored from shared URLs. Remaining decisions: deterministic ties, missing values, URL precedence, live updates, and final design confirmation. No implementation authorized until shared understanding is confirmed.