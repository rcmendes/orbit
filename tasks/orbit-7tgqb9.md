---
title: Fix implement-spec overlay text found by the ORBIT-189 run
status: in_progress
key: ORBIT-193
type: task
priority: medium
checkpoint:
  by: impl-ORBIT-193
  at: 2026-11-29T02:24:39.609802Z
  progress: six text fixes done, tests green
  next: submit
repository: orbit
assignee:
  name: impl-ORBIT-193
  kind: agent
reporter: rodrigomendes
properties:
  evidence:
    items:
    - at: 2026-11-29T02:24:39.748093+00:00
      by: impl-ORBIT-193
      commands:
      - cargo test
      commit: c3882b6ae89dc7c6ff0ee58295d7e991bba3e105
      exit_code: 0
      files:
      - overlays/implement-spec/SKILL.md
      - docs/guides/overlays.md
      kind: agent
  orbit:
    review:
      reason: 'Code review (Standards + Spec) found inconsistencies left in the overlay: (1) the spec is written <spec> in orbit ready/tree/show and <spec-id> in the branch name, and <ticket key> vs <key> both mean the ORBIT-n key: pick one spelling each and use it everywhere in overlays/implement-spec/SKILL.md and docs/guides/overlays.md. (2) The orphan clause ''orchestrator runs orbit batch for any bulk change'' sits in multi-repo step 1: move it to where publishing is described (or the Ids/roles paragraph) or drop it. (3) Docs-only step says checkpoint after each logical edit while step 3 still says after each tdd cycle: cross-reference so they do not conflict. (4) The integration-branch rule ''orchestrator creates it before any claim'' is stated three times: keep one canonical statement and point to it. (5) The guide''s id/key note covers only the implement-spec row; other rows use <spec-id>/<id> (status-retro, artifact-links): add the same one-line note or point to it. (6) Do not hard-code the allowed_transitions literal list; say to re-read allowed_transitions after claiming. (7) Re-run cargo test to completion WITHOUT piping through grep and submit with the real exit code.'
      reviewed_at: 2026-11-29T02:25:36.838432+00:00
      reviewed_by: rev-ORBIT-193
      reviewed_kind: agent
      rounds: 1
      submitted_at: 2026-11-29T02:24:39.748093+00:00
      submitted_by: impl-ORBIT-193
      submitted_kind: agent
      verdict: request-changes
created_at: 2026-11-29T02:17:39.660908Z
updated_at: 2026-11-29T02:25:36.838432Z
---

Found while running the overlays on a real two-repo spec (ORBIT-190). Fix in overlays/implement-spec/SKILL.md (and the guide where it repeats it):

- `<spec-id>` and `<id>` are used without saying they mean the internal Issue id (`orbit show --json` `id`, e.g. orbit-23q4ea), not the `ORBIT-n` key. Branches, `.worktrees/<id>` and CLI arguments need the id; `impl-<key>` / `rev-<key>` names use the key. State this once, up front.
- Multi-repo step 1 says `integration/<spec-slug>`, step 4 says `integration/<spec-id>`. Use one name.
- Say who runs `orbit batch` (the orchestrator) and who creates the per-repo integration branches (the orchestrator, before any claim); implementers may assume they exist.
- Docs-only tickets: say what to do with the `tdd` step and what `orbit submit --command` should be when there is no test command.
- `submit` availability: say to check `allowed_transitions` after claiming (it was `claim, defer, done, cancel` before the claim).
- Reviewer verdict: the reviewer reports `pass: <id>` and the orchestrator records approve after the merge; confirm the text matches what actually happened in the run (the run followed this).

Acceptance: overlay and guide updated, overlay tests still pass.