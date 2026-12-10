---
title: 'Board view: group a Parent and its same-lane sub-issues into a Deck'
status: in_progress
key: ORBIT-212
type: story
priority: medium
labels:
- enhancement
component: board
repository: orbit
assignee:
  name: claude
  kind: agent
lease:
  claimed_at: 2026-12-10T19:34:40.305344Z
  lease_until: 2026-12-10T20:04:40.305344Z
reporter: rodrigomendes
source_key: grill:2026-12-10:decks
created_at: 2026-12-10T19:31:58.130214Z
updated_at: 2026-12-10T19:34:40.305344Z
---

Spec: ADR 0023 amendment (2026-12-10) "Decks, and the run folder in the title and header", and **Deck** in GLOSSARY.md. Client-only change in src/board_view/assets/app.js and app.css.

- Global header switch "Group into decks" beside the layout switch; off by default; persisted in `localStorage` `orbit.decks`; Columns only, disabled in Queue.
- Any Parent Issue forms a Deck. The top card is the top-most Parent in the lane; members are descendants reached through an unbroken same-lane chain of Parents. Broken chains and sub-issues whose Parent is in another lane stay loose.
- Built from visible cards: filters and the Closed window apply first; a hidden Parent means loose sub-issues; a Deck holding a text-search match opens on its own.
- Parent card on top with offset edges and a "+N" count of the cards it holds; the rollup is unchanged. The Deck takes the Parent's priority slot.
- Click on the pile or count spreads it in place, cards in tree order indented by depth; click the Parent to close. Title click still opens the drawer. Spread state not saved.
- A closed Deck shows the Needs a human band and the Stale marker when any hidden card has that state.
- Dragging or a keyboard move on a closed Deck moves only the Parent (drag image = top card). Spread cards move one by one. No bulk move.
- Accessible: focusable, announces its count, `aria-expanded`, Enter/Space spreads.

Acceptance: each bullet holds in the browser on a Board with an epic > story > sub-task family split across lanes, with the toggle on and off, in Columns and Queue.
