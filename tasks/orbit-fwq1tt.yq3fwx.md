---
title: Board with member Repositories and five-source discovery
status: in_progress
type: task
priority: 1
depends_on:
- orbit-fwq1tt.3xfxcm
parent: orbit-fwq1tt
claimed_by: devin
claimed_at: 2026-11-12T11:36:00.235502Z
lease_until: 2026-11-12T12:06:00.235502Z
created_at: 2026-11-12T01:48:52.872278Z
updated_at: 2026-11-12T11:36:00.235502Z
---

Remove the Workspace/repository Board distinction. A Board has 0..N member Repositories (children found by walking down from the Board's folder, or added explicitly). Add an optional Task repo field filled by orbit add from the current Repository; a worktree is identified as its main checkout's Repository. Discovery: --dir/ORBIT_DIR, link pointer, nearest .orbit walking up across Git boundaries, then walk up again from a worktree's main checkout, then none. Global Board is just a Board in ~ (drop --global). Replace orbit link/unlink and orbit workspace with orbit repo add|remove|list|refresh. orbit init on a parent folder detects child Boards, previews, and merges them (IDs kept, old slugs become accepted prefixes, repo set, children kept as backups); replaces workspace migrate.
