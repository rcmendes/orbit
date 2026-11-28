---
title: 'orbit-to-tickets: atomic batch publish with repositories and edges'
status: in_progress
key: ORBIT-180
type: task
priority: high
links:
- type: blocks
  target: orbit-mf7e8x
parent: orbit-sqhtmz
checkpoint:
  by: impl-180
  at: 2026-11-28T21:30:57.794170Z
  progress: overlay + registry + test written; full cargo test running
repository: orbit
assignee:
  name: impl-180
  kind: agent
lease:
  claimed_at: 2026-11-28T21:28:33.376169Z
  lease_until: 2026-11-28T21:58:54.684806Z
reporter: rodrigomendes
source_key: mp-overlays:to-tickets
created_at: 2026-11-28T21:20:35.746547Z
updated_at: 2026-11-28T21:30:57.794170Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

Run the stock `to-tickets` quiz unchanged, then publish the approved breakdown as one `orbit batch` (all-or-none, Source Keys so a retry finishes it). Each ticket carries its Repository, blocking edges via `depend`, `ready-for-agent` via the profile transition, spec as epic parent. Use `--dry-run` first.

Acceptance
- [ ] Whole breakdown published in one commit; crash retry is safe
- [ ] Per-ticket repository set; cross-repo edges created
- [ ] Dry-run shown to the user before write
- [ ] Falls back to stock behavior on a Board without batch capability