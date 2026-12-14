# Comments: orbit-dtx660

<!-- orbit:comment {"author":"claude","created_at":"2026-11-19T15:38:26.727571Z"} -->
Implemented in rcmendes/kinetic (branch ticket/orbit-dtx660): kinetic update (read-only plan) and kinetic update --apply pull|install|marketplace, plus the /kinetic:update skill that asks before each step. The machine-requirement check is generic (stores expose tool_requirement()) because the vocabulary rule keeps the core from naming a store. 951 tests pass on Python 3.14 and 3.9; install and marketplace steps tested with an injected runner only. Left open until merge.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"claude","created_at":"2026-11-19T15:38:59.539226Z"} -->
Merged in rcmendes/kinetic#39.
<!-- /orbit:comment -->
