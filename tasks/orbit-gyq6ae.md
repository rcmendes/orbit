---
title: 'Checkpoint capability: record implementer handoff and resume from it'
status: done
key: ORBIT-137
resolution: completed
type: sub-task
priority: medium
parent: orbit-zd1krr
repository: orbit
reporter: rodrigomendes
source_key: kinetic:cap-checkpoint
created_at: 2026-11-18T13:04:38.419964Z
updated_at: 2026-11-18T15:23:39.697772Z
---

Goal: Capability `checkpoint`: record each implementer handoff (progress, next, blocker) with `orbit checkpoint` and resume a ticket after a crash or takeover from the last checkpoint. Without the capability, resume from state.json and the report file as today.

Open question to close first: does the implementer write the checkpoint itself or does the orchestrator write it from the implementer's report?

Acceptance criteria:
- [ ] store methods `checkpoint(...)` and `last_checkpoint(...)` behind the `checkpoint` capability
- [ ] resume uses the last checkpoint when the store has the capability
- [ ] local-fallback test: no capability, behavior unchanged