---
title: Review, evidence and escalation
status: done
key: ORBIT-114
type: sub-task
priority: medium
links:
- type: blocks
  target: orbit-t2c704.9wkyhx
parent: orbit-t2c704
verification: cargo test
repository: orbit
source_key: platform:review
created_at: 2026-11-16T14:58:25.510134Z
updated_at: 2026-11-16T22:24:05.256522Z
---

Goal: Add In Review with submit and review commands, reviewer different from author, structured evidence (command, exit code, commit, files), attempts, and ask/needs_human escalation.

Acceptance criteria:
- [ ] submit records evidence
- [ ] review approve or request-changes with reason
- [ ] reviewer equals author is refused when policy is on
- [ ] attempt limit escalates to needs_human
- [ ] ask blocks an issue until answered