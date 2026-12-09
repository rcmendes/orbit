# Comments: orbit-74rqmv

<!-- orbit:comment {"author":"devin","created_at":"2026-12-09T20:11:57.119145Z"} -->
Fixed: extracted a shared visible_board_anchor rule so the interactive 'visible folder' prompt resolves an implicit .orbit target to the enclosing root, same as --visible. Verified end-to-end under a PTY (option 2 + default 'issues' creates <repo>/issues, exit 0). Explicit .orbit targets still return INVALID_ARGUMENT. Unit tests added; full suite green (51 binaries). No docs change needed — docs describe --visible semantics and never documented the prompt; the fix restores documented behavior. Commit 50827c2.
<!-- /orbit:comment -->
