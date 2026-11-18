---
title: Orbit remote-tracker port with GitHub as the first adapter
status: done
key: ORBIT-55
type: sub-task
priority: high
links:
- type: blocks
  target: orbit-fwq1tt.yq3fwx
parent: orbit-fwq1tt
created_at: 2026-11-12T01:48:53.196131Z
updated_at: 2026-11-12T13:48:54.447596Z
---

ADR 0018. Core owns the sync engine once: baselines, three-way conflict detection, previews, Auto-push, Remote Issue catalog. Adapter: fetch/create/update/list Remote Issues in Orbit field terms and declare Mapped fields. Provider-neutral link {tracker, project, id, url, baseline}; a Board may have several Remote Projects on different trackers; a Repository may name one Remote Project for new Tasks. Move GitHub-only concepts (Issue Fields, modes, orbit:in-progress, state_reason, Projects) into the adapter and docs/github-sync.md. Delete the github-provider Cargo feature and GITHUB_UNSUPPORTED.
