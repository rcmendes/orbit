---
title: Typed links and properties from specs to ADRs, research and PRs
status: done
key: ORBIT-186
resolution: completed
type: task
priority: low
links:
- type: blocks
  target: orbit-0fbbxt
parent: orbit-sqhtmz
checkpoint:
  by: impl-186
  at: 2026-11-28T21:37:42.449108Z
  progress: overlay + test written, running full tests
  next: merge integration, commit
repository: orbit
reporter: rodrigomendes
source_key: mp-overlays:links-properties
created_at: 2026-11-28T21:20:35.846493Z
updated_at: 2026-11-28T21:38:23.779427Z
resolved_at: 2026-11-28T21:38:23.779427Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

When a skill produces an ADR, research note, prototype or PR, the overlay records it on the Issue via `orbit link` / `orbit property set` (repo, branch, PR url) so it is queryable.

Acceptance
- [ ] Links recorded for ADR, research, prototype
- [ ] PR url and branch stored per repo ticket
- [ ] Visible in `orbit show`