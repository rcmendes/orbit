---
title: Improve landing page product previews and image accessibility
status: done
key: ORBIT-243
resolution: completed
type: task
priority: medium
checkpoint:
  by: codex-landing
  at: 2026-12-17T20:16:42.649285Z
  progress: Implemented all7 landing-page review fixes and version0.21.2; publication/browser checks pass @de688ac
  next: Finish full-suite verification and independent review, push branch, open PR.
repository: orbit
reporter: rodrigomendes
source_key: landing-preview-ux-review
properties:
  evidence:
    items:
    - at: 2026-12-17T20:18:13.784953+00:00
      by: codex-landing
      commands:
      - cargo test --all
      - cargo clippy --all-targets -- -D warnings
      - python3 scripts/test_site.py
      - python3 scripts/test-version-bump.py
      commit: bd5d596
      exit_code: 0
      kind: agent
      note: All seven approved landing-page review findings implemented. Rust1002 passed,1ignored; site/version/browser checks pass, including actual media playback and no-JS fallback. Standards and Spec reviews have zero remaining findings. Preview http://127.0.0.1:62881/. Native Safari and screen-reader speech not checked.
  orbit:
    review:
      rounds: 1
      submitted_at: 2026-12-17T20:18:13.784953+00:00
      submitted_by: codex-landing
      submitted_kind: agent
created_at: 2026-12-17T20:06:56.854302Z
updated_at: 2026-12-17T20:41:36.907025Z
resolved_at: 2026-12-17T20:41:36.907025Z
---

Implement all seven approved UI/UX review findings: readable feature crops; equal Columns and Queue prominence; repaired hover animation with explicit play/pause/replay and reduced-motion static poster; accessible image enlargement with Close/Escape/focus restoration and fallback image links; consistent user-selected Light/Dark previews; outcome-led captions; compact hero and earlier product evidence with tighter install spacing. Preserve palette, typography, dimensions, lazy loading, publication boundary and install behavior. Verify desktop/mobile, keyboard and image payloads; update README and docs.