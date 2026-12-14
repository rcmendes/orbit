---
title: Triage overlay using orbit triage_context/apply/review
status: done
key: ORBIT-187
resolution: completed
type: task
priority: low
links:
- type: blocks
  target: orbit-mf7e8x
parent: orbit-sqhtmz
checkpoint:
  by: impl-187
  at: 2026-11-28T21:42:03.452711Z
  progress: overlay + test written; running fmt/clippy/test
repository: orbit
reporter: rodrigomendes
source_key: mp-overlays:triage-enrich
created_at: 2026-11-28T21:20:35.863650Z
updated_at: 2026-11-28T21:48:12.009777Z
resolved_at: 2026-11-28T21:48:12.009777Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

`orbit triage` only enriches metadata (docs say it is not the Matt triage skill). Overlay lets the stock triage conversation call `triage_context` for input and `triage_apply`/`triage_review` for writes, keeping the stock quiz and agent brief.

Acceptance
- [ ] Stock triage steps unchanged; Orbit calls replace only the write steps
- [ ] Documents the boundary with metadata-only `orbit triage`