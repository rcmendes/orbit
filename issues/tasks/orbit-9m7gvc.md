---
title: Do not call the ticket store while holding the state lock in record_verify
status: done
key: ORBIT-141
resolution: completed
type: sub-task
priority: low
parent: orbit-zd1krr
repository: orbit
reporter: rodrigomendes
source_key: kinetic:fu-verify-lock
created_at: 2026-11-18T15:55:39.725746Z
updated_at: 2026-11-18T16:54:14.451199Z
---

Found in the review of integration/orbit-zd1krr (kinetic#17).

Problem: state.record_verify calls the ticket store inside _mutate, so an Orbit subprocess (with LOCKED retries up to about 1.4 s) runs while the run's state lock is held. Hooks and commands that need the state wait on it.

Goal: update state.json under the lock, then call the store after releasing it, keeping a failed store call recoverable (the verify record stays, the store write is retried or reported).

Acceptance criteria:
- [ ] the store is called after the state lock is released
- [ ] a store failure leaves the verify record in state.json and surfaces a clear error
- [ ] a retry of record-verify writes the store evidence without duplicating it
- [ ] local store behavior unchanged