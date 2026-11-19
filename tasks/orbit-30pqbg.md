---
title: 'Kinetic: the session''s harness id and update detection'
status: in_progress
key: ORBIT-152
type: epic
priority: high
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-11-19T16:42:20.510632Z
  lease_until: 2026-11-19T17:12:20.510632Z
reporter: rodrigomendes
source_key: kinetic:h2:epic
created_at: 2026-11-19T12:28:55.807909Z
updated_at: 2026-11-19T16:42:20.510632Z
---

Two problems after 0.7.0: skills use the default harness when several are installed, and nothing notices a stale plugin or checkout. Spec: docs/specs/kinetic-harness-and-updates-design.md (rcmendes/kinetic#34). Lives in the kinetic repository.