---
title: Move docs/GLOSSARY.md to the repo root to match upstream domain-modeling
status: in_progress
key: ORBIT-167
type: task
priority: low
parent: orbit-fy5zkh
component: docs
verification: rg -n 'docs/GLOSSARY' returns nothing outside CHANGELOG/history
repository: orbit
assignee:
  name: devin
  kind: agent
lease:
  claimed_at: 2026-11-25T20:28:29.614496Z
  lease_until: 2026-11-25T20:58:29.614496Z
reporter: rodrigomendes
created_at: 2026-11-25T20:17:48.174230Z
updated_at: 2026-11-25T20:28:29.614496Z
---

## Problem

Since v1.3, upstream `domain-modeling` and `setup-matt-pocock-skills` expect `GLOSSARY.md` (and `GLOSSARY-MAP.md`) at the repo root, and create a root `GLOSSARY.md` lazily when none exists. Orbit keeps its glossary at `docs/GLOSSARY.md`, so a domain-modeling session can create a second glossary.

## Change

- `git mv docs/GLOSSARY.md GLOSSARY.md`.
- Update every link: `README.md` (status line, vocabulary section, docs table), `docs/adr/0022-*`, `docs/SPEC.md`, `docs/commands.md`, `docs/agents/domain.md`, and anything else `rg -n "docs/GLOSSARY"` finds.
- Rewrite `docs/agents/domain.md` to match upstream's template: root `GLOSSARY.md` / `GLOSSARY-MAP.md`, plus `docs/adr/`. Keep the Orbit-specific pointers to `docs/ARCHITECTURE.md` and `docs/agents/project-guidance.md`.
- Docs-only change. No code or generated templates reference the path (`rg GLOSSARY src` is empty).

## Acceptance criteria

- [ ] `GLOSSARY.md` exists at the root, and `docs/GLOSSARY.md` does not.
- [ ] No live doc links to `docs/GLOSSARY.md`. CHANGELOG history may keep it.
- [ ] `docs/agents/domain.md` names the root locations.
