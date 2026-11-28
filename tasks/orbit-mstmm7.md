---
title: Conformance test for every documented upstream tracker operation
status: ready
key: ORBIT-179
type: task
priority: medium
links:
- type: blocks
  target: orbit-mf7e8x
parent: orbit-sqhtmz
repository: orbit
reporter: rodrigomendes
source_key: mp-overlays:conformance
created_at: 2026-11-28T21:20:35.729611Z
updated_at: 2026-11-28T21:20:35.914746Z
---

Context: Orbit already ships `orbit setup mattpocock` (profile, upstream-heading tracker docs, `claim --worktree --base`; ORBIT-6/164/165). This task adds an *overlay* beside mattpocock-skills; never edit the upstream skills. Overlays say "follow the stock skill, except these steps".

`tests/setup.rs` asserts upstream headings exist. Extend: for each operation the skills document (publish, fetch, sub-issue, blocking edge, frontier, claim, resolve, close, wayfinding map/child/claim/resolve), execute the Orbit mapping from the generated doc against a temp Board and assert it works. A new upstream operation must fail the test.

Acceptance
- [ ] One executed check per documented operation
- [ ] Failure message names the missing operation
- [ ] Runs in CI