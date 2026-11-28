---
title: Document overlay vs stock vs kinetic boundary
status: ready
key: ORBIT-188
type: task
priority: medium
links:
- type: blocks
  target: orbit-21p2qb
- type: blocks
  target: orbit-x31p4j
parent: orbit-sqhtmz
repository: orbit
reporter: rodrigomendes
source_key: mp-overlays:docs-boundary
created_at: 2026-11-28T21:20:35.881054Z
updated_at: 2026-11-28T21:20:35.914749Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

One guide: which skill to use when, what each overlay replaces, how to uninstall them, and how this relates to kinetic (optional, separate). Update docs/agents guides and README.

Acceptance
- [ ] Guide lists every overlay with replaced steps
- [ ] Uninstall/disable documented
- [ ] Kinetic relationship stated without dependency