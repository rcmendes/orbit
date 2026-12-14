---
title: 'orbit setup mattpocock: expose overlays to Claude Code via .claude/skills, and skip git-commit hint on non-git anchors'
status: done
key: ORBIT-200
resolution: completed
type: story
priority: medium
repository: orbit
reporter: rodrigomendes
created_at: 2026-12-02T20:37:41.175056Z
updated_at: 2026-12-03T18:34:11.397002Z
resolved_at: 2026-12-03T18:34:11.397002Z
---

## Problem

`orbit setup mattpocock` writes the `orbit-*` overlay skills only to `.agents/skills/<name>/SKILL.md` (src/overlay.rs:20). Claude Code reads project skills from `.claude/skills/`, so Claude users never see the overlays after setup. Found on a Board anchor (a plain, non-git folder holding several repos): overlays landed in `<anchor>/.agents/skills` and were invisible to Claude until symlinked by hand.

Setup also prints "commit the generated files so agent guidance stays in sync" even when the Board root is not a git repository, where that advice has no target.

## Wanted

- On `orbit setup mattpocock` (and the `orbit` skill via `orbit setup claude`), also expose each skill under `<root>/.claude/skills/<name>`: relative symlink to `../../.agents/skills/<name>`, with a copy fallback where symlinks fail. One source of truth.
- Idempotent; report `created` / `unchanged` lines like the other files; never overwrite a real directory the user wrote.
- Omit the commit hint when the root is not inside a git work tree.
- Update docs/guides/overlays.md ("Setup from scratch" step 4 file list) and cover the anchor case.

## Acceptance criteria

- Fresh Board anchor (no .git): after setup, `.claude/skills/orbit-*` resolve to the overlays.
- Re-running setup reports unchanged and leaves a hand-made `.claude/skills/<name>` directory alone.
- No commit hint on a non-git root; hint still shown inside a git repo.
- Test in tests/setup.rs covers both.
