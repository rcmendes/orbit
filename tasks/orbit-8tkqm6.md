---
title: Rewrite the mattpocock tracker guide as a neutral Orbit reference
status: done
key: ORBIT-230
resolution: completed
type: task
priority: medium
labels:
- enhancement
- ready-for-agent
links:
- type: blocks
  target: orbit-remxmt
parent: orbit-dvxyqv
checkpoint:
  by: codex
  at: 2026-12-11T18:47:31.644273Z
  progress: Neutral tracker guides and label mapping committed (dfcca83, 486fb14); focused CLI setup/conformance checks pass. Both review axes clean after fixing discovery wording. Full cargo test running; all-target Clippy and fmt passed.
  next: Finish full suite, open PR, submit evidence for review.
component: setup
verification: cargo test && cargo clippy --all-targets -- -D warnings
repository: orbit
reporter: claude
source_key: orbit:tracker-only:guide
properties:
  evidence:
    items:
    - at: 2026-12-11T18:48:37.290212+00:00
      by: codex
      commands:
      - cargo test
      - cargo test --test setup_conformance --test setup
      - cargo fmt --check
      - cargo clippy --all-targets -- -D warnings
      commit: 486fb14
      exit_code: 0
      kind: agent
      note: 'PR https://github.com/rcmendes/orbit/pull/74. Full suite: 998 passed, 1 ignored. Final focused CLI checks pass after documentation correction. Standards: 0 findings; Spec: discovery wording fixed and re-reviewed, 0 remaining findings. Worktree retained for review.'
  orbit:
    review:
      rounds: 1
      submitted_at: 2026-12-11T18:48:37.290212+00:00
      submitted_by: codex
      submitted_kind: agent
created_at: 2026-12-11T18:27:14.291031Z
updated_at: 2026-12-11T18:49:07.735365Z
resolved_at: 2026-12-11T18:49:07.735365Z
---

## What to build

Rewrite the `docs/agents/issue-tracker.md` that `orbit setup mattpocock` generates (the guide text in `src/setup.rs`, and the repository's own copy at `docs/agents/issue-tracker.md`) so it describes how Orbit works and prescribes no workflow.

Keep:
- The four headings the stock skills look up: `## Conventions`, `## When a skill says "publish to the issue tracker"`, `## When a skill says "fetch the relevant ticket"`, `## Wayfinding operations`.
- Board discovery, and Orbit's native operations as tracker features: claim/heartbeat/checkpoint/done, submit/review, ask/answer, batch, digest/changes/history, links and properties, triage context/review/apply.

Change:
- "Publish to the issue tracker" becomes: `orbit add`, with `--parent` and `orbit depend` when the calling skill provides a parent or blockers, and triage roles applied as `--label` (`ready-for-agent`, `needs-triage`, and so on). No required epic layout, no `plan.json` recipe, no `ready-for-agent` transition.
- `docs/agents/triage-labels.md` maps the five roles to labels and notes that `needs-triage`, `needs-info` and `ready-for-human` are in `board.non_ready_labels`.
- Move long command detail to `docs/commands.md` and link to it.

## Acceptance criteria

- [ ] The generated guide contains the four headings verbatim (`tests/setup_conformance.rs` passes).
- [ ] The guide never mentions overlays, profiles or a required publish layout.
- [ ] On a fresh Board with the standard workflow, following the publish section creates an Issue that `orbit ready` lists, and an Issue labelled `needs-triage` that it does not.
- [ ] Verification command passes.