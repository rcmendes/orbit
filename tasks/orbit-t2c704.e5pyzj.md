---
title: Errors, versioning, capabilities and golden tests
status: in_progress
type: task
priority: 1
depends_on:
- orbit-t2c704.q90s3d
parent: orbit-t2c704
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-16T20:24:13.216235Z
lease_until: 2026-11-16T20:54:13.216235Z
source_key: platform:contract
created_at: 2026-11-16T14:58:25.434336Z
updated_at: 2026-11-16T20:24:13.216235Z
---

Goal: RFC 9457 style errors with retryable, semver contract version in Board config, orbit capabilities handshake, golden tests for the new contract.

Acceptance criteria:
- [ ] every error has type, title, detail, retryable, hint
- [ ] older binary refuses a newer Board
- [ ] capabilities lists contract version, modules and workflow
- [ ] golden tests cover add, ready, claim, show, transition, batch