---
title: 'Overlay: hard-crash recovery (checkpoint sha, takeover verification, orchestrator resume) with a kill -9 test'
status: done
key: ORBIT-198
resolution: completed
type: task
priority: medium
links:
- type: blocks
  target: orbit-9eqq2s
repository: orbit
reporter: rodrigomendes
properties:
  evidence:
    items:
    - at: 2026-11-29T13:53:02.333937+00:00
      by: impl-ORBIT-198
      commands:
      - cargo test
      commit: 6277de9984078a9de816e4a2351f43c347d9da86
      exit_code: 0
      files:
      - overlays/implement-spec/SKILL.md
      - docs/guides/overlays.md
      - Cargo.toml
      - Cargo.lock
      kind: agent
  orbit:
    review:
      reviewed_at: 2026-11-29T14:05:05.737961+00:00
      reviewed_by: rev-ORBIT-198
      reviewed_kind: agent
      rounds: 1
      submitted_at: 2026-11-29T13:53:02.333937+00:00
      submitted_by: impl-ORBIT-198
      submitted_kind: agent
      verdict: approve
created_at: 2026-11-29T13:03:18.832163Z
updated_at: 2026-11-29T14:05:05.737961Z
resolved_at: 2026-11-29T14:05:05.737961Z
---

Follow-up to ORBIT-189. A hard kill is already safe on the Board side (the Board lock is an OS file lock released when the process dies, and writes are atomic via rename, ADR 0002). The gaps are in overlays/implement-spec/SKILL.md, which only covers a soft stop.

## Changes (overlay text; mirror in docs/guides/overlays.md only where it repeats them)

1. Checkpoint on every commit and record the sha: `orbit checkpoint <id> --by <by> --progress "... @<sha>"`, so a takeover can compare the worktree HEAD to the checkpoint.
2. Takeover verification step: before continuing, run `git status` and `git log` in the worktree. If the worktree is gone, `orbit claim <id> --by <by> --worktree --base <integration-branch> --steal` rebuilds it from the existing `ticket/<id>` branch. If it is dirty, keep the edits and say so in the checkpoint. State that takeover always needs `--steal`, live or lapsed lease (see ORBIT-197).
3. Orchestrator-resume section: a new orchestrator on an existing spec runs `orbit prime` and `orbit tree <spec>`; for each `in_review` ticket checks `git merge-base --is-ancestor ticket/<id> integration/<spec>` and, if already merged, only records the approve (repairs the merged-but-not-approved state); treats every stale `in_progress` claim as a takeover.
4. Faster detection: the orchestrator reads the stale claims from `orbit prime` after each merge and in each summary. No Orbit change.

## Not in scope
- Orbit-side watchdog or auto-release of claims (could double-assign work).
- Pushing WIP at checkpoints: opt-in per spec, outward-facing, separate decision.

## Test
Run it for real with `kill -9`: a script process claims a ticket on a scratch Board, makes one commit, writes an uncommitted file, records a checkpoint with the sha, then is SIGKILLed. A fresh agent follows the overlay takeover text. Check: no LOCKED error, the dirty file survives, the agent finishes from the checkpoint sha. Second case: kill a session between merge and approve, and verify the resume procedure approves without re-merging.

## Acceptance
- [ ] Overlay text covers items 1 to 4; overlay tests still pass
- [ ] kill -9 takeover case run and recorded on the ticket
- [ ] merged-but-not-approved resume case run and recorded
- [ ] Depends on ORBIT-197 for the --steal wording (do together or after)