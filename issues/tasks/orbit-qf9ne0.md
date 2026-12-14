---
title: Session-start hook always emits the harness id
status: done
key: ORBIT-153
resolution: completed
type: sub-task
priority: high
parent: orbit-30pqbg
repository: orbit
reporter: rodrigomendes
source_key: kinetic:h2:orient
created_at: 2026-11-19T12:28:55.830571Z
updated_at: 2026-11-19T13:19:30.996433Z
---

Goal: orient.py emits `kinetic harness: <id>` as the first context line in every case, including outside a project and with no open run.

Acceptance criteria:
- [ ] the line is emitted with and without a project or run
- [ ] the id comes from the hook's --harness argument
- [ ] tests for each hook format that orient.py serves