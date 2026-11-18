---
title: Capability vocabulary and the store contract test suite
status: in_progress
key: ORBIT-143
type: sub-task
priority: high
parent: orbit-4mrqnt
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-11-18T19:10:32.702483Z
  lease_until: 2026-11-18T19:40:32.702483Z
reporter: rodrigomendes
source_key: kinetic:r2:contract
created_at: 2026-11-18T19:06:19.231901Z
updated_at: 2026-11-18T19:10:32.702483Z
---

Goal: Define the new capability names and contracts in ticket_store.py and add tests/store_contract.py, run against every store; a capability section runs only for stores that declare it.

Acceptance criteria:
- [ ] local and Orbit stores pass the suite
- [ ] a minimal fake store passes with core methods only
- [ ] no Orbit words outside orbit_store.py, trackers/orbit.md, profiles/kinetic.toml