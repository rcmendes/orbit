# Comments: orbit-v5znbj

<!-- orbit:comment {"author":"devin","created_at":"2026-11-13T15:17:21.717819Z"} -->
Architecture review 2026-11-13: now depends on orbit-wc6fk4 (epic orbit-sv6jvt). Before replacing per-Task fetches with list_issues, compare the Linked Task count with the Remote Project total issue count; listing everything can cost more than N fetches.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"devin","created_at":"2026-11-13T17:40:42.843159Z"} -->
Batched GraphQL issue fetching: one gh api graphql per ~50 linked issues per repo, chunked; rate-limit/403 batch errors report unchecked Tasks per-ref with no REST process storm; partial GraphQL data preserved; REST fallback retained for non-throttle batch failures. orbit remote status --repo scopes to one repository. Single-Task sync unchanged. Docs updated in github-sync.md. Integration branch: integration/orbit-v5znbj (commits 7ff51f9, 2a9e850).
<!-- /orbit:comment -->
