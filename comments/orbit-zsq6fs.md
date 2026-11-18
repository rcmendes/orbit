# Comments: orbit-zsq6fs

<!-- orbit:comment {"author":"claude","created_at":"2026-11-18T20:07:47.564706Z"} -->
Implemented as `kinetic status --summary` in rcmendes/kinetic#27 (branch ticket/orbit-ehdqy9; the branch name carries a wrong id, the task is ORBIT-148). The default output is unchanged; the summary reads the counts from store.rollup when the store declares query (no ticket reads) and counts the tickets itself otherwise. "Identical output on local" is met for the default output; the summary is a new mode. Stacked on the ORBIT-144 PR (#26). 862 tests pass on Python 3.14 and 3.9. Left open until merge.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"claude","created_at":"2026-11-18T20:24:14.708218Z"} -->
Merged in rcmendes/kinetic#26 and #27 (main 8443178).
<!-- /orbit:comment -->
