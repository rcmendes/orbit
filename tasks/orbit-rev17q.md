---
title: 'kinetic: README pointer to Orbit''s mattpocock overlays'
status: done
key: ORBIT-192
resolution: completed
type: sub-task
priority: low
links:
- type: blocks
  target: orbit-ef4nre
parent: orbit-23q4ea
checkpoint:
  by: impl-ORBIT-192
  at: 2026-11-29T01:35:28.582750Z
  progress: README note committed 56bbcf8; docs-only
  next: submit evidence
repository: kinetic-e2e
reporter: rodrigomendes
source_key: e2e189:kinetic
properties:
  evidence:
    items:
    - at: 2026-11-29T01:35:28.694815+00:00
      by: impl-ORBIT-192
      commands:
      - git diff --stat integration/orbit-23q4ea..HEAD (docs-only, README.md +2)
      commit: 56bbcf809914b34e8e6676d62413020682d4c405
      exit_code: 0
      files:
      - README.md
      kind: agent
  orbit:
    review:
      reviewed_at: 2026-11-29T01:35:43.481309+00:00
      reviewed_by: rev-ORBIT-192
      reviewed_kind: agent
      rounds: 1
      submitted_at: 2026-11-29T01:35:28.694815+00:00
      submitted_by: impl-ORBIT-192
      submitted_kind: agent
      verdict: approve
created_at: 2026-11-29T01:33:55.913698Z
updated_at: 2026-11-29T02:17:27.358025Z
resolved_at: 2026-11-29T01:35:43.481309Z
---

## What to build
Add one short note to README.md saying that Orbit ships its own overlays for the mattpocock skills (multi-repo specs without kinetic), with a link to Orbit's docs/guides/overlays.md. Kinetic stays independent; do not describe how the overlays work beyond that link.

## Acceptance criteria
- [ ] One short README note with the link
- [ ] No other files changed