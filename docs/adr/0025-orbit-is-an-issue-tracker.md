---
status: accepted
---

# ADR 0025: Orbit is an issue tracker; agent workflow lives in the tools that use it

Orbit shipped overlays (skills installed beside the stock mattpocock skills) and
a built-in `mattpocock` Profile. Both made Orbit know about one consumer's
vocabulary and workflow, and tied Orbit's releases to that consumer's skills.

**Decision.** Orbit is an issue tracker. Agent workflow belongs to the tools
that use it.

- The overlays and the built-in `mattpocock` Profile are removed. The Profile
  mechanism stays as a generic feature; Orbit ships no plugin Profiles.
- The neutral tracker guide (`docs/agents/issue-tracker.md`) is the only
  mattpocock integration.
- Triage roles are labels on the standard Workflow, not custom Statuses.
- Dependencies are one-way. Tools depend on Orbit and detect features through
  `orbit capabilities --json`. Orbit never names a consumer.

This supersedes the parts of ADR 0023 and earlier ADRs that describe overlays
or the built-in profile. Those ADRs are left as written.

## Considered options

- **Keep the overlays.** Rejected: Orbit would keep tracking upstream skill
  changes and naming a consumer.
- **Keep the profile as an opt-in.** Rejected: still a built-in consumer, still
  a release coupling.

## Consequences

- Boards that already applied the `mattpocock` Profile keep its workflow in
  their `config.toml`. Convert them by hand to the standard Workflow with
  triage-role labels.
- Consumers own their own workflow skills and profiles, and negotiate through
  Capabilities.
