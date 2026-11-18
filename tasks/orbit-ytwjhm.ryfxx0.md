---
title: Release GitHub integration and add capability checks
status: done
key: ORBIT-19
type: sub-task
priority: high
labels:
- enhancement
- ready-for-agent
links:
- type: blocks
  target: orbit-ytwjhm.z30hsp
- type: blocks
  target: orbit-ytwjhm.r290vd
- type: blocks
  target: orbit-ytwjhm.0nbgfx
- type: blocks
  target: orbit-ytwjhm.2c9xqh
- type: blocks
  target: orbit-ytwjhm.v8vgqe
- type: blocks
  target: orbit-ytwjhm.q567ya
- type: blocks
  target: orbit-ytwjhm.7x1cqh
- type: blocks
  target: orbit-ytwjhm.63nzes
parent: orbit-ytwjhm
checkpoint:
  by: impl-ryfxx0
  at: 2026-10-28T16:34:21.576987Z
  progress: Latest integrate/orbit-ytwjhm (eebe488) is already an ancestor; merge completed as up-to-date with no conflicts. Final sequential cargo test --all (396 passed), no-default capability tests (3 passed), release artifact smoke (macOS), dist generate/plan, docs/setup checks, and clean worktree all verified. Windows smoke is wired in CI but PowerShell is unavailable locally.
  next: Work complete; record completion.
component: release
created_at: 2026-10-28T15:24:14.709930Z
updated_at: 2026-10-28T16:34:25.469307Z
---

## Goal

Make the GitHub provider and Triage workflow available in released binaries, and make version or capability mismatches obvious.

## Scope

- Include `orbit github` and `orbit triage` in the next release artifacts.
- Update `CHANGELOG.md`, `README.md`, and the GitHub setup documentation for the released UX.
- Add onboarding and smoke coverage for connect, status, adopt/create, sync preview/apply, and Triage review.
- Add a capability check for Boards with `[github]` configuration when the running binary does not support the provider.
- Document the minimum Orbit version required for GitHub sync.
- Ensure installers and package metadata do not ship a binary without the feature.

## Acceptance criteria

- A released binary exposes `orbit github` and `orbit triage`.
- The documented quickstart works against a fresh Board.
- CI smoke tests exercise the GitHub fixture without calling the network.
- A Board with GitHub configuration produces a clear upgrade message when the binary lacks support.
- Release notes state the minimum version and any personal-account basic-mode limitations.

## Verification

- Run the release smoke suite on supported platforms.
- Run `orbit doctor` against a configured fixture Board.
