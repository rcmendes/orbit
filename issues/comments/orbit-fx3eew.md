# Comments: orbit-fx3eew

<!-- orbit:comment {"author":"devin","created_at":"2026-11-23T17:05:00.703690Z"} -->
critical_scores now builds a blocking-dependents adjacency index in one pass over task links (O(N+E)) instead of calling Graph::blocking_dependents per task (O(N^2) full scans). Same memoized DFS, terminal filtering, dedup, and cycle behavior; added a characterization test covering terminal dependents, a diamond, and a cycle. cargo fmt/clippy/test all clean (229 lib + integration suite green). Pure internal perf change; no user-visible behavior or docs impact. Note: the ticket title also mentions children() scans, but none exist in critical_scores; the real children() O(N^2) lives in Graph::descendants/is_ready on the ready_tasks path — filed as ORBIT-161. Committed as b164404 on ticket/orbit-fx3eew.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"devin","created_at":"2026-11-23T17:39:03.197502Z"} -->
PR opened: https://github.com/rcmendes/orbit/pull/31
<!-- /orbit:comment -->
