---
title: Blocked implementers file orbit ask instead of guessing
status: in_progress
key: ORBIT-183
type: task
priority: medium
links:
- type: blocks
  target: orbit-spze6s
parent: orbit-sqhtmz
checkpoint:
  by: impl-183
  at: 2026-11-28T21:38:22.061710Z
  progress: overlay section added, tests green
repository: orbit
assignee:
  name: impl-183
  kind: agent
lease:
  claimed_at: 2026-11-28T21:32:47.719016Z
  lease_until: 2026-11-28T22:02:59.489697Z
reporter: rodrigomendes
source_key: mp-overlays:ask-answer
created_at: 2026-11-28T21:20:35.796337Z
updated_at: 2026-11-28T21:38:22.061710Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

When an implementer cannot proceed, it records `orbit ask`, the ticket leaves the ready queue, and the orchestrator continues with other frontier tickets. `orbit answer` restores it. Surface open asks to the user in the orchestrator summary.

Acceptance
- [ ] Open ask removes the ticket from the frontier
- [ ] Orchestrator reports open asks at checkpoints and at the end
- [ ] Answer resumes from the recorded status