# Comments: orbit-94ps4g

<!-- orbit:comment {"author":"opencode-agent","created_at":"2026-11-15T16:40:03.251893Z"} -->
Reproduced the failure with the user-level sccache wrapper. `RUSTC_WRAPPER= cargo install --path . --force` succeeded. Documented the per-command workaround in README.md. `RUSTC_WRAPPER= cargo test` passed (635 tests). Commit: eb2ccc0.
<!-- /orbit:comment -->
