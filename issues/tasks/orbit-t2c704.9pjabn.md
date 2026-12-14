---
title: 'Declarative workflow: statuses, categories, transitions, resolution'
status: done
key: ORBIT-103
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.v6cyff
parent: orbit-t2c704
verification: cargo test
repository: orbit
source_key: platform:workflow
created_at: 2026-11-16T14:58:25.232938Z
updated_at: 2026-11-16T17:39:02.491517Z
---

Goal: Replace the hard-coded state machine in transition.rs with a Board-defined workflow: statuses with a category (todo, active, done, canceled), named transitions, resolution on closing, allowed_transitions in output.

Acceptance criteria:
- [ ] workflow loaded from Board config with templates minimal, standard, agentic
- [ ] ready = status Ready and not blocked by links
- [ ] done/cancel are transitions carrying a resolution
- [ ] show lists allowed_transitions
- [ ] invalid transition errors name the valid ones