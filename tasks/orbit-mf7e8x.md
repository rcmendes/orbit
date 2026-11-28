---
title: Overlay pack scaffold, install path and routing rule
status: in_progress
key: ORBIT-177
type: task
priority: high
parent: orbit-sqhtmz
checkpoint:
  by: impl-177
  at: 2026-11-28T21:25:52.220488Z
  progress: overlay module, setup wiring, tests written
repository: orbit
assignee:
  name: impl-177
  kind: agent
lease:
  claimed_at: 2026-11-28T21:24:44.437907Z
  lease_until: 2026-11-28T21:55:52.149844Z
reporter: rodrigomendes
source_key: mp-overlays:scaffold
created_at: 2026-11-28T21:20:35.689318Z
updated_at: 2026-11-28T21:25:52.220488Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

Define where overlay skills live in the Orbit repo, how `orbit setup mattpocock` installs them (managed sections, idempotent, `--check` aware, `--remove` aware), their naming (`orbit-<stock-skill>`), and the routing rule that sends single-repo small specs to the stock skill.

Acceptance
- [ ] Overlay skill folder layout and naming documented
- [ ] `orbit setup mattpocock` installs and `--check` reports overlays
- [ ] Routing rule written and testable (repo count, ticket count)
- [ ] Re-running setup is idempotent