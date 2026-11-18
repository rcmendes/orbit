---
title: 'orbit migrate: current Board to the new model'
status: done
key: ORBIT-109
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.9pjabn
- type: blocks
  target: orbit-t2c704.dz42m6
- type: blocks
  target: orbit-t2c704.1dbg2d
- type: blocks
  target: orbit-t2c704.98dkv4
- type: blocks
  target: orbit-t2c704.qgtb5g
- type: blocks
  target: orbit-t2c704.cbb68p
parent: orbit-t2c704
verification: cargo test
repository: orbit
source_key: platform:migrate
created_at: 2026-11-16T14:58:25.384904Z
updated_at: 2026-11-16T20:09:27.247631Z
---

Goal: One-shot converter for existing Boards (this repository's included): tasks to issues, status to workflow, depends_on to links, annotations to properties, IDs to keys.

Acceptance criteria:
- [ ] dry-run preview then --apply
- [ ] this repository's Board migrates with no data loss
- [ ] results verified by doctor