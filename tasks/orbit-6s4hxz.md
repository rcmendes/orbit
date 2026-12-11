---
title: 'Release 0.19.0: Orbit as tracker only'
status: in_progress
key: ORBIT-231
type: task
priority: medium
labels:
- enhancement
- ready-for-agent
links:
- type: blocks
  target: orbit-q7krbq
- type: blocks
  target: orbit-8tkqm6
parent: orbit-dvxyqv
checkpoint:
  by: codex
  at: 2026-12-11T22:01:05.999177Z
  progress: v0.19.0 public GitHub Release recovered from workflow HTTP500 using original verified assets (17 assets). All archived-binary smoke checks pass; post-release Install smoke run48884614842 passes all platforms and npm public route. Publish npm recovery run48884610752 succeeded, but npm public registry has no0.19.0 yet (latest0.14.0); checking processing/staged approval.
  next: Verify npm0.19.0 becomes public; staged approval may require maintainer2FA. Then finish task/epic and remove worktree.
component: release
repository: orbit
assignee:
  name: codex
  kind: agent
lease:
  claimed_at: 2026-12-11T21:29:26.372573Z
  lease_until: 2026-12-11T22:21:11.507406Z
reporter: claude
source_key: orbit:tracker-only:release
created_at: 2026-12-11T18:27:14.291056Z
updated_at: 2026-12-11T22:01:05.999177Z
---

## What to build

Cut the release that ships the removals, following `docs/RELEASING.md`.

## Acceptance criteria

- [ ] `Cargo.toml` version is 0.19.0 and `CHANGELOG.md` has a 0.19.0 entry listing: overlays removed, built-in `mattpocock` profile removed (Boards that applied it keep their workflow in config.toml), `ORBIT MATTPOCOCK` block removed, neutral tracker guide, ADR 0025.
- [ ] The CHANGELOG entry is marked as a breaking change for anyone using `orbit setup mattpocock` overlays.
- [ ] The release steps in `docs/RELEASING.md` complete, and the release list there gains a `v0.19.0` line.