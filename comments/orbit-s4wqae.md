# Comments: orbit-s4wqae

<!-- orbit:comment {"author":"claude","created_at":"2026-11-28T23:30:13.368008Z"} -->
Rehearsal on a scratch two-repo Board (anchor with repos api and web, standard workflow), driven by hand with the orbit commands the overlays prescribe. Not the real run: no agents, no real second repository.
Verified: batch publish with per-ticket repository and a cross-repo depend; orbit ready --parent <spec> --all excludes the blocked web ticket; claim --worktree --base integration/<spec> creates the worktree in each ticket's own repo; checkpoint, ask moves to needs_human and drops out of ready, answer resumes in_progress; submit lands in_review; request-changes returns to in_progress and claim --steal keeps the checkpoint.
Confirmed the review finding: approve closes the ticket (done/completed) and unblocks the dependent web ticket immediately, before any merge. The merged overlay now approves only after the merge.
Not verified: agent-driven run, per-repo draft PRs and cross-links, stock code-review per repo, mattpocock profile transition ready-for-agent in the batch, crash takeover by a real agent. ORBIT-189 stays open until a real cross-repo spec is run.
<!-- /orbit:comment -->
