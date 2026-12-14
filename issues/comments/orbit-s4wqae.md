# Comments: orbit-s4wqae

<!-- orbit:comment {"author":"claude","created_at":"2026-11-28T23:30:13.368008Z"} -->
Rehearsal on a scratch two-repo Board (anchor with repos api and web, standard workflow), driven by hand with the orbit commands the overlays prescribe. Not the real run: no agents, no real second repository.
Verified: batch publish with per-ticket repository and a cross-repo depend; orbit ready --parent <spec> --all excludes the blocked web ticket; claim --worktree --base integration/<spec> creates the worktree in each ticket's own repo; checkpoint, ask moves to needs_human and drops out of ready, answer resumes in_progress; submit lands in_review; request-changes returns to in_progress and claim --steal keeps the checkpoint.
Confirmed the review finding: approve closes the ticket (done/completed) and unblocks the dependent web ticket immediately, before any merge. The merged overlay now approves only after the merge.
Not verified: agent-driven run, per-repo draft PRs and cross-links, stock code-review per repo, mattpocock profile transition ready-for-agent in the batch, crash takeover by a real agent. ORBIT-189 stays open until a real cross-repo spec is run.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"claude","created_at":"2026-11-29T02:17:45.908840Z"} -->
Real run completed on spec ORBIT-190 across repos orbit and kinetic (a fresh clone joined as kinetic-e2e). Published with one orbit batch (repository per ticket, cross-repo depend). Frontier excluded the kinetic ticket until the orbit ticket was approved after its merge. Implementers followed overlays/implement-spec/SKILL.md as subagents: claim --worktree --base integration/orbit-23q4ea in each ticket's own repo, heartbeat, checkpoint, submit. One real request-changes round on ORBIT-191 (returned to its author, fixed, resubmitted, merged, then approved). One draft PR per repo, cross-linked: rcmendes/orbit#50 and rcmendes/kinetic#48.
Findings filed as ORBIT-193 (overlay text: key vs Issue id, spec-slug vs spec-id, orchestrator-only steps, docs-only tdd/submit guidance).
Not exercised in the real run: ask/answer and claim --steal takeover (only in the earlier scratch rehearsal), a crashed agent, and stock code-review per repo (skipped for a one-line docs change). Left open for the owner to close once those gaps are accepted.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"claude","created_at":"2026-11-29T12:56:12.562161Z"} -->
Gap run (throwaway spec ORBIT-194, local only, nothing pushed), real agents:
- ask/answer: ORBIT-195's agent filed orbit ask instead of guessing the file name; the ticket went to needs_human and left the ready queue; the user answered; a fresh agent resumed from the answer and checkpoint and submitted.
- crash + takeover: ORBIT-196's agent was stopped mid-work after committing step 1 and checkpointing; claim stayed live. A fresh agent given only the ticket id took over (claim --steal), left step 1 untouched, finished step 2 in its own commit, submitted. Verified in orbit history and the branch.
- lease: on a scratch Board with a 1-minute lease, a lapsed lease is still refused without --steal (CLAIM_STALE), as is a live one.
Findings: ORBIT-197 (answer-resume text needs --steal and checkpoint --clear-blocker; takeover always needs --steal).
Not covered: a hard machine crash (the agent was stopped, not killed with its host), and stock code-review per repo. Recommend closing ORBIT-189.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"claude","created_at":"2026-11-29T13:12:34.054963Z"} -->
Closed with the hard-crash gap accepted and tracked in ORBIT-198. Real runs: rcmendes/orbit#50 and rcmendes/kinetic#48 (two-repo spec); ask/answer, stopped-agent takeover and lease behavior on throwaway spec ORBIT-194. Findings: ORBIT-193 (done), ORBIT-197, ORBIT-198.
<!-- /orbit:comment -->
