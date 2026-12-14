---
title: Version sources and skew detection
status: done
key: ORBIT-157
resolution: completed
type: sub-task
priority: high
parent: orbit-30pqbg
repository: orbit
reporter: rodrigomendes
source_key: kinetic:h2:versions
created_at: 2026-11-19T12:28:55.911281Z
updated_at: 2026-11-19T15:18:48.671844Z
---

Goal: a module reads the plugin version, the checkout version and the latest release (gh release view), caches the release answer for 24 hours, and stays silent on a failed lookup. doctor gains version-skew and update-available rows.

Acceptance criteria:
- [ ] the three versions are read and compared
- [ ] cache with expiry in ~/.config/kinetic/update-check.json
- [ ] offline and gh-missing cases do not fail or block
- [ ] doctor rows with a one-line fix