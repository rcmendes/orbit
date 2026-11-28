---
title: Upstream version detection and drift check in orbit doctor
status: in_progress
key: ORBIT-178
type: task
priority: medium
parent: orbit-sqhtmz
checkpoint:
  by: impl-178
  at: 2026-11-28T22:17:35.301933Z
  progress: implemented, tests pass, committed
repository: orbit
assignee:
  name: impl-178
  kind: agent
lease:
  claimed_at: 2026-11-28T21:24:44.163797Z
  lease_until: 2026-11-28T22:45:15.959067Z
reporter: rodrigomendes
source_key: mp-overlays:drift-guard
created_at: 2026-11-28T21:20:35.708218Z
updated_at: 2026-11-28T22:17:35.301933Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

Today `detects_mattpocock_skills` only checks the skill is installed. Read the installed upstream version, record the tested range in the profile, warn in `orbit doctor`/`orbit capabilities` when outside it.

Acceptance
- [ ] Installed version detected from the plugin or skills checkout
- [ ] Doctor warns outside the tested range, names the range
- [ ] Test covers in-range, out-of-range, and not-installed