---
title: Structured acceptance criteria and non-goals fields
status: done
key: ORBIT-83
type: sub-task
priority: high
parent: orbit-2tvrn2
verification: cargo test; orbit add with acceptance, then show --json
source_key: agent-opt:structured-contract
created_at: 2026-11-15T13:28:19.096952Z
updated_at: 2026-11-15T14:03:05.303841Z
---

Goal: the agent contract is parseable data, not a comment.

Scope: add `acceptance` (list of {id, text, check?}) and `non_goals` to the Task front matter, settable via add/update/batch and shown in `show --json` and export (bump schema_version). `done` accepts `--verified <ids>` and records them; `--run-verification` runs the task `verification` command when it is one.

Non-goals: writing briefs automatically.

Acceptance criteria:
- [ ] add/update/batch accept acceptance and non_goals with validation limits
- [ ] show --json and export expose them; schema_version bumped and documented
- [ ] done --verified records ids; unknown ids are rejected
- [ ] docs/agents/agent-brief.md updated to describe the fields