---
title: Compact output, --fields, TTY-aware JSON default and schema command
status: in_progress
type: task
priority: 2
parent: orbit-2tvrn2
verification: cargo test; orbit list | jq .
claimed_by: codex-agent-opt-output
claimed_at: 2026-11-15T13:54:49.114853Z
lease_until: 2026-11-15T14:37:59.193291Z
source_key: agent-opt:compact-output
created_at: 2026-11-15T13:28:19.119169Z
updated_at: 2026-11-15T14:07:59.193291Z
---

Goal: agents pay only for the fields they use and can validate what they parse.

Scope: `--fields a,b` on list/ready/show; default to JSON envelope when stdout is not a TTY; `orbit schema [command]` prints the JSON schema of each command's data.

Acceptance criteria:
- [ ] --fields limits data keys and rejects unknown names with INVALID_ARGUMENT
- [ ] piped output is JSON without --json; TTY output is unchanged
- [ ] orbit schema ready prints a valid JSON schema matching real output (tested)