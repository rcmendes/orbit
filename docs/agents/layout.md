---
topology: single
isolation: worktree
verify: cargo clippy --all-targets && cargo test
glossary: GLOSSARY.md
adr: docs/adr/
standards:
  - language: rust
    source: preset
design: [ddd, hexagonal]
guidelines: []
---

Single Rust repository; the Orbit Board is the issue tracker.
