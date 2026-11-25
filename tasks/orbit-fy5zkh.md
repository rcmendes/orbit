---
title: Keep Orbit compatible with mattpocock/skills v1.3.2+
status: done
key: ORBIT-164
resolution: completed
type: epic
priority: medium
component: setup
repository: orbit
reporter: rodrigomendes
created_at: 2026-11-25T20:17:25.253905Z
updated_at: 2026-11-25T21:22:09.172877Z
---

## Context

Checked against mattpocock/skills HEAD `6f7f783` (v1.3.2 plus unreleased changes) and Orbit 0.12.1. Upstream supports only GitHub, GitLab and local markdown as first-class trackers (`.out-of-scope/mainstream-issue-trackers-only.md`). Every other tracker, Orbit included, goes through the setup skill's "Other" option, so compatibility depends on what `docs/agents/issue-tracker.md` says.

This repo's hand-written `docs/agents/` files work. A fresh repo set up with `orbit setup mattpocock` does not: the skills look up tracker sections by heading, and the generated file does not have them.

## Scope

1. The generator writes upstream's tracker-doc headings, and refuses to run when another profile already sets the Board's workflow. This also covers the column names in `triage-labels.md`.
2. `orbit claim --worktree --base <ref>`, so `implement-spec` implementers can start from the integration branch.
3. Move Orbit's glossary to the repo root, to match upstream's `domain-modeling`.

## Decisions

- No `[docs]` table in profiles for document locations. A profile applies to a whole Board but doc locations belong to one repository, and only this repo differs today. Revisit if several repos need different layouts.
- Kinetic is unaffected. It uses its own tracker doc and store, blocks the upstream skills, creates its own worktrees, and keeps its glossary in the run folder. No contract, capability or status changes.
