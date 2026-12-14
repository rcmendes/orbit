# Comments: orbit-c8gab3

<!-- orbit:comment {"author":"claude-release","created_at":"2026-11-18T03:12:59.418744Z"} -->
Audit of the 21 subtasks of orbit-t2c704 against their acceptance criteria, on origin/main (0.10.17): cargo test 873 passed / 0 failed, clippy -D warnings clean, fmt clean. Spot-checked by running the binary: batch add/link/property/claim/submit/review, capabilities, changes --since and --limit, history, digest rollup, schema, profile loading. Criteria map to code and tests (registry parity test, policy tests, golden tests, ADR 0009 marked superseded, ADR 0022 linked from ARCHITECTURE and GLOSSARY). One drift found and fixed: `changes --limit` help said "newest" while the behavior (and CHANGELOG, docs/commands.md) keeps the oldest events and returns a cursor; help.rs corrected. Not verified: remote GitHub sync against a live repository, Windows. Release prep is on branch release/0.11.0 (version 0.11.0, CHANGELOG, README, RELEASING); not pushed or tagged.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"claude-release","created_at":"2026-11-18T03:12:59.527254Z"} -->
Audit done; see comment. Release prep on release/0.11.0.
<!-- /orbit:comment -->
