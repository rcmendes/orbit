---
title: Profile framework and workflow templates
status: done
type: task
priority: 1
depends_on:
- orbit-t2c704.e5pyzj
- orbit-t2c704.9pjabn
parent: orbit-t2c704
verification: cargo test
repo: orbit
source_key: platform:profiles
created_at: 2026-11-16T14:58:25.649014Z
updated_at: 2026-11-16T20:52:34.448032Z
---

Goal: Profile TOML format (requires, optional, vocabulary mapping, workflow template, hold/role names), orbit setup <plugin>, doctor validation, capability negotiation errors that say what is missing.

Acceptance criteria:
- [ ] profile applied idempotently
- [ ] doctor reports a profile whose requirements are unmet
- [ ] templates minimal, standard, agentic ship with Orbit