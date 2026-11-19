---
title: Session-start hook always emits the harness id
status: in_progress
key: ORBIT-153
type: sub-task
priority: high
parent: orbit-30pqbg
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-11-19T12:57:45.932518Z
  lease_until: 2026-11-19T13:27:45.932518Z
reporter: rodrigomendes
source_key: kinetic:h2:orient
created_at: 2026-11-19T12:28:55.830571Z
updated_at: 2026-11-19T12:57:46.083534Z
---

Goal: orient.py emits `kinetic harness: <id>` as the first context line in every case, including outside a project and with no open run.

Acceptance criteria:
- [ ] the line is emitted with and without a project or run
- [ ] the id comes from the hook's --harness argument
- [ ] tests for each hook format that orient.py serves