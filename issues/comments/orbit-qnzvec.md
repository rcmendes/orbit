# Comments: orbit-qnzvec

<!-- orbit:comment {"author":"claude","created_at":"2026-11-26T22:35:16.127384Z"} -->
Merged in PR #44 (cdc8aba). counts() and the list/summary path build the children index once. Measured on a 2000-issue board (release): orbit prime 0.46s -> 0.15s, orbit list --json 0.78s -> 0.18s; list output identical. Follow-up PR #45 did the same for export and search --filter.
<!-- /orbit:comment -->
