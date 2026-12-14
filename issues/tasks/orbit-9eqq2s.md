---
title: 'Overlay: answer-resume text must say --steal and checkpoint --clear-blocker'
status: done
key: ORBIT-197
resolution: completed
type: task
priority: low
repository: orbit
reporter: rodrigomendes
properties:
  evidence:
    items:
    - at: 2026-11-29T13:17:42.062600+00:00
      by: impl-ORBIT-197
      commands:
      - cargo test
      commit: ab6770bda967273d7e8cbd60fba6409ea79935cb
      exit_code: 0
      files:
      - overlays/implement-spec/SKILL.md
      kind: agent
  orbit:
    review:
      reviewed_at: 2026-11-29T13:20:03.926699+00:00
      reviewed_by: rev-ORBIT-197
      reviewed_kind: agent
      rounds: 1
      submitted_at: 2026-11-29T13:17:42.062600+00:00
      submitted_by: impl-ORBIT-197
      submitted_kind: agent
      verdict: approve
created_at: 2026-11-29T12:56:12.427640Z
updated_at: 2026-11-29T13:20:03.926699Z
resolved_at: 2026-11-29T13:20:03.926699Z
---

Found by the ORBIT-189 gap run (real agents, throwaway spec ORBIT-194).

In overlays/implement-spec/SKILL.md, the "Answer: resume from the recorded status" section:

- It says the next implementer resumes "exactly as in Takeover", but Takeover is written for stale leases. After `orbit answer` the old claim's lease is usually still live, so the resumer needs `orbit claim <id> --by <by> --worktree --base <integration-branch> --steal`. Say so.
- `orbit answer` does not clear the checkpoint blocker (`orbit show` still listed it). Tell the resumer to run `orbit checkpoint <id> --by <by> --clear-blocker`.
- Takeover text: a lapsed lease is still refused without `--steal` (`CLAIM_STALE`, verified on a scratch Board). State that `--steal` is always required for takeover, live or stale lease.

Acceptance: overlay (and the guide row if it repeats this) updated; overlay tests pass.