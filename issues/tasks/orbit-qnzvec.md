---
title: Use the prebuilt children index in Graph::counts() and task_summary()
status: done
key: ORBIT-174
resolution: completed
type: task
priority: low
repository: orbit
reporter: rodrigomendes
created_at: 2026-11-26T20:09:01.332941Z
updated_at: 2026-11-26T22:35:16.127384Z
---

Follow-up to ORBIT-161 (PR #42), which indexed `ready_tasks` and `close_candidates` only.

`Graph::counts()` calls `is_ready` and `open_descendants` per task, and `task_summary()` calls `descendants`, `open_descendants` and `eligible_for_close` per task (used by `list --json`/`show`). Each call rescans or rebuilds the children index, so both stay O(N^2). Since #42, a standalone `is_ready` also builds a fresh index per call, so `counts()` may be slightly slower than before; this is unmeasured.

Do: build the index once per `counts()` / per list rendering and reuse it through the existing `is_ready_in`, `descendants_in`, `has_open_descendant` and `eligible_for_close_in` helpers in src/graph.rs. Keep results identical (same pre-order, sorted children).

Acceptance:
- `counts()` and the list/summary path build the index once per call.
- Existing graph unit tests and the cli/subtasks suites still pass.
- Measure `orbit prime` / `orbit list --json` on a large Board (for example 2000 Issues) before and after, and record the numbers in the done comment.
