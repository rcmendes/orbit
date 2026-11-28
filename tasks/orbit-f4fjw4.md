---
title: Document overlay vs stock vs kinetic boundary
status: in_progress
key: ORBIT-188
type: task
priority: medium
links:
- type: blocks
  target: orbit-21p2qb
- type: blocks
  target: orbit-x31p4j
parent: orbit-sqhtmz
checkpoint:
  by: impl-188
  at: 2026-11-28T21:48:52.409542Z
  progress: guide committed
repository: orbit
assignee:
  name: impl-188
  kind: agent
lease:
  claimed_at: 2026-11-28T21:48:20.173959Z
  lease_until: 2026-11-28T22:18:20.173959Z
reporter: rodrigomendes
source_key: mp-overlays:docs-boundary
created_at: 2026-11-28T21:20:35.881054Z
updated_at: 2026-11-28T21:48:52.409542Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

One guide: which skill to use when, what each overlay replaces, how to uninstall them, and how this relates to kinetic (optional, separate). Update docs/agents guides and README.

Acceptance
- [ ] Guide lists every overlay with replaced steps
- [ ] Uninstall/disable documented
- [ ] Kinetic relationship stated without dependency