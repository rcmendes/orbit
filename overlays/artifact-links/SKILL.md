---
name: orbit-artifact-links
description: "Orbit overlay for the stock domain-modeling, research, prototype and pr skills: record each ADR, research note, prototype, branch and PR on the Orbit Issue with typed links and properties. Follow the stock skill except for the steps listed here."
---

<!-- BEGIN ORBIT INTEGRATION (managed by orbit setup) -->
# orbit-artifact-links (overlay)

Follow the stock `domain-modeling`, `research`, `prototype` and `pr` skills
unchanged, except for one added step: after the skill produces an artifact, record
it on the Orbit Issue it serves so it shows in `orbit show` and `--json`. Never
edit the stock skills. The Issue id comes from the ticket or spec you were given.

## Artifact links: ADR, research, prototype

Run once per artifact, with the repository-relative path as the reference:

```
orbit link add <id> --type adr       --external adr:<path>       --url <path>
orbit link add <id> --type research  --external research:<path>  --url <path>
orbit link add <id> --type prototype --external prototype:<path> --url <path>
```

These are non-blocking custom link types; they never affect readiness. Re-running
`orbit link list <id>` first avoids duplicates. A spec (epic) gets the links for
spec-level ADRs and research; a ticket gets those it produced.

## Delivery property: branch and PR per repo ticket

When a ticket's branch is pushed or its PR opened, store both on that ticket, one
property per repository so repos never overwrite each other (`set` replaces the
owner's whole property):

```
orbit property set <id> delivery-<repo> --value '{"repo":"<repo>","branch":"ticket/<id>","pr_url":"<url or null>"}'
```

`<repo>` is the lowercase repository slug. Re-run it when the PR url becomes
known (draft PR on the integration branch: set the spec's property the same way,
with the integration branch name). Read back with
`orbit show <id> --json | jq '.data.properties'`.

Properties are informational: they never change readiness, claims or status.
<!-- END ORBIT INTEGRATION -->
