---
title: Hooks and derived index (opt-in, only if measured)
status: in_progress
type: task
priority: 3
depends_on:
- orbit-t2c704.zc6pr7
parent: orbit-t2c704
checkpoint:
  by: devin
  at: 2026-11-17T13:41:04.401492Z
  progress: 'Done and committed (1636dd7): ADR 0022 hooks + derived index, gated by the required benchmark. tests/bench_scan.rs times the scan on synthetic 5k/10k-Task Boards — at 10k the plain `orbit list` crosses 1s (docs/benchmarks.md records all numbers), so the index was built. src/hooks.rs fires [[hooks]] shell commands detached after each write (ORBIT_EVENT_* env; can never block/fail a write); src/index.rs keeps a rebuildable parse cache under the Board cache dir, loaded through Graph::load_indexed on all read paths with length/mtime invalidation; `orbit index status|rebuild` + MCP tools; capabilities reports hooks/index. 857 tests pass; fmt and clippy clean; integration/orbit-platform merge is already up to date.'
verification: cargo test
repo: orbit
claimed_by: devin
claimed_at: 2026-11-17T13:08:03.895222Z
lease_until: 2026-11-17T14:11:04.304947Z
source_key: platform:hooks
created_at: 2026-11-16T14:58:25.624922Z
updated_at: 2026-11-17T13:41:04.401492Z
---

Goal: Local command hooks on events and a rebuildable search index, built only if a benchmark on a large Board shows the plain scan is too slow.

Acceptance criteria:
- [ ] benchmark documented before building
- [ ] index rebuilds from files and git
- [ ] hooks never block a write