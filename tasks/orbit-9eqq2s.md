---
title: 'Overlay: answer-resume text must say --steal and checkpoint --clear-blocker'
status: in_progress
key: ORBIT-197
type: task
priority: low
repository: orbit
assignee:
  name: impl-ORBIT-197
  kind: agent
lease:
  claimed_at: 2026-11-29T13:12:48.116741Z
  lease_until: 2026-11-29T13:42:48.116741Z
reporter: rodrigomendes
created_at: 2026-11-29T12:56:12.427640Z
updated_at: 2026-11-29T13:12:48.116741Z
---

Found by the ORBIT-189 gap run (real agents, throwaway spec ORBIT-194).

In overlays/implement-spec/SKILL.md, the "Answer: resume from the recorded status" section:

- It says the next implementer resumes "exactly as in Takeover", but Takeover is written for stale leases. After `orbit answer` the old claim's lease is usually still live, so the resumer needs `orbit claim <id> --by <by> --worktree --base <integration-branch> --steal`. Say so.
- `orbit answer` does not clear the checkpoint blocker (`orbit show` still listed it). Tell the resumer to run `orbit checkpoint <id> --by <by> --clear-blocker`.
- Takeover text: a lapsed lease is still refused without `--steal` (`CLAIM_STALE`, verified on a scratch Board). State that `--steal` is always required for takeover, live or stale lease.

Acceptance: overlay (and the guide row if it repeats this) updated; overlay tests pass.