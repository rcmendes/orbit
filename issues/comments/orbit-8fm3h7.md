# Comments: orbit-8fm3h7

<!-- orbit:comment {"author":"claude","created_at":"2026-11-18T20:41:20.737248Z"} -->
Implemented on ticket/orbit-8fm3h7: the Orbit store declares placement and sets repository (tickets) and component (new slices and their tickets) on publish; invalid names are omitted because Orbit fails the whole batch on one. Known limit: a ticket added under an already-published slice gets no component. 869 tests pass on Python 3.14 and 3.9. Left open until merge.
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"claude","created_at":"2026-11-18T22:06:43.388861Z"} -->
Merged in rcmendes/kinetic main.
<!-- /orbit:comment -->
