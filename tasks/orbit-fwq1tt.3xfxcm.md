---
title: orbit migrate and standalone Board folder layout
status: in_progress
type: task
priority: 1
parent: orbit-fwq1tt
claimed_by: devin
claimed_at: 2026-11-12T01:53:56.002248Z
lease_until: 2026-11-12T02:23:56.002248Z
created_at: 2026-11-12T01:48:52.766464Z
updated_at: 2026-11-12T01:53:56.002248Z
---

ADR 0019. Every Board folder is its own Git repository on branch orbit, under .orbit/board (or a visible named folder with a pointer in .orbit/), with .orbit/cache beside it. One command, orbit migrate (replaces doctor --migrate), previews by default and converts in one commit: legacy layouts and worktree-mode Boards to standalone Board folders; github: frontmatter to remote:; [github] to remote project entries; repo:* labels to the repo field; seed board.areas from Area values in use. Commands refuse to run on an unmigrated Board and point to orbit migrate. Orbit hides a Board folder inside a working tree only via .git/info/exclude, never .gitignore.
