---
title: Single command registry generating CLI, MCP, JSON Schema and docs
status: done
key: ORBIT-110
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.vm0tp3
parent: orbit-t2c704
verification: cargo test
repository: orbit
source_key: platform:registry
created_at: 2026-11-16T14:58:25.408707Z
updated_at: 2026-11-16T20:24:03.449970Z
---

Goal: Describe each command once (args, output schema, safety hints) and generate the clap surface, MCP tools with readOnly/idempotent/destructive annotations and structured output, JSON Schema and docs/commands.md.

Acceptance criteria:
- [ ] every public command has an MCP tool
- [ ] parity test fails the build when one is missing
- [ ] schema published by orbit schema