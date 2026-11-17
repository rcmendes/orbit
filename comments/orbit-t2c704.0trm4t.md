# Comments: orbit-t2c704.0trm4t

<!-- orbit:comment {"author":"devin","created_at":"2026-11-17T13:44:44.213503Z"} -->
Hooks + derived index merged into integration/orbit-platform. Benchmark gate documented in docs/benchmarks.md (10k-task board: plain list 1.09s → indexed 775ms). [[hooks]] rules fire detached on feed events (never block writes); rebuildable parse-cache index under board cache; orbit index status/rebuild + MCP. 857 tests green.
<!-- /orbit:comment -->
