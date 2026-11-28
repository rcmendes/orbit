---
title: Per-ticket submit evidence and automated review verdicts
status: in_progress
key: ORBIT-182
type: task
priority: medium
links:
- type: blocks
  target: orbit-spze6s
parent: orbit-sqhtmz
checkpoint:
  by: impl-182
  at: 2026-11-28T21:38:28.857814Z
  progress: overlay section + test written, fmt/clippy clean, full test run pending
  next: commit, report
repository: orbit
assignee:
  name: impl-182
  kind: agent
lease:
  claimed_at: 2026-11-28T21:32:47.440311Z
  lease_until: 2026-11-28T22:08:23.401797Z
reporter: rodrigomendes
source_key: mp-overlays:submit-review
created_at: 2026-11-28T21:20:35.779774Z
updated_at: 2026-11-28T21:38:28.857814Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

Implementer calls `orbit submit` with test command, exit code and commit as evidence. A reviewer step records `orbit review --verdict approve|request-changes`, replacing the single end-of-spec review only where Board policy allows (`distinct_from = ["author"]`). Must not add a human wait unless the Board asks for one.

Acceptance
- [ ] Evidence recorded for every ticket
- [ ] Request-changes returns the ticket to its author, bounded by max_attempts
- [ ] Stock final `code-review` still runs on the integration branch
- [ ] Works on a Board without the review workflow by skipping this step