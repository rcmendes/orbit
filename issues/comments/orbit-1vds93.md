# Comments: orbit-1vds93

<!-- orbit:comment {"author":"devin","created_at":"2026-11-13T15:17:21.382897Z"} -->
Architecture review 2026-11-13: fix this as part of orbit-x9w5m9.8dsja3 (one Board host module owns the host remote, orbit refspec, and tracking ref). Close it when that work lands.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"devin","created_at":"2026-11-13T16:17:48.779678Z"} -->
Fixed on integration/board-host-module: board sync resolves the host URL and reads the orbit tip through FETCH_HEAD/ls-remote instead of trusting a stale host/orbit tracking ref. Regression test: board_sync_ignores_the_previous_host_tracking_ref.
<!-- /orbit:comment -->
