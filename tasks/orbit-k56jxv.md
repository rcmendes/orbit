---
title: 'Docs: step-by-step mattpocock setup in README and overlay guide, validated'
status: done
key: ORBIT-199
resolution: completed
type: task
priority: low
repository: orbit
reporter: rodrigomendes
properties:
  evidence:
    items:
    - at: 2026-11-29T15:31:59.785178+00:00
      by: impl-ORBIT-199
      commands:
      - cargo test
      commit: d406985b4d5f9047358a2e71e291b99fe2a0958b
      exit_code: 0
      files:
      - README.md
      - docs/guides/overlays.md
      kind: agent
  orbit:
    review:
      reviewed_at: 2026-11-29T19:10:31.963975+00:00
      reviewed_by: rev-ORBIT-199
      reviewed_kind: agent
      rounds: 1
      submitted_at: 2026-11-29T15:31:59.785178+00:00
      submitted_by: impl-ORBIT-199
      submitted_kind: agent
      verdict: approve
created_at: 2026-11-29T15:26:05.362984Z
updated_at: 2026-11-29T19:10:31.963975Z
resolved_at: 2026-11-29T19:10:31.963975Z
---

Document the validated setup flow (orbit init, orbit setup mattpocock --print/apply/--check/--remove, --scope user, hand-written tracker doc skip) with a worked example, in README.md and docs/guides/overlays.md. Validated on a fresh scratch repo with a build from main (0.12.9); the installed v0.12.4 only writes the two tracker docs and no overlays.