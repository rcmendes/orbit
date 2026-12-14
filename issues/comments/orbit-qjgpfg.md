# Comments: orbit-qjgpfg

<!-- orbit:comment {"author":"claude","created_at":"2026-11-19T15:53:32.810148Z"} -->
Implemented in rcmendes/kinetic (branch ticket/orbit-qjgpfg): the orient hook adds one update line at most once a day, from cached data only, with a detached background refresh at most every six hours; update_check:false turns it off. 960 tests pass on Python 3.14 and 3.9. The detached refresh inside a live session and the line on Devin/Codex/OpenCode are not verified. Left open until merge.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"claude","created_at":"2026-11-19T15:54:04.886789Z"} -->
Merged in rcmendes/kinetic#40.
<!-- /orbit:comment -->
