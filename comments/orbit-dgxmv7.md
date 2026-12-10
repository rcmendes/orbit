# Comments: orbit-dgxmv7

<!-- orbit:comment {"author":"devin","created_at":"2026-12-10T00:35:36.692428Z"} -->
Fixed Windows CI failures on release/0.14.0: f781422 isolates platform-specific symlink handling for Clippy, and b5233eb makes the setup test remove either a symlink or Windows directory fallback. Local fmt/clippy/tests/setup/dist/version checks pass; PR #62 CI is green and mergeable.
<!-- /orbit:comment -->
