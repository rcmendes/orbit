---
title: 'Release 0.19.0: Orbit as tracker only'
status: done
key: ORBIT-231
resolution: completed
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
reporter: claude
source_key: orbit:tracker-only:release
properties:
  evidence:
    items:
    - at: 2026-12-11T22:03:58.035717+00:00
      by: codex
      commands:
      - cargo test
      - cargo clippy --all-targets -- -D warnings
      - cargo fmt --check
      - python3 scripts/test-version-bump.py
      - dist generate --check
      - dist plan
      - cargo build --release
      - bash scripts/onboarding-smoke.sh
      commit: b8690f97215a4d74fad84a39296e2d0087f08491
      exit_code: 0
      kind: agent
      note: Published https://github.com/rcmendes/orbit/releases/tag/v0.19.0 with 17 verified workflow assets. Full local suite 998 passed, 1 ignored; board-view Windows assertion fix PR77, platform CI/tag CI and all artifact smoke jobs passed. Host step hit HTTP500; recovered release from original artifacts without moving tag. Publish npm recovery run48884610752 succeeded; public npm latest verified0.19.0. Final Install smoke run48884614842 attempt2 passed all platforms/npm after registry propagation. Standards and Spec reviews clean. PR76 metadata and PR77 test-only correction merged; no product behavior changed by correction.
  orbit:
    review:
      rounds: 1
      submitted_at: 2026-12-11T22:03:58.035717+00:00
      submitted_by: codex
      submitted_kind: agent
created_at: 2026-12-11T18:27:14.291056Z
updated_at: 2026-12-11T22:04:08.852838Z
resolved_at: 2026-12-11T22:04:08.852838Z
---

## What to build

Cut the release that ships the removals, following `docs/RELEASING.md`.

## Acceptance criteria

- [ ] `Cargo.toml` version is 0.19.0 and `CHANGELOG.md` has a 0.19.0 entry listing: overlays removed, built-in `mattpocock` profile removed (Boards that applied it keep their workflow in config.toml), `ORBIT MATTPOCOCK` block removed, neutral tracker guide, ADR 0025.
- [ ] The CHANGELOG entry is marked as a breaking change for anyone using `orbit setup mattpocock` overlays.
- [ ] The release steps in `docs/RELEASING.md` complete, and the release list there gains a `v0.19.0` line.