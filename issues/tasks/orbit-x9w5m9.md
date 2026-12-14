---
title: Deepen the Board storage and Board host modules
status: done
key: ORBIT-67
type: epic
priority: high
links:
- type: blocks
  target: orbit-1vds93
- type: blocks
  target: orbit-3pxg1n
component: board
created_at: 2026-11-13T15:16:47.504007Z
updated_at: 2026-11-13T17:59:35.496307Z
---

Architecture review 2026-11-13, Board track. Turn the Board host and discovery code into deep modules: callers stop sequencing Git plumbing, and invariants live in one place.

SubTasks, in order: host-name resolution through member Repositories, no orphan re-attach in discovery, one Board host module, merge engine behind an internal tree seam, single-pass discovery.

Related bugs `orbit-1vds93` and `orbit-3pxg1n` are delivered by the Board host module SubTask; this epic depends on them so it doesn't close early.

Non-goals: no change to ADR 0019 behavior or ADR 0017's separate migration flows.
