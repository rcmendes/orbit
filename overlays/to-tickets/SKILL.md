---
name: orbit-to-tickets
description: "Orbit overlay for the stock to-tickets skill: publishes the approved breakdown as one atomic orbit batch with per-ticket repositories and cross-repo edges. Follow the stock SKILL.md except for the steps listed here."
---

<!-- BEGIN ORBIT INTEGRATION (managed by orbit setup) -->
# orbit-to-tickets (overlay)

Read the stock `to-tickets` SKILL.md and follow it unchanged, including the
quiz, except for the steps this overlay replaces. Never edit the stock skill.

## Replaced steps

Publishing the approved breakdown. Instead of creating tickets one by one:

1. Check `orbit capabilities --json` lists `batch`. If it does not, follow the
   stock publish step unchanged.
2. Write one `plan.json` (`{"operations": [...]}`) with, in order:
   - one `add` per ticket: `key` (stable Source Key, e.g. `<spec-key>:<slug>`),
     `title`, `body`, `repository` (the member Repository the ticket lands in),
     `parent` = the spec epic id;
   - one `depend` per blocking edge: `{"op":"depend","id":"key:<a>","on":"key:<b>"}`,
     including edges that cross repositories;
   - one `transition` per ticket: `{"op":"transition","id":"key:<a>","name":"ready-for-agent"}`.
3. Run `orbit batch --file plan.json --dry-run --json` and show the result to
   the user. Write nothing until the user approves it.
4. Run `orbit batch --file plan.json --json`. The batch is all-or-none and
   lands as one commit. After a crash, re-run the same file: Source Keys match
   the existing tickets, so the retry finishes the work without duplicates.
<!-- END ORBIT INTEGRATION -->
