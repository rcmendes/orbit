---
title: Declare query and idempotent-write, with contract sections
status: in_progress
key: ORBIT-144
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-7569bx
parent: orbit-4mrqnt
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-11-18T19:55:43.712635Z
  lease_until: 2026-11-18T20:54:14.352787Z
reporter: rodrigomendes
source_key: kinetic:r2:declare
created_at: 2026-11-18T19:06:19.254126Z
updated_at: 2026-11-18T20:24:14.352787Z
---

Goal: The Orbit store already reads the change feed and guards writes with idempotency keys and if_version; add query and idempotent-write to CAPABILITIES, declare them, and cover them in the contract suite. Local implements query itself (changes and rollup from state.json).

Acceptance criteria:
- [ ] Orbit declares both; local declares query
- [ ] contract tests for both capabilities
- [ ] local run behavior unchanged