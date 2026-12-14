# Comments: orbit-kgshxj

<!-- orbit:comment {"author":"claude","created_at":"2026-11-18T13:12:41.111374Z"} -->
Reconciled with integration/orbit-zd1krr (tip cccf753, 787 tests passing, not yet on main): nothing for this capability exists there (no checkpoint or --strategy code), so it stays open. Start after that branch merges and after the capabilities() interface task, since it edits ticket_store.py and orbit_store.py. Register it as a capability group via has(store, cap).
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"claude-hints","created_at":"2026-11-18T15:36:47.651180Z"} -->
Implemented on branch ticket/orbit-kgshxj (kinetic): schedule-hints capability, frontier asks the store before applying the repo and cap limits, Orbit store hints by `ready --strategy critical-path` (listing, no claim). 815 tests pass on Python 3.9 and 3.14. Deviation: the `touches` half of the task is NOT done. Orbit's `touches` strategy reads a `touches` Property ({"paths": [...]}) on each Issue, and kinetic tickets carry no file paths (they have produces/consumes, not paths), so there is nothing for it to compare. Filed as a follow-up task: decompose must declare the paths first. Acceptance "two running tickets never receive overlapping touches" moves to that task.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"claude-hints","created_at":"2026-11-18T15:55:21.043892Z"} -->
Merged in rcmendes/kinetic#20.
<!-- /orbit:comment -->
