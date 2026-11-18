---
title: 'Orbit platform: market-standard issue model, modules and profiles'
status: done
key: ORBIT-100
type: epic
priority: high
repository: orbit
source_key: platform:epic
created_at: 2026-11-16T14:58:25.147358Z
updated_at: 2026-11-17T15:10:06.619162Z
---

Rebuild Orbit's core on market-standard terminology (Issue, issue types, workflow with status categories, resolution, typed links, assignee/reporter, components, project keys) with no backward compatibility, keeping the layered architecture: frozen-contract kernel, opt-in modules, and declarative profiles that translate a plugin's vocabulary. Approved decisions: rename Task to Issue (supersedes ADR 0009); sequential keys ORB-N plus immutable internal id; ready is an explicit status plus derived non-blocked; optimistic concurrency on writes. Phases: 1 model, 2 contract, 3 policy/review, 4 feed/query, 5 opt-in scale, 6 profiles. Companion epic: kinetic refactor.