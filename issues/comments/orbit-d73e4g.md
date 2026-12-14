# Comments: orbit-d73e4g

<!-- orbit:comment {"author":"rodrigomendes","created_at":"2026-12-10T20:29:24.562176Z"} -->
Fixed in d668f01 on ticket/orbit-d73e4g (worktree .worktrees/orbit-d73e4g). Board::resolve_target now resolves a link target that is the .orbit/board pointer file through resolve_orbit_dir, covering discovery, conflicting_board_for, is_member, and repo add's shadow check. New integration test a_link_naming_an_orbit_pointer_file_resolves_the_board reproduces the LINK_NOT_FOUND and passes; cargo fmt, clippy -D warnings, and cargo test --all are clean. Decision on acceptance item 3: repo add and board move already write the resolved Board root via write_link_at, never the pointer-file path, so no writer change was needed. Docs updated in SPEC.md and ARCHITECTURE.md.
<!-- /orbit:comment -->
