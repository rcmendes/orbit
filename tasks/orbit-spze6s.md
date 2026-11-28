---
title: 'orbit-implement-spec: leases, heartbeats and checkpoints for implementers'
status: in_progress
key: ORBIT-181
type: task
priority: high
links:
- type: blocks
  target: orbit-mf7e8x
parent: orbit-sqhtmz
checkpoint:
  by: impl-181
  at: 2026-11-28T21:30:50.115591Z
  progress: overlay SKILL.md written; tests running
  next: commit
repository: orbit
assignee:
  name: impl-181
  kind: agent
lease:
  claimed_at: 2026-11-28T21:28:35.086115Z
  lease_until: 2026-11-28T22:00:50.337735Z
reporter: rodrigomendes
source_key: mp-overlays:implement-core
created_at: 2026-11-28T21:20:35.763159Z
updated_at: 2026-11-28T21:30:50.337735Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

Stock `implement-spec` implementers are fire-and-forget. The overlay claims each ticket with a lease (`orbit claim --worktree --base`), heartbeats, checkpoints at each tdd cycle, and on a crash a takeover agent resumes from the checkpoint (`claim --steal`). Keep the stock frontier/merge loop; use `orbit ready --parent <spec>` as the frontier.

Acceptance
- [ ] Implementer brief is pointer-only (ticket id)
- [ ] Checkpoint written per cycle; takeover resumes from it
- [ ] Stale lease handled without losing work
- [ ] Single-repo specs still produce one integration branch and PR as stock