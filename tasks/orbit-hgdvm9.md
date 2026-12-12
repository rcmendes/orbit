---
title: Improve populated Board navigation and information hierarchy
status: in_progress
key: ORBIT-232
type: task
priority: high
labels:
- enhancement
checkpoint:
  by: codex-ui
  at: 2026-12-12T00:58:07.845593Z
  progress: Implemented all seven Board UX improvements, updated docs, passed cargo test (998 passed, 1 ignored) and ten browser scenarios. Verified real Bedrock/Teramigo at desktop and mobile in light/dark themes. Final focus preservation check and commit/PR remain.
repository: orbit
assignee:
  name: codex-ui
  kind: agent
lease:
  claimed_at: 2026-12-12T00:49:32.650387Z
  lease_until: 2026-12-12T01:19:32.650387Z
reporter: rodrigomendes
created_at: 2026-12-12T00:49:27.532098Z
updated_at: 2026-12-12T00:58:07.845593Z
---

Implement the seven approved review findings: prioritize all attention items in Queue; navigate View completed to visible completed work; clarify eligible agent and human readiness versus lane totals; offer collapse empty lanes with counts and drop targets; collapse and progressively load Queue completed history; preserve assigned ownership on mobile; simplify toolbar and secondary metadata. Verify populated desktop and mobile boards, keyboard behavior and existing browser regressions. Update documentation.