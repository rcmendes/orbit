# Comments: orbit-b9fx8t

<!-- orbit:comment {"author":"claude-capabilities","created_at":"2026-11-18T14:18:12.990445Z"} -->
Implemented on branch ticket/orbit-b9fx8t (kinetic): capabilities() on the protocol, ticket_store.has(store, cap) (rejects unknown names), review methods gated on review-states, local no-ops removed, Orbit store declares review-states. 795 tests pass on Python 3.9 and 3.14. Deviation from the task text: CAPABILITIES lists only capabilities that have a call site today (review-states). idempotent-write, query and handshake are not declared yet because kinetic does not branch on them; each is added with the change that uses it. Not pushed, no PR yet.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"claude-capabilities","created_at":"2026-11-18T15:23:39.557591Z"} -->
Merged in rcmendes/kinetic#18 (ab2376b).
<!-- /orbit:comment -->
