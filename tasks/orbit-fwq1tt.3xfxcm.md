---
title: orbit migrate and standalone Board folder layout
status: done
key: ORBIT-51
type: sub-task
priority: high
parent: orbit-fwq1tt
created_at: 2026-11-12T01:48:52.766464Z
updated_at: 2026-11-12T11:35:48.698269Z
---

ADR 0019. Every Board folder is its own Git repository on branch orbit, under .orbit/board (or a visible named folder with a pointer in .orbit/), with .orbit/cache beside it. One command, orbit migrate (replaces doctor --migrate), previews by default and converts in one commit: legacy layouts and worktree-mode Boards to standalone Board folders; github: frontmatter to remote:; [github] to remote project entries; repo:* labels to the repo field; seed board.areas from Area values in use. Commands refuse to run on an unmigrated Board and point to orbit migrate. Orbit hides a Board folder inside a working tree only via .git/info/exclude, never .gitignore.
