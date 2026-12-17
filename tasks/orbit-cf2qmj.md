---
title: Improve landing page product previews and image accessibility
status: in_progress
key: ORBIT-243
type: task
priority: medium
checkpoint:
  by: codex-landing
  at: 2026-12-17T20:16:42.649285Z
  progress: Implemented all7 landing-page review fixes and version0.21.2; publication/browser checks pass @de688ac
  next: Finish full-suite verification and independent review, push branch, open PR.
repository: orbit
assignee:
  name: codex-landing
  kind: agent
lease:
  claimed_at: 2026-12-17T20:07:04.775704Z
  lease_until: 2026-12-17T20:44:59.922128Z
reporter: rodrigomendes
source_key: landing-preview-ux-review
created_at: 2026-12-17T20:06:56.854302Z
updated_at: 2026-12-17T20:16:42.649285Z
---

Implement all seven approved UI/UX review findings: readable feature crops; equal Columns and Queue prominence; repaired hover animation with explicit play/pause/replay and reduced-motion static poster; accessible image enlargement with Close/Escape/focus restoration and fallback image links; consistent user-selected Light/Dark previews; outcome-led captions; compact hero and earlier product evidence with tighter install spacing. Preserve palette, typography, dimensions, lazy loading, publication boundary and install behavior. Verify desktop/mobile, keyboard and image payloads; update README and docs.