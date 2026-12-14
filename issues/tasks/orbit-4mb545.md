---
title: Digest-driven retro and spec status
status: done
key: ORBIT-185
resolution: completed
type: task
priority: low
links:
- type: blocks
  target: orbit-mf7e8x
parent: orbit-sqhtmz
checkpoint:
  by: impl-185
  at: 2026-11-28T21:43:41.381325Z
  progress: overlay committed, tests pass
repository: orbit
reporter: rodrigomendes
source_key: mp-overlays:retro-status
created_at: 2026-11-28T21:20:35.829731Z
updated_at: 2026-11-28T21:48:11.886527Z
resolved_at: 2026-11-28T21:48:11.886527Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

`orbit digest`, `orbit tree` and `orbit changes` replace hand-built state reads in `retro`/`wayfinder` status steps. Overlay reads rollups instead of re-deriving them.

Acceptance
- [ ] Spec status from one digest call
- [ ] Retro uses changes/history, not reconstructed state