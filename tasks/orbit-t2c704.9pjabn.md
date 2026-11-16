---
title: 'Declarative workflow: statuses, categories, transitions, resolution'
status: in_progress
type: task
priority: 1
depends_on:
- orbit-t2c704.v6cyff
parent: orbit-t2c704
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-16T16:28:27.303411Z
lease_until: 2026-11-16T17:52:18.525096Z
source_key: platform:workflow
created_at: 2026-11-16T14:58:25.232938Z
updated_at: 2026-11-16T17:22:18.525096Z
---

Goal: Replace the hard-coded state machine in transition.rs with a Board-defined workflow: statuses with a category (todo, active, done, canceled), named transitions, resolution on closing, allowed_transitions in output.

Acceptance criteria:
- [ ] workflow loaded from Board config with templates minimal, standard, agentic
- [ ] ready = status Ready and not blocked by links
- [ ] done/cancel are transitions carrying a resolution
- [ ] show lists allowed_transitions
- [ ] invalid transition errors name the valid ones