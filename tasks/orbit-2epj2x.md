---
title: Add --sync auto|manual to orbit board host
status: done
key: ORBIT-241
resolution: completed
type: task
priority: medium
component: cli
repository: orbit
reporter: claude
created_at: 2026-12-17T16:16:59.535533Z
updated_at: 2026-12-17T16:39:32.214075Z
resolved_at: 2026-12-17T16:39:32.214075Z
---

## Problem

`board.host_sync = auto` can only be enabled by editing the Board's `config.toml` by hand. The `orbit board` help says it can be set "via init/setup later", but no command offers it. A hand edit also leaves `config.toml` uncommitted in the Board folder, so it must be committed and synced manually before other machines see it.

## Proposal

Add `--sync auto|manual` to `orbit board host`:

- `orbit board host --sync auto` sets `board.host_sync` through the normal config save path (one `orbit:` commit in the Board folder), then syncs when the mode is `auto`.
- `orbit board host <target> --sync auto` sets the host and the mode in one call.
- `orbit board host` with no arguments keeps reporting `host_sync` (already in its JSON output).
- `--sync auto` without a configured host is refused with a clear error.
- `orbit init --host <target> --sync auto` accepts the same flag.
- Update the `board` help text that promises "via init/setup later".

## Acceptance criteria

- `orbit board host --sync auto --json` sets the mode, commits it in the Board folder, and reports `"host_sync":"auto"`.
- `orbit board host --sync manual` turns it back off.
- `--sync auto` on a Board without a host fails with a non-retryable error and changes nothing.
- The MCP `board_host` tool exposes the same option.
- Help text no longer refers to a future init/setup option.
