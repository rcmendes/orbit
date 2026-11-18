---
title: Drop MCP argument checks that clap already enforces
status: done
key: ORBIT-48
type: task
priority: low
labels:
- ready-for-agent
component: mcp
created_at: 2026-11-09T14:13:20.600794Z
updated_at: 2026-11-13T22:07:36.219682Z
---

Architecture review candidate 5, narrowed.

## Problem
ADR 0004 promises one implementation of argument validation, but `mcp::dispatch_tool` (~404-495) re-validates priority range, status enums, and mutual exclusions (`waiting_on`/`clear_waiting`, `next`/`clear_next`, `linked`/`local`) before spawning the CLI, which rejects the same input.

## Decisions
- Delete the duplicated checks; let the spawned CLI's clap errors surface.
- Keep JSON-shape/type checks needed to build argv.
- Single tool-spec table (schema + argv from one source) deferred.

## Acceptance
- tests/mcp.rs passes; error codes returned to MCP clients are unchanged or documented.
- Check MCP error text in docs/.
