---
title: Ticket store capabilities() and has() on the interface
status: in_progress
key: ORBIT-136
type: sub-task
priority: high
parent: orbit-zd1krr
repository: orbit
assignee:
  name: claude-capabilities
  kind: agent
lease:
  claimed_at: 2026-11-18T14:12:23.173386Z
  lease_until: 2026-11-18T14:42:23.173386Z
reporter: rodrigomendes
source_key: kinetic:cap-interface
created_at: 2026-11-18T13:04:38.400309Z
updated_at: 2026-11-18T14:18:12.990445Z
---

Goal: Add `capabilities() -> frozenset[str]` to the kinetic `TicketStore` Protocol and a `has(store, cap)` helper. The local store returns an empty set. Kinetic asks the store, never names it.

Starts after integration/orbit-zd1krr merges to main (same files). Reconciled with that branch: its fixed methods `record_verify`, `submit_review` and `record_review` become the `review-states` capability group, with the same signatures, called only when `has(store, "review-states")`. The Orbit store declares `review-states`, `idempotent-write`, `query` and `handshake` (negotiate() already exists).

Spec: docs/specs/kinetic-ticket-store-capabilities-design.md (Interface, Status update).

Acceptance criteria:
- [ ] `capabilities()` on the Protocol; local store returns frozenset()
- [ ] `ticket_store.has(store, cap)` used at every call site, including the three review methods
- [ ] Orbit store declares the capabilities it implements
- [ ] tests prove local and `other` paths behave exactly as before
- [ ] only the Orbit store names Orbit concepts
