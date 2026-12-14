---
title: Repo link pointing at a .orbit/board pointer file fails with LINK_NOT_FOUND
status: done
key: ORBIT-214
resolution: completed
type: bug
priority: high
links:
- type: relates-to
  target:
    system: github
    id: rcmendes/orbit/pull/68
    url: https://github.com/rcmendes/orbit/pull/68
repository: orbit
reporter: rodrigomendes
created_at: 2026-12-10T20:16:57.009587Z
updated_at: 2026-12-10T20:31:21.818206Z
resolved_at: 2026-12-10T20:29:24.562176Z
---

## Symptom

In a member repo of a shared Board (e.g. `teramigo/teramigo-hub`, `teramigo-api`), every command fails:

    error [LINK_NOT_FOUND]: the linked Board at <ws>/.orbit/board is missing; restore it or re-add the repository with `orbit repo add`

although the Board exists. `<ws>/.orbit/board` is a **pointer file** (contents: `<ws>/teramigo-hub/issues`), and `teramigo-hub/issues/config.toml` is present. Orbit 0.14.0.

## Root cause

The per-repo link file `$(git rev-parse --git-common-dir)/orbit/link` holds the path of the pointer file itself (`<ws>/.orbit/board`). Discovery (`resolve_from`, src/board.rs ~1762, also `conflicting_board_for` ~1353 and src/repository.rs:299) passes that to `classify_link_target` -> `Board::resolve_target` (src/board.rs:1097). `resolve_target` only handles:

- a Board folder (`is_board`: has `config.toml`),
- a folder named `.orbit`,
- a folder containing `.orbit` or `board/`.

A path that is a regular file named `board` inside `.orbit` (the pointer file) matches none, so it falls through to `link_not_found`. `resolve_orbit_dir` does read the pointer (`read_pointer_file`), but only when given the `.orbit` folder, never the pointer file path.

## Fix

In `resolve_target`, when `root` is a file named `board` whose parent is `.orbit`, resolve through `resolve_orbit_dir(parent)` (or `read_pointer_file`). Alternatively make whatever writes the link file (`orbit repo add` / link) store the resolved Board root or the `.orbit` folder, and migrate existing links.

## Acceptance

- With a link file naming `.orbit/board` (pointer file), `orbit list` in a member repo resolves the Board.
- A test covers a pointer-file link target.
- Decide whether `repo add`/link should keep writing the pointer-file path.

## Workaround

Rewrite the link to the `.orbit` folder or the Board folder, e.g. `echo <ws>/teramigo-hub/issues > $(git rev-parse --git-common-dir)/orbit/link` in each member repo (untested).