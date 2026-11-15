---
title: 'One-call work packet: --context on ready --claim and claim'
status: in_progress
type: task
priority: 1
depends_on:
- orbit-2tvrn2.5yztht
parent: orbit-2tvrn2
verification: cargo test; compare packet against show + comment list + tree
claimed_by: codex-agent-opt-context
claimed_at: 2026-11-15T14:03:58.966109Z
lease_until: 2026-11-15T14:33:58.966109Z
source_key: agent-opt:work-packet
created_at: 2026-11-15T13:28:19.108252Z
updated_at: 2026-11-15T14:03:58.966109Z
---

Goal: claim and load context in a single round trip.

Scope: `--context` adds to the claim result the full task and brief, last checkpoint, recent comments, parent summary, dependency titles with their done-comments, and the worktree path. `--max-tokens N` truncates with explicit truncation markers.

Non-goals: changing default claim output.

Acceptance criteria:
- [ ] ready --claim --context --json returns the packet in data.context
- [ ] claim --context works for a specific id
- [ ] --max-tokens truncates oldest comments first and sets truncated: true
- [ ] default output is unchanged