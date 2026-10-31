---
title: Add devin harness to orbit setup
status: in_progress
type: task
priority: 2
labels:
- repo:orbit
claimed_by: rodrigomendes
claimed_at: 2026-10-31T18:07:36.500921Z
lease_until: 2026-10-31T18:37:36.500921Z
created_at: 2026-10-31T18:03:20.260364Z
updated_at: 2026-10-31T18:07:36.500921Z
---

`orbit setup` only wires claude, cursor, codex, opencode and mattpocock. Devin CLI picks Orbit up only through compat layers (`.cursor/rules/orbit.mdc`, `.agents/skills`, `.mcp.json`), which can be dropped under token limits or missing in repos that only ran other clients.

Add a `devin` client to `orbit setup`/`orbit init --agents` that writes:

- `.devin/rules/orbit.md` (or an AGENTS.md managed block — AGENTS.md is always-on in Devin)
- `.devin/mcp_config.json` entry for `orbit mcp`
- `.devin/skills/orbit/SKILL.md` or reuse `.agents/skills/orbit`
- Optionally `.devin/hooks.v1.json` SessionStart hook running `orbit prime` and emitting `additionalContext` (verified working: a user-level equivalent already exists at `~/.config/devin/orbit-prime-hook.sh`)

Docs: Devin reads `AGENTS.md`, `.devin/rules/*.md`, `.devin/global_rules.md`, `.devin/mcp_config.json`, `.devin/skills/*/SKILL.md`, and hooks from `.devin/hooks.v1.json` / `config.json` `hooks` key.
