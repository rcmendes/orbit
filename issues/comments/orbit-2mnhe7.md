# Comments: orbit-2mnhe7

<!-- orbit:comment {"author":"claude","created_at":"2026-11-18T20:51:31.548248Z"} -->
Implemented on ticket/orbit-2mnhe7: graph.priorities (pure, tested), a priority column in kinetic status for every store, and the Orbit store maps the rank onto the Board's own priority names at publish. Frontier order unchanged. Priorities are set once at publish and not recomputed when the graph changes. 875 tests pass on Python 3.14 and 3.9. Left open until merge.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"claude","created_at":"2026-11-18T22:06:43.618825Z"} -->
Merged in rcmendes/kinetic main.
<!-- /orbit:comment -->
