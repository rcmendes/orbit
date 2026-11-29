---
title: 'orbit: worked multi-repo example in the overlay guide'
status: in_progress
key: ORBIT-191
type: sub-task
priority: low
parent: orbit-23q4ea
checkpoint:
  by: impl-ORBIT-191
  at: 2026-11-29T01:34:20.577253Z
  progress: section added and committed
repository: orbit
assignee:
  name: impl-ORBIT-191
  kind: agent
lease:
  claimed_at: 2026-11-29T01:34:10.029506Z
  lease_until: 2026-11-29T02:04:12.924573Z
reporter: rodrigomendes
source_key: e2e189:orbit
created_at: 2026-11-29T01:33:55.913660Z
updated_at: 2026-11-29T01:34:20.577253Z
---

## What to build
Add a short "Worked example: a two-repository spec" section to docs/guides/overlays.md showing the real command sequence: orbit batch publish with per-ticket repository, integration/<spec-id> in each repo, claim --worktree --base, ask/answer, submit, merge then approve, one draft PR per repo.

## Acceptance criteria
- [ ] Section added to docs/guides/overlays.md, commands match the overlay text
- [ ] States that approve is recorded after the merge
- [ ] No claims about kinetic internals