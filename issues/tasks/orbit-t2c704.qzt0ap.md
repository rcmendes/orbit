---
title: Profile for mattpocock/skills
status: done
key: ORBIT-120
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-t2c704.ymn5ke
- type: blocks
  target: orbit-t2c704.9wkyhx
parent: orbit-t2c704
verification: cargo test
repository: orbit
source_key: platform:profile-matt
created_at: 2026-11-16T14:58:25.674932Z
updated_at: 2026-11-16T22:07:31.595043Z
---

Goal: Minimum profile: map needs-triage to status Triage, needs-info to Needs Info, ready-for-agent to Ready, ready-for-human to a human assignee kind, wontfix to resolution Won't Do, bug/enhancement to issue types bug/story; regenerate docs/agents/issue-tracker.md and triage-labels.md from the profile.

Acceptance criteria:
- [ ] orbit setup mattpocock applies the profile
- [ ] each of the five triage roles round-trips
- [ ] generated docs/agents files match the new vocabulary
- [ ] skills flow (triage to ready to claim to done) verified end to end