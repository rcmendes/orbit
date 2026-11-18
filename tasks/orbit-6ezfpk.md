---
title: Install the Orbit profile only when Orbit is in use
status: in_progress
key: ORBIT-140
type: sub-task
priority: low
parent: orbit-zd1krr
repository: orbit
assignee:
  name: codex-installer-followup
  kind: agent
lease:
  claimed_at: 2026-11-18T16:46:56.446655Z
  lease_until: 2026-11-18T17:16:56.446655Z
reporter: rodrigomendes
source_key: kinetic:fu-installer-profile
created_at: 2026-11-18T15:55:39.697183Z
updated_at: 2026-11-18T16:46:56.446655Z
---

Found in the review of integration/orbit-zd1krr (kinetic#17).

Problem: `kinetic install` writes ~/.config/orbit/profiles/kinetic.toml for every user and harness, even with no Orbit installed. That puts an Orbit path and concept in the core installer, against the rule that only the Orbit store and trackers/orbit.md name Orbit.

Goal: install the profile only when `orbit` is on PATH (or the run's tracker is orbit), or move it to the Orbit store's own setup step.

Acceptance criteria:
- [ ] an install without Orbit writes no file under ~/.config/orbit
- [ ] an install with Orbit still registers the profile and records it in the manifest
- [ ] only the Orbit store or its doctor row names Orbit setup
- [ ] existing install tests pass