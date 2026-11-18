---
title: kinetic status uses the store rollup
status: ready
key: ORBIT-148
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-hshyvj
parent: orbit-4mrqnt
repository: orbit
reporter: rodrigomendes
source_key: kinetic:r2:rollup
created_at: 2026-11-18T19:06:19.340234Z
updated_at: 2026-11-18T19:06:19.407530Z
---

Goal: kinetic status reads done, blocked and open counts from store.rollup (Orbit digest) instead of reading every ticket; local computes the same from state.json.

Acceptance criteria:
- [ ] one store call for the counts on a store that declares query
- [ ] identical output on local before and after