# Orbit overlay skills

An overlay is an Orbit-shipped skill that sits beside a stock mattpocock skill
and says "follow the stock skill, except these steps". Overlays never edit the
upstream skills.

## Layout and naming

- Source: `overlays/<stock-skill>/SKILL.md`, embedded in the binary.
- Installed name: `orbit-<stock-skill>`, at `.agents/skills/orbit-<stock-skill>/SKILL.md`
  (project scope) or `~/.agents/skills/...` (user scope).
- The file carries Orbit's managed marker block, so setup updates and removes
  only files it owns; a hand-written file at that path is an error.
- Register a new overlay with one entry in `src/overlay.rs` (`ALL`).
- An overlay that replaces more than a few steps becomes a standalone skill.

## Install

`orbit setup mattpocock` installs every overlay next to the tracker docs.
Re-running is idempotent (`unchanged`), `--check` reports `missing`/`stale`/`installed`,
and `--remove` deletes the managed overlay files.

## Routing rule

Single-repository specs with at most 5 tickets use the stock skill unchanged.
Any spec touching more than one repository, or with more than 5 tickets, uses
the overlay. The rule is prose in `orbit-implement-spec`; Orbit does not enforce it.

See the [overlay guide](../docs/guides/overlays.md) for which skill to use when and what each overlay replaces.
