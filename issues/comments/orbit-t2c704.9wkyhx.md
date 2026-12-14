# Comments: orbit-t2c704.9wkyhx

<!-- orbit:comment {"author":"devin","created_at":"2026-11-16T16:28:38.295368Z"} -->
Mapping note (orbit-t2c704.b2se02): readiness lint from old epic orbit-2tvrn2.8hetkc ('Readiness lint and ready --require-brief') is superseded by this task — its AC 'readiness lint replaces the current ready brief check' covers the same ground. Old subtask cancelled; size field / prime flags fold into the policy engine and prime --max-tokens in b2rgvq.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"devin","created_at":"2026-11-16T21:48:44.848566Z"} -->
Policy engine merged into integration/orbit-platform. [policy] rules (require_fields/properties, wip_limit, max_attempts, distinct_from, post-functions) enforced in ops.rs for CLI+batch+MCP; readiness lint replaces ready-brief check; POLICY_VIOLATION actionable errors; profile-scoped rules. 41 suites green.
<!-- /orbit:comment -->
