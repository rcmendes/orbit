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
  at: 2026-12-11T21:37:06.228449Z
  progress: Release metadata merged in PR76 (620a1cc); full suite 998 passed, local release/onboarding smoke and Clippy pass. Windows CI found inherited path-comparison test failures; test-only fix in PR77 (d3ed04c), reviewed clean, awaiting platform CI. No v0.19.0 tag pushed yet.
  next: Merge test correction after platform checks; tag v0.19.0, verify Release/npm and Install smoke.
component: release
repository: orbit
assignee:
  name: codex
  kind: agent
lease:
  claimed_at: 2026-12-11T21:29:26.372573Z
  lease_until: 2026-12-11T21:59:26.372573Z
reporter: claude
source_key: orbit:tracker-only:release
created_at: 2026-12-11T18:27:14.291056Z
updated_at: 2026-12-11T21:37:06.228449Z
---

## What to build

Cut the release that ships the removals, following `docs/RELEASING.md`.

## Acceptance criteria

- [ ] `Cargo.toml` version is 0.19.0 and `CHANGELOG.md` has a 0.19.0 entry listing: overlays removed, built-in `mattpocock` profile removed (Boards that applied it keep their workflow in config.toml), `ORBIT MATTPOCOCK` block removed, neutral tracker guide, ADR 0025.
- [ ] The CHANGELOG entry is marked as a breaking change for anyone using `orbit setup mattpocock` overlays.
- [ ] The release steps in `docs/RELEASING.md` complete, and the release list there gains a `v0.19.0` line.