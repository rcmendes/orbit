---
title: Compact output, --fields, TTY-aware JSON default and schema command
status: cancelled
key: ORBIT-85
type: sub-task
priority: medium
parent: orbit-2tvrn2
verification: cargo test; orbit list | jq .
source_key: agent-opt:compact-output
created_at: 2026-11-15T13:28:19.119169Z
updated_at: 2026-11-16T16:28:42.813400Z
---

Goal: agents pay only for the fields they use and can validate what they parse.

Scope: `--fields a,b` on list/ready/show; default to JSON envelope when stdout is not a TTY; `orbit schema [command]` prints the JSON schema of each command's data.

Acceptance criteria:
- [ ] --fields limits data keys and rejects unknown names with INVALID_ARGUMENT
- [ ] piped output is JSON without --json; TTY output is unchanged
- [ ] orbit schema ready prints a valid JSON schema matching real output (tested)