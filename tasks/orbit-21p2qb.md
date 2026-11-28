---
title: 'orbit-implement-spec multi-repo: per-repo integration branches, PRs and ordering'
status: in_progress
key: ORBIT-184
type: task
priority: high
links:
- type: blocks
  target: orbit-spze6s
- type: blocks
  target: orbit-0fbbxt
parent: orbit-sqhtmz
checkpoint:
  by: impl-184
  at: 2026-11-28T21:42:13.617342Z
  progress: section + test green
repository: orbit
assignee:
  name: impl-184
  kind: agent
lease:
  claimed_at: 2026-11-28T21:35:03.232289Z
  lease_until: 2026-11-28T22:05:10.330955Z
reporter: rodrigomendes
source_key: mp-overlays:multi-repo
created_at: 2026-11-28T21:20:35.813215Z
updated_at: 2026-11-28T21:42:13.617342Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

Group the spec's tickets by Repository. Create one integration branch per repo; claim with `--base <that repo's integration branch>`; honor cross-repo `depend` edges across repos; run stock `code-review` and `pr` once per repo and cross-link the PRs; clean up worktrees in every repo. Gate on the Board having more than one member Repository with tickets in the spec.

Acceptance
- [ ] One integration branch and draft PR per repo; PRs cross-link
- [ ] Cross-repo blockers respected in the frontier
- [ ] code-review runs per repo
- [ ] Worktrees cleaned in all repos
- [ ] Does not require or call kinetic