---
title: Single command registry generating CLI, MCP, JSON Schema and docs
status: in_progress
type: task
priority: 1
depends_on:
- orbit-t2c704.vm0tp3
parent: orbit-t2c704
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-16T20:09:38.446747Z
lease_until: 2026-11-16T20:39:38.446747Z
source_key: platform:registry
created_at: 2026-11-16T14:58:25.408707Z
updated_at: 2026-11-16T20:09:38.446747Z
---

Goal: Describe each command once (args, output schema, safety hints) and generate the clap surface, MCP tools with readOnly/idempotent/destructive annotations and structured output, JSON Schema and docs/commands.md.

Acceptance criteria:
- [ ] every public command has an MCP tool
- [ ] parity test fails the build when one is missing
- [ ] schema published by orbit schema