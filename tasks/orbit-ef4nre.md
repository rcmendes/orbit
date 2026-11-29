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
reporter: rodrigomendes
source_key: e2e189:orbit
properties:
  evidence:
    items:
    - at: 2026-11-29T01:34:23.805697+00:00
      by: impl-ORBIT-191
      commands:
      - git diff --stat integration/orbit-23q4ea (docs-only, no tests)
      commit: a82702fadb7106bc7804660c04c80b4514caa524
      exit_code: 0
      files:
      - docs/guides/overlays.md
      kind: agent
  orbit:
    review:
      reason: 'The example mixes keys and ids: ticket branches and worktrees use the internal id (ticket/orbit-ef4nre), and the integration branch was created as integration/orbit-23q4ea, not from the key. Rewrite the example with internal ids throughout (e.g. integration/orbit-23q4ea, ticket/orbit-ef4nre, impl-<key> stays a name) and say once that <spec-id> and <id> mean the Issue id from orbit show --json, not the ORBIT-n key.'
      reviewed_at: 2026-11-29T01:34:43.444140+00:00
      reviewed_by: rev-ORBIT-191
      reviewed_kind: agent
      rounds: 1
      submitted_at: 2026-11-29T01:34:23.805697+00:00
      submitted_by: impl-ORBIT-191
      submitted_kind: agent
      verdict: request-changes
created_at: 2026-11-29T01:33:55.913660Z
updated_at: 2026-11-29T01:34:43.444140Z
---

## What to build
Add a short "Worked example: a two-repository spec" section to docs/guides/overlays.md showing the real command sequence: orbit batch publish with per-ticket repository, integration/<spec-id> in each repo, claim --worktree --base, ask/answer, submit, merge then approve, one draft PR per repo.

## Acceptance criteria
- [ ] Section added to docs/guides/overlays.md, commands match the overlay text
- [ ] States that approve is recorded after the merge
- [ ] No claims about kinetic internals