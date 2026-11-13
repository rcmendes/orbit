# Comments: orbit-4anyra

<!-- orbit:comment {"author":"devin","created_at":"2026-11-13T21:16:28.677524Z"} -->
Merged via PR #24. Fixed: adapter client resolved at construction (client_from_env only at edges), is_throttled predicate for batch failures, label probe gated on auto_push, ConnectedProjectsFailed finding replaces silent swallow, at_root_verdict consumed at discovery-holding call sites, index+ref pairs bundled, stale comment + --repo docs. Intentionally unchanged: implicit_projects trait removal, rkkh93 optional items, teramigo 60s timing (needs real board), FindingKind per-projection matches. Review's stale doctor --fix doc claims were false positives (fix() still re-attaches orphans). Docs: commands.md --repo example added; no other behavior doc changes needed.
<!-- /orbit:comment -->
