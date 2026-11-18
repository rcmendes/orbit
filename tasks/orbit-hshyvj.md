---
title: Declare query and idempotent-write, with contract sections
status: done
key: ORBIT-144
resolution: completed
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-7569bx
parent: orbit-4mrqnt
repository: orbit
reporter: rodrigomendes
source_key: kinetic:r2:declare
created_at: 2026-11-18T19:06:19.254126Z
updated_at: 2026-11-18T20:24:14.480438Z
---

Goal: The Orbit store already reads the change feed and guards writes with idempotency keys and if_version; add query and idempotent-write to CAPABILITIES, declare them, and cover them in the contract suite. Local implements query itself (changes and rollup from state.json).

Acceptance criteria:
- [ ] Orbit declares both; local declares query
- [ ] contract tests for both capabilities
- [ ] local run behavior unchanged