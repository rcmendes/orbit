---
title: Version handshake and capability negotiation
status: in_progress
key: ORBIT-123
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.e5pyzj
parent: orbit-zd1krr
verification: kinetic tests
repository: orbit
assignee:
  name: kinetic-handshake
  kind: agent
lease:
  claimed_at: 2026-11-18T12:01:27.708868Z
  lease_until: 2026-11-18T12:31:27.708868Z
source_key: kinetic:handshake
created_at: 2026-11-16T14:58:25.741499Z
updated_at: 2026-11-18T12:01:27.708868Z
---

Goal: Kinetic checks orbit capabilities and the contract version on start and stops with a clear message when a required module is missing.

Acceptance criteria:
- [ ] unsupported Orbit is rejected with the missing capabilities listed
- [ ] optional modules degrade gracefully