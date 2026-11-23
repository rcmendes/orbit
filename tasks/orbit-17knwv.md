---
title: orbit init leaves a half-created Board after a failure, so the retry reports ALREADY_INITIALIZED
status: done
key: ORBIT-151
resolution: completed
type: bug
priority: high
labels:
- bug
repository: orbit
reporter: rodrigomendes
created_at: 2026-11-18T21:08:36.525860Z
updated_at: 2026-11-23T16:58:50.576388Z
---

Found while driving a kinetic mock project on Orbit 0.11.0.

Repro: in a folder with no git user.name/user.email (HOME with an empty gitconfig; GIT_AUTHOR_NAME/GIT_AUTHOR_EMAIL env vars do not count), run `orbit init . --agents none`. It fails with CONFIG_ERROR "git user.name and user.email must be configured before creating a Board", but leaves `.orbit/board/.git` and `.orbit/board/.init.lock` behind. After fixing the git identity, `orbit init .` fails with ALREADY_INITIALIZED, and `orbit capabilities` says BOARD_NOT_FOUND, so the folder is stuck until `.orbit` is deleted by hand.

Expected: the identity check runs before anything is written, or a failed init removes what it created, so the retry works. Related: the error hint for ALREADY_INITIALIZED says "Retry; if it persists run orbit doctor", but orbit doctor reports the folder healthy.

Acceptance criteria:
- [ ] a failed `orbit init` leaves no `.orbit/board` behind
- [ ] retrying after fixing the cause succeeds
- [ ] a test covers init without a git identity followed by a successful init
- [ ] consider honoring GIT_AUTHOR_NAME/GIT_AUTHOR_EMAIL as an identity source
