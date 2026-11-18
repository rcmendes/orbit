---
title: Capability vocabulary and the store contract test suite
status: done
key: ORBIT-143
resolution: completed
type: sub-task
priority: high
parent: orbit-4mrqnt
repository: orbit
reporter: rodrigomendes
source_key: kinetic:r2:contract
created_at: 2026-11-18T19:06:19.231901Z
updated_at: 2026-11-18T19:55:43.568801Z
---

Goal: Define the new capability names and contracts in ticket_store.py and add tests/store_contract.py, run against every store; a capability section runs only for stores that declare it.

Acceptance criteria:
- [ ] local and Orbit stores pass the suite
- [ ] a minimal fake store passes with core methods only
- [ ] no Orbit words outside orbit_store.py, trackers/orbit.md, profiles/kinetic.toml