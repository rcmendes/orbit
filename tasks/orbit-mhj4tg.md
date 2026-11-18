---
title: 'external-ref capability: refs on tickets and the spec'
status: in_progress
key: ORBIT-149
type: sub-task
priority: low
links:
- type: blocks
  target: orbit-7569bx
parent: orbit-4mrqnt
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-11-18T22:29:40.304542Z
  lease_until: 2026-11-18T22:59:40.304542Z
reporter: rodrigomendes
source_key: kinetic:r2:refs
created_at: 2026-11-18T19:06:19.362732Z
updated_at: 2026-11-18T22:29:40.417772Z
---

Goal: Tickets and the spec carry refs [{system, id, url}]. Orbit maps them to external_id and external links, with the run id as the spec's stable identity; local stores them on the ticket.

Acceptance criteria:
- [ ] a duplicate spec for the same run id is detected on Orbit
- [ ] refs survive publish and read on both stores