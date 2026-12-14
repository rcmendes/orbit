---
title: 'One-call work packet: --context on ready --claim and claim'
status: cancelled
key: ORBIT-84
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-2tvrn2.5yztht
parent: orbit-2tvrn2
verification: cargo test; compare packet against show + comment list + tree
source_key: agent-opt:work-packet
created_at: 2026-11-15T13:28:19.108252Z
updated_at: 2026-11-16T16:28:43.022696Z
---

Goal: claim and load context in a single round trip.

Scope: `--context` adds to the claim result the full task and brief, last checkpoint, recent comments, parent summary, dependency titles with their done-comments, and the worktree path. `--max-tokens N` truncates with explicit truncation markers.

Non-goals: changing default claim output.

Acceptance criteria:
- [ ] ready --claim --context --json returns the packet in data.context
- [ ] claim --context works for a specific id
- [ ] --max-tokens truncates oldest comments first and sets truncated: true
- [ ] default output is unchanged