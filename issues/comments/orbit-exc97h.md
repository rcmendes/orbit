# Comments: orbit-exc97h

<!-- orbit:comment {"author":"devin","created_at":"2026-11-23T17:57:03.975324Z"} -->
Committed as 2cae175 on ticket/orbit-exc97h (worktree .worktrees/orbit-exc97h). git log now carries --name-status -z --diff-merges=first-parent --root so per-commit diff/diff-tree processes are gone; all rev:path blobs the feed reads go through one git cat-file --batch (new git::cat_file_blobs, shared with read_tree_blobs), with a show_file fallback for newline-bearing paths. Review fixes folded in: --root guards log.showroot=false, read_tree_blobs errors on missing batch replies, empty rev can't resolve :path against the index. Added a feed test covering merge-commit replay. Full cargo test suite green; no user-visible change so no docs updates.
<!-- /orbit:comment -->
