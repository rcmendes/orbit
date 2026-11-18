---
title: Ticket store capabilities() and has() on the interface
status: ready
key: ORBIT-136
type: sub-task
priority: high
parent: orbit-zd1krr
repository: orbit
reporter: rodrigomendes
source_key: kinetic:cap-interface
created_at: 2026-11-18T13:04:38.400309Z
updated_at: 2026-11-18T13:04:38.400309Z
---

Goal: Add `capabilities() -> frozenset[str]` to the kinetic `TicketStore` Protocol and a `has(store, cap)` helper. The local store returns an empty set. Kinetic asks the store, never names it.

Spec: docs/specs/kinetic-ticket-store-capabilities-design.md (Interface).

Acceptance criteria:
- [ ] `capabilities()` exists on the Protocol; local store returns frozenset()
- [ ] `ticket_store.has(store, cap)` used at every call site
- [ ] tests prove the local and `other` paths behave exactly as before
- [ ] only the Orbit store names Orbit concepts