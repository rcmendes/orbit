---
title: Support rich Markdown in issue bodies and comments
status: done
key: ORBIT-224
resolution: completed
type: task
priority: medium
repository: orbit
reporter: rodrigomendes
created_at: 2026-12-11T12:20:00.224956Z
updated_at: 2026-12-11T13:21:08.977679Z
resolved_at: 2026-12-11T13:21:08.977679Z
---

Bedrock is moving its specs to a single file whose user stories use rich Markdown (highlighted actors and glossary terms, headings, lists, tables, task lists) so reviewers can read them easily. Orbit is one of the trackers bedrock publishes to, so it should keep and show that formatting.

## To investigate first
- How Orbit stores issue bodies and comments today, and whether any Markdown is altered or stripped on write.
- How `orbit show`, `orbit comment list` and any other view render Markdown now (raw text, partial, none).

## Scope
- Preserve Markdown in issue bodies and comments through create, update and export.
- Render common Markdown readably where Orbit displays an issue: headings, bold and italic, inline code, lists, task lists, tables, links.
- Keep the JSON output unchanged: the raw Markdown stays in the body field.

## Acceptance criteria
- [ ] A body with headings, bold, lists, a table and task-list items round-trips unchanged
- [ ] The human-readable view renders those elements readably
- [ ] `--json` output still returns the raw Markdown
- [ ] README or docs mention the Markdown support