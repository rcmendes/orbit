---
title: 'Orbit overlays for mattpocock-skills: runtime features and multi-repo'
status: done
key: ORBIT-176
resolution: completed
type: epic
priority: medium
repository: orbit
reporter: rodrigomendes
source_key: mp-overlays:epic
created_at: 2026-11-28T21:20:35.672314Z
updated_at: 2026-11-29T13:12:40.261478Z
resolved_at: 2026-11-29T13:12:40.261478Z
---

Goal: use Orbit features the stock mattpocock-skills do not (leases, checkpoints, submit/review evidence, ask/answer, atomic batch, digest, typed links) and support specs that span several repositories, while keeping mattpocock-skills unmodified.

Design rules
- Overlays are Orbit-shipped skills with their own namespace; each reads the stock SKILL.md and lists only the steps it replaces.
- An overlay that replaces more than a few steps becomes a standalone skill instead.
- Single-repo, small specs route to the stock skill unchanged.
- Subagent communication stays pointer-only: pass the Orbit ticket id, nothing more.
- Does not depend on the kinetic plugin; kinetic stays optional.

Validated baseline: Layer 1 (profile, tracker docs, triage mapping, `claim --base`) is done; see ORBIT-164.