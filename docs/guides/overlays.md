# Overlay skills

Orbit ships overlay skills beside the stock [mattpocock/skills](https://github.com/mattpocock/skills). An overlay says "follow the stock skill, except these steps" and swaps in Orbit features the stock skills do not use: leases, checkpoints, submit/review evidence, ask/answer, atomic batch, digest, typed links, and multi-repository specs. Orbit never edits the upstream skills.

Each overlay is `overlays/<stock-skill>/SKILL.md`, embedded in the binary and installed as `orbit-<stock-skill>`. See [overlays/README.md](../../overlays/README.md) for layout and naming.

## Which skill to use when

| You are doing | Use | Replaced or added |
| --- | --- | --- |
| Implementing a spec that touches one repository with at most 5 tickets | stock `implement-spec` | Nothing; stock flow unchanged |
| Implementing a spec that touches more than one repository, or has more than 5 tickets | `orbit-implement-spec` | See the table below |
| Publishing the approved breakdown as tickets | `orbit-to-tickets` | The publish step |
| Writing an ADR, research note, prototype, or PR body | stock `domain-modeling`, `research`, `prototype`, `pr` plus `orbit-artifact-links` | One added step: record the artifact on the Orbit Issue |
| Reading spec status or running a retro | stock `retro` / `wayfinder` plus `orbit-status-retro` | The steps that read or rebuild Board state |
| Triaging an Issue | stock `triage` plus `orbit-triage` | The read step and the write steps |

## What each overlay replaces

| Overlay | Stock skill | Replaced steps |
| --- | --- | --- |
| `orbit-implement-spec` | `implement-spec` | Step 1 frontier becomes `orbit ready --parent <spec>` (with `--all` for multi-repo specs). Step 4 implementers claim with `orbit claim <id> --by <by> --worktree --base <integration-branch>`, run `orbit heartbeat`, and run `orbit checkpoint` after each tdd cycle. When the Board's workflow allows `submit`, per-ticket review becomes `orbit submit` evidence plus a separate reviewer running `orbit review` (the stock final `code-review` still runs). Added: takeover with `--steal` after a lapsed lease, `orbit ask` / `orbit answer` instead of guessing, and per-repo integration branches, draft PRs and cleanup for multi-repo specs. Subagents get the ticket id and nothing more. |
| `orbit-to-tickets` | `to-tickets` | The publish step only: one `orbit batch --file plan.json` with an `add` per ticket (Source Key, repository, parent), a `depend` per edge including cross-repo edges, and a `transition` to `ready-for-agent`. `--dry-run` is shown to the user first; the batch is all-or-none and safe to retry. Falls back to the stock publish step when `orbit capabilities --json` lacks `batch`. The quiz is unchanged. |
| `orbit-artifact-links` | `domain-modeling`, `research`, `prototype`, `pr` | One added step: `orbit link add <id> --type adr\|research\|prototype ...` per artifact, and `orbit property set <id> delivery-<repo> ...` for the branch and PR of each repo ticket. Links and properties never affect readiness. |
| `orbit-status-retro` | `retro`, `wayfinder` | Hand-built status reads become `orbit digest <spec-id> --json`. "Reconstruct what happened" becomes `orbit changes --since <cursor>` and `orbit history <id>`, with the cursor stored on the spec as a comment. |
| `orbit-triage` | `triage` | Read step: `triage_context` (CLI `orbit triage context <id> --json`). Write steps: `triage_review` previews the diff, then `triage_apply` with approve writes the Board. The state machine, verification, grilling quiz, agent brief and `.out-of-scope/` entries stay with the stock skill. `orbit triage` only sets `component`, Issue-level `verification` and canonical labels. |

## Routing rule

Single-repository specs with at most 5 tickets use the stock skill unchanged. Any spec touching more than one repository, or with more than 5 tickets, uses the overlay. The rule lives in `overlay::route(repositories, tickets)` and is repeated in `orbit-implement-spec`. An overlay that would replace more than a few steps becomes a standalone skill instead.

## Install, check, disable, uninstall

```bash
orbit setup mattpocock             # tracker docs, mattpocock profile, and every overlay
orbit setup mattpocock --check     # reports missing / stale / installed
orbit setup mattpocock --print     # preview the files, write nothing
orbit setup mattpocock --remove    # delete the Orbit-managed files
orbit setup mattpocock --scope user  # install under ~/.agents/skills instead
```

- Project scope installs to `.agents/skills/orbit-<stock-skill>/SKILL.md`; user scope to `~/.agents/skills/...`.
- Re-running is idempotent (`unchanged`); a stale file is rewritten.
- Every file carries Orbit's managed marker block, so setup updates and removes only files it owns. A hand-written file at an overlay path is an error, and `--remove` does not delete it.
- Overlays install together; there is no per-overlay switch. To disable one, do not invoke it: the stock skill still works on its own. To drop all of them, run `--remove`.
- Profiles are not removed by `--remove`; edit `config.toml` or apply a different profile. See [Agent setup](./agents.md).

## Kinetic

Kinetic is a separate, optional plugin. Orbit does not depend on it and the overlays do not require it: they work with only the mattpocock skills and the `orbit` binary installed. Installing or removing overlays never touches kinetic, and kinetic's own skills are not overlays.

## Drift guards

- Upstream version drift (ORBIT-178): `orbit doctor` and `orbit capabilities` warn when the installed mattpocock-skills version is outside the `mattpocock` profile's tested range (`[upstream]`).
- Conformance (ORBIT-179): `tests/setup_conformance.rs` executes every tracker operation the upstream skills document against a Board, so a new or changed upstream operation fails a test.
