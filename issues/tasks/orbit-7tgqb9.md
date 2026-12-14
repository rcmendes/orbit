---
title: Fix implement-spec overlay text found by the ORBIT-189 run
status: done
key: ORBIT-193
resolution: completed
type: task
priority: medium
checkpoint:
  by: impl-ORBIT-193
  at: 2026-11-29T02:24:39.609802Z
  progress: six text fixes done, tests green
  next: submit
repository: orbit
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
    - at: 2026-11-29T02:28:24.381470+00:00
      by: impl-ORBIT-193
      commands:
      - cargo test
      commit: cd839ea58d1a755669ad8aaca215881d695c3b6a
      exit_code: 0
      files:
      - overlays/implement-spec/SKILL.md
      - docs/guides/overlays.md
      kind: agent
  orbit:
    review:
      reviewed_at: 2026-11-29T02:49:21.700699+00:00
      reviewed_by: rev-ORBIT-193
      reviewed_kind: agent
      rounds: 2
      submitted_at: 2026-11-29T02:28:24.381470+00:00
      submitted_by: impl-ORBIT-193
      submitted_kind: agent
      verdict: approve
created_at: 2026-11-29T02:17:39.660908Z
updated_at: 2026-11-29T02:49:21.700699Z
resolved_at: 2026-11-29T02:49:21.700699Z
---

Found while running the overlays on a real two-repo spec (ORBIT-190). Fix in overlays/implement-spec/SKILL.md (and the guide where it repeats it):

- `<spec-id>` and `<id>` are used without saying they mean the internal Issue id (`orbit show --json` `id`, e.g. orbit-23q4ea), not the `ORBIT-n` key. Branches, `.worktrees/<id>` and CLI arguments need the id; `impl-<key>` / `rev-<key>` names use the key. State this once, up front.
- Multi-repo step 1 says `integration/<spec-slug>`, step 4 says `integration/<spec-id>`. Use one name.
- Say who runs `orbit batch` (the orchestrator) and who creates the per-repo integration branches (the orchestrator, before any claim); implementers may assume they exist.
- Docs-only tickets: say what to do with the `tdd` step and what `orbit submit --command` should be when there is no test command.
- `submit` availability: say to check `allowed_transitions` after claiming (it was `claim, defer, done, cancel` before the claim).
- Reviewer verdict: the reviewer reports `pass: <id>` and the orchestrator records approve after the merge; confirm the text matches what actually happened in the run (the run followed this).

Acceptance: overlay and guide updated, overlay tests still pass.