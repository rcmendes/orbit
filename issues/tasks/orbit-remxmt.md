---
title: Remove overlays, the built-in mattpocock profile and the ORBIT MATTPOCOCK block
status: done
key: ORBIT-229
resolution: completed
type: task
priority: high
labels:
- enhancement
- ready-for-agent
parent: orbit-dvxyqv
checkpoint:
  by: codex
  at: 2026-12-11T18:36:29.016315Z
  progress: Removed skill installation, built-in profile, guidance block and consumer version warnings. Focused CLI tests, cargo check, fmt and all-target Clippy pass. Full suite running; review comparison confirmation pending.
  next: Finish full suite, two-axis review, commit and PR.
component: setup
verification: cargo test && cargo clippy --all-targets -- -D warnings
repository: orbit
reporter: claude
source_key: orbit:tracker-only:remove
properties:
  evidence:
    items:
    - at: 2026-12-11T18:38:09.761369+00:00
      by: codex
      commands:
      - cargo test
      - cargo fmt --check
      - cargo clippy --all-targets -- -D warnings
      commit: 897aa26
      exit_code: 0
      kind: agent
      note: 'PR https://github.com/rcmendes/orbit/pull/73; focused CLI tests and cargo check pass. Standards review: 0 findings; Spec review: 0 functional findings. Broad grep criterion conflicts with retained target/upstream headings and also matches unrelated UI terminology/history. Guide rewrite deferred to ORBIT-230.'
  orbit:
    review:
      rounds: 1
      submitted_at: 2026-12-11T18:38:09.761369+00:00
      submitted_by: codex
      submitted_kind: agent
created_at: 2026-12-11T18:27:14.291001Z
updated_at: 2026-12-11T18:38:21.597298Z
resolved_at: 2026-12-11T18:38:21.597298Z
---

## What to build

Delete the agent-workflow pieces from `orbit setup mattpocock`, leaving the target in place for the tracker guide.

- Overlays: delete `overlays/` and `src/overlay.rs`, and every install, `--check`, `--remove` and `.claude/skills` link path for them in `src/setup.rs`, plus references in `src/lib.rs`, `src/cli.rs` and `src/help.rs`.
- Built-in profile: delete `MATPOCOCK_PROFILE` and its `BUILTIN_PROFILES` entry in `src/profile.rs` and the `profile::builtin("mattpocock")` use in `src/setup.rs`. `orbit setup mattpocock` no longer applies any profile. Keep profile resolution from files (`<board>/profiles/`, `./profiles/`, explicit paths).
- Remove the mattpocock-skills tested-range warnings from `src/doctor.rs` and `src/capabilities.rs`.
- Remove the `ORBIT MATTPOCOCK` markers and the "Creating Orbit tickets" block writer in `src/setup.rs`.
- Docs: delete `docs/guides/overlays.md`; remove overlay and built-in-profile mentions from `README.md`, `docs/guides/agents.md`, `docs/guides/quickstart.md`, `docs/commands.md`, `docs/ARCHITECTURE.md` and `orbit setup --help`.
- Tests: update `tests/setup.rs`, `tests/profiles.rs` (use a file profile fixture instead of the built-in) and `tests/onboarding.rs`. Keep `tests/setup_conformance.rs`, which guards the upstream contract headings.

The guide text itself is rewritten in the next ticket; here, only remove the sentences that name overlays or the profile so the build stays consistent.

## Acceptance criteria

- [ ] `orbit setup mattpocock` (project scope) writes only `docs/agents/issue-tracker.md` and `docs/agents/triage-labels.md`, plus the generic `ORBIT INTEGRATION` instructions block, and writes nothing to `.agents/skills`, `.claude/skills` or `config.toml`.
- [ ] `orbit setup mattpocock --print` and `--check` mention no overlay and no profile.
- [ ] `orbit setup ./some-profile.toml` still applies a file profile (covered by a test).
- [ ] `orbit doctor` and `orbit capabilities` emit no mattpocock-skills version warning.
- [ ] `grep -rniE 'overlay|MATTPOCOCK' src tests docs README.md` matches only ADR history and the CHANGELOG.
- [ ] Verification command passes.