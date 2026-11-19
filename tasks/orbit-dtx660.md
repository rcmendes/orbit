---
title: kinetic update and /kinetic:update
status: in_progress
key: ORBIT-159
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-rqceh4
parent: orbit-30pqbg
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-11-19T15:38:26.574978Z
  lease_until: 2026-11-19T16:08:26.574978Z
reporter: rodrigomendes
source_key: kinetic:h2:update
created_at: 2026-11-19T12:28:55.951521Z
updated_at: 2026-11-19T15:38:26.574978Z
---

Goal: show the release notes, pull the checkout with --ff-only only when clean and on main, re-run install for every harness with a manifest, run the Claude Code marketplace update and say a restart is needed, warn about open runs, check the minimum Orbit version. Ask before each step that changes anything.

Acceptance criteria:
- [ ] refuses with a reason on a dirty or non-main checkout
- [ ] reinstalls every manifest harness
- [ ] nothing changes without confirmation