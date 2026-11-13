---
title: Deepen the Remote Tracker command modules
status: done
type: epic
priority: 2
depends_on:
- orbit-wc6fk4
- orbit-v5znbj
created_at: 2026-11-13T15:17:20.219995Z
updated_at: 2026-11-13T19:58:24.715392Z
---

Architecture review 2026-11-13, Remote track. Commands build the GitHub client up to 8 times, merge Remote Project lists 6 ways, check Remote Tracker health twice (`cmd_status` and `doctor_issues`), and Triage builds a live client just to read config-only Mapped fields.

Order: `orbit-wc6fk4` (client once at the command edge) -> `orbit-v5znbj` (one API call per Linked Task) -> SubTasks below. The epic depends on both existing tasks.

Constraint: ADR 0018's known limitation stays; setup and diagnostics remain GitHub-specific. Do not add a second tracker port.
