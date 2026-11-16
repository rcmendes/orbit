---
title: 'orbit migrate: current Board to the new model'
status: todo
type: task
priority: 1
depends_on:
- orbit-t2c704.9pjabn
- orbit-t2c704.dz42m6
- orbit-t2c704.1dbg2d
- orbit-t2c704.98dkv4
- orbit-t2c704.qgtb5g
- orbit-t2c704.cbb68p
parent: orbit-t2c704
verification: cargo test
repo: orbit
source_key: platform:migrate
created_at: 2026-11-16T14:58:25.384904Z
updated_at: 2026-11-16T14:58:25.384904Z
---

Goal: One-shot converter for existing Boards (this repository's included): tasks to issues, status to workflow, depends_on to links, annotations to properties, IDs to keys.

Acceptance criteria:
- [ ] dry-run preview then --apply
- [ ] this repository's Board migrates with no data loss
- [ ] results verified by doctor