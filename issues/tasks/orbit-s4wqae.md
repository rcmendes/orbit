---
title: End-to-end validation on a real cross-repo spec
status: done
key: ORBIT-189
resolution: completed
type: task
priority: high
links:
- type: blocks
  target: orbit-21p2qb
- type: blocks
  target: orbit-kjcrdv
- type: blocks
  target: orbit-x31p4j
- type: blocks
  target: orbit-gfgek1
parent: orbit-sqhtmz
repository: orbit
reporter: rodrigomendes
source_key: mp-overlays:e2e
created_at: 2026-11-28T21:20:35.898062Z
updated_at: 2026-11-29T13:12:34.054963Z
resolved_at: 2026-11-29T13:12:34.054963Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

Run grill, to-spec, orbit-to-tickets, orbit-implement-spec on a spec touching two member repos, including a forced crash and an `ask`. Record what broke and file follow-ups. Success criteria from the epic.

Acceptance
- [ ] Two-repo spec completes with per-repo PRs
- [ ] Crash takeover and ask/answer exercised
- [ ] Findings filed as issues