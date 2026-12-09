---
title: 'fix(init): interactive ''visible folder'' option fails with INVALID_ARGUMENT'
status: in_progress
key: ORBIT-201
type: bug
priority: high
labels:
- bug
- ready-for-agent
repository: orbit
assignee:
  name: devin
  kind: agent
lease:
  claimed_at: 2026-12-09T18:59:31.012303Z
  lease_until: 2026-12-09T19:29:31.012303Z
reporter: rodrigomendes
created_at: 2026-12-09T18:56:48.326559Z
updated_at: 2026-12-09T18:59:31.012303Z
---

## Summary

`orbit init` interactive prompt, option 2 ("visible folder inside the repository"), always fails on orbit 0.13.1 — even at a git repo root on a fresh `git init`.

## Reproduction

```bash
mkdir /tmp/repro && cd /tmp/repro
git init && git commit --allow-empty -m init
orbit init
# Board layout:
#   1. hidden .orbit/board (default)
#   2. visible folder inside the repository
# Choose 1 or 2 [Enter = 1 hidden]
> 2
# Visible Board folder name [issues]:
> issues
# error [INVALID_ARGUMENT]: --visible cannot anchor a Board inside an Orbit folder; pass a directory or omit --visible
```

Nothing is created; exit code 1.

## Expected

Choosing option 2 and accepting the default `issues` name creates `<repo>/issues` as the visible Board folder — same result as the non-interactive path.

## Actual

`INVALID_ARGUMENT: --visible cannot anchor a Board inside an Orbit folder`. The interactive path appears to resolve the anchor as if the target were inside `.orbit`, while the flag path works.

## Workaround (verified)

Non-interactive flags work correctly on the same repo:

```bash
orbit init --visible        # creates ./issues
orbit init --visible=tasks  # custom name
orbit init issues --visible # explicit dir + flag
```

So the bug is specific to the interactive init flow — it likely constructs the equivalent of `orbit init .orbit/<name> --visible` or mis-resolves the anchor directory before applying `--visible`.

## Environment

- orbit 0.13.1 (`~/.cargo/bin/orbit`)
- macOS (Darwin 27.2.0), fresh `git init` repo, run from repo root in a PTY