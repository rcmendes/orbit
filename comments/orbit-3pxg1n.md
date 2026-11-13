# Comments: orbit-3pxg1n

<!-- orbit:comment {"author":"devin","created_at":"2026-11-13T15:17:21.500347Z"} -->
Architecture review 2026-11-13: fix this as part of orbit-x9w5m9.8dsja3 (one Board host module owns the host remote, orbit refspec, and tracking ref). Close it when that work lands.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"devin","created_at":"2026-11-13T16:17:48.892753Z"} -->
Fixed on integration/board-host-module: board sync fetches only the configured Board branch into FETCH_HEAD; the unfiltered remote fetch was removed. Regression test: board_sync_fetches_only_the_board_branch.
<!-- /orbit:comment -->
