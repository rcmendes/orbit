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
  at: 2026-12-11T21:47:43.445104Z
  progress: PR76 metadata and PR77 Windows test fix merged. Full platform CI and installer smoke passed for d3ed04c (push run 48880863993). v0.19.0 pushed at merged main b8690f9; release workflow starting.
  next: Verify release artifacts and npm publication, trigger Install smoke, then close task and epic.
component: release
repository: orbit
assignee:
  name: codex
  kind: agent
lease:
  claimed_at: 2026-12-11T21:29:26.372573Z
  lease_until: 2026-12-11T22:12:38.585956Z
reporter: claude
source_key: orbit:tracker-only:release
created_at: 2026-12-11T18:27:14.291056Z
updated_at: 2026-12-11T21:47:43.445104Z
---

## What to build

Cut the release that ships the removals, following `docs/RELEASING.md`.

## Acceptance criteria

- [ ] `Cargo.toml` version is 0.19.0 and `CHANGELOG.md` has a 0.19.0 entry listing: overlays removed, built-in `mattpocock` profile removed (Boards that applied it keep their workflow in config.toml), `ORBIT MATTPOCOCK` block removed, neutral tracker guide, ADR 0025.
- [ ] The CHANGELOG entry is marked as a breaking change for anyone using `orbit setup mattpocock` overlays.
- [ ] The release steps in `docs/RELEASING.md` complete, and the release list there gains a `v0.19.0` line.