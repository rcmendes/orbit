---
title: Version handshake and capability negotiation
status: todo
type: task
priority: 1
depends_on:
- orbit-t2c704.e5pyzj
parent: orbit-zd1krr
verification: kinetic tests
repo: orbit
source_key: kinetic:handshake
created_at: 2026-11-16T14:58:25.741499Z
updated_at: 2026-11-16T14:58:25.741499Z
---

Goal: Kinetic checks orbit capabilities and the contract version on start and stops with a clear message when a required module is missing.

Acceptance criteria:
- [ ] unsupported Orbit is rejected with the missing capabilities listed
- [ ] optional modules degrade gracefully