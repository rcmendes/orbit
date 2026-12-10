---
title: 'Board view: show the run folder in the tab title and header'
status: in_progress
key: ORBIT-213
type: story
priority: medium
labels:
- enhancement
checkpoint:
  by: claude
  at: 2026-12-10T19:47:10.894631Z
  progress: Implemented and committed on ticket/orbit-jywwvf; tests, clippy, and browser checks (subfolder, worktree) pass
  next: Open PR, then done after merge
component: board
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-12-10T19:39:27.386242Z
  lease_until: 2026-12-10T20:09:27.386242Z
reporter: rodrigomendes
source_key: grill:2026-12-10:run-folder
created_at: 2026-12-10T19:31:58.296558Z
updated_at: 2026-12-10T19:47:10.894631Z
---

Spec: ADR 0023 amendment (2026-12-10) "Decks, and the run folder in the title and header", Run folder part.

- Run folder = root of the Repository or worktree `orbit board view` runs in, or `--dir` when given; outside any Repository, the current folder.
- The server computes it once at start and sends the name and absolute path in the snapshot response (like `closed_window`). The page stays static, so the CSP is unchanged.
- Tab title: `<run folder name> · Orbit`.
- Header `<h1>`: the run folder name; below it a smaller monospace line with the absolute path as `pwd` prints it, no `~` shortening; long paths cut from the left (`…/lab/orbit`) with the full path on hover.

Acceptance: a test covers run-folder resolution (repo subfolder → repo root, worktree → worktree root, `--dir`, outside a repo → cwd); title and header checked in the browser from a subfolder and from a worktree.
