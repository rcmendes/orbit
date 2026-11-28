---
name: orbit-status-retro
description: "Orbit overlay for the stock retro and wayfinder skills: read spec status from one orbit digest call and build the retro from orbit changes and history instead of reconstructing state. Follow the stock skill except for the steps listed here."
---

<!-- BEGIN ORBIT INTEGRATION (managed by orbit setup) -->
# orbit-status-retro (overlay)

Follow the stock `retro` and `wayfinder` skills unchanged, except for the steps
that read or rebuild Board state. Never edit the stock skills. The spec id comes
from the request.

## Spec status: one digest call

Replace any hand-built status read (listing children, counting by status,
checking blockers one by one) with a single call:

```
orbit digest <spec-id> --json
```

Use its subtree rollup (total, done, cancelled, blocked, open, per-status counts)
and the direct-children list with their blocked flags. Do not re-derive these
counts. Use `orbit tree <spec-id>` only when you need the dependency shape.

## Retro: changes and history, not reconstructed state

Replace "reconstruct what happened" steps with the Board's recorded events:

```
orbit changes --since <cursor> --json     # what moved since the last retro
orbit history <id> --json                 # one ticket's timeline: transitions, comments, checkpoints
```

- Keep the `cursor` from `orbit changes` and store it on the spec
  (`orbit comment add <spec-id> "retro cursor: <cursor>"`); start the next retro
  from it. Without a cursor, read `orbit history` for each ticket in the digest.
- Report from events: claims and releases, reopened tickets, blockers, review
  verdicts, and checkpoints. Do not infer them from the current status.
<!-- END ORBIT INTEGRATION -->
