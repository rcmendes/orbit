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
| `orbit-implement-spec` | `implement-spec` | Step 1 frontier becomes `orbit ready --parent <spec>` (with `--all` for multi-repo specs). Step 4 implementers claim with `orbit claim <id> --by <by> --worktree --base <integration-branch>`, run `orbit heartbeat`, and run `orbit checkpoint` after each tdd cycle. When the Board's workflow allows `submit`, per-ticket review becomes `orbit submit` evidence plus a separate reviewer running `orbit review` (the stock final `code-review` still runs). Checkpoints carry the commit sha (`@<sha>`). Added: takeover with `--steal` (always required, live or lapsed lease) after verifying `git status`/`git log` in the worktree, an orchestrator-resume procedure (`orbit prime`, `orbit tree`, `git merge-base --is-ancestor` before re-approving), `orbit ask` / `orbit answer` instead of guessing, and per-repo integration branches, draft PRs and cleanup for multi-repo specs. Subagents get the ticket id and nothing more. |
| `orbit-to-tickets` | `to-tickets` | The publish step only: one `orbit batch --file plan.json` with an `add` per ticket (Source Key, repository, parent), a `depend` per edge including cross-repo edges, and a `transition` to `ready-for-agent`. `--dry-run` is shown to the user first; the batch is all-or-none and safe to retry. Falls back to the stock publish step when `orbit capabilities --json` lacks `batch`. The quiz is unchanged. |
| `orbit-artifact-links` | `domain-modeling`, `research`, `prototype`, `pr` | One added step: `orbit link add <id> --type adr\|research\|prototype ...` per artifact, and `orbit property set <id> delivery-<repo> ...` for the branch and PR of each repo ticket. Links and properties never affect readiness. |
| `orbit-status-retro` | `retro`, `wayfinder` | Hand-built status reads become `orbit digest <spec-id> --json`. "Reconstruct what happened" becomes `orbit changes --since <cursor>` and `orbit history <id>`, with the cursor stored on the spec as a comment. |
| `orbit-triage` | `triage` | Read step: `triage_context` (CLI `orbit triage context <id> --json`). Write steps: `triage_review` previews the diff, then `triage_apply` with approve writes the Board. The state machine, verification, grilling quiz, agent brief and `.out-of-scope/` entries stay with the stock skill. `orbit triage` only sets `component`, Issue-level `verification` and canonical labels. |

In every overlay, `<id>`, `<spec>` and `<spec-id>` mean the internal Issue id (`orbit show --json` `id`), not the `ORBIT-n` key; the key appears only in `impl-`/`rev-` names. In `orbit-implement-spec` the reviewer reports `pass: <id>` and the orchestrator records approve after the merge.

## Routing rule

Single-repository specs with at most 5 tickets use the stock skill unchanged. Any spec touching more than one repository, or with more than 5 tickets, uses the overlay. The rule is written in `orbit-implement-spec`; Orbit does not enforce it. An overlay that would replace more than a few steps becomes a standalone skill instead.

## Worked example: a two-repository spec

Ids follow the note above: branches, worktrees and `.worktrees/<id>` use the Issue id (for example `orbit-23q4ea`), while implementer and reviewer names (`impl-ORBIT-51`, `rev-ORBIT-51`) are built from the key. A spec `orbit-23q4ea` (key `ORBIT-50`) has one ticket (`orbit-ef4nre`, key `ORBIT-51`) in repository `api` and one in repository `web`, and the `web` ticket depends on the `api` one. Names follow `orbit-implement-spec`: the integration branch is `integration/<spec>` in every repo, and the implementer name is `impl-<key>`.

```bash
# Publish: one atomic batch, each add carries its repository (orbit-to-tickets)
orbit batch --file plan.json --dry-run && orbit batch --file plan.json

# One integration branch per repo, from that repo's base branch
git -C ../api branch integration/orbit-23q4ea main
git -C ../web branch integration/orbit-23q4ea main

# Frontier across repos, then claim each ticket from its own repo
orbit ready --parent orbit-23q4ea --all
orbit claim orbit-ef4nre --by impl-ORBIT-51 --worktree --base integration/orbit-23q4ea   # run in api
orbit heartbeat orbit-ef4nre --by impl-ORBIT-51

# Blocked: ask instead of guessing; the user's reply resumes the ticket
orbit ask orbit-ef4nre "Which auth scheme?" --by impl-ORBIT-51
orbit answer orbit-ef4nre "Bearer tokens" --by rodrigo

# Evidence after the final commit, then a reviewer reports pass
orbit submit orbit-ef4nre --by impl-ORBIT-51 --command "cargo test" --exit-code 0 --commit <sha> --file src/lib.rs
```

The orchestrator merges `ticket/orbit-ef4nre` into `api`'s `integration/orbit-23q4ea` first, and only then records `orbit review orbit-ef4nre --by rev-ORBIT-51 --verdict approve`. Approve is recorded after the merge: it closes the ticket and unblocks `web`'s dependent ticket, which must not start before the `api` change is on its integration branch. Repeat for the `web` ticket against `web`'s branch.

Last, run the stock `code-review` and `pr` once per repo against its own integration branch, giving one draft PR per repo. Add each PR URL to the other's body as a "Related PRs" list and note them with `orbit comment add`. Finally remove each `.worktrees/<id>` and `ticket/<id>` branch in the repo that owns it.

## Setup from scratch

Validated on a fresh repository with a build from `main` (0.12.9). Orbit v0.12.4 predates the overlays: `orbit setup mattpocock` there writes only `docs/agents/issue-tracker.md` and `triage-labels.md`.

1. **Install the pieces.** An Orbit build newer than v0.12.4, and the mattpocock-skills plugin (follow its README). The drift check expects plugin versions in `>=1.3.0, <2.0.0`.
2. **Create the Board.** `orbit init` inside one repository, or `orbit init <folder>` on a folder that holds several repositories (a Board anchor); add repositories outside it with `orbit repo add <path>`. `orbit init` does not install the Matt Pocock files.
3. **Preview.** `orbit setup mattpocock --print` lists exactly what will be written and writes nothing.
4. **Apply.** `orbit setup mattpocock`. It writes, in the repository:

   ```text
   created .agents/skills/orbit-artifact-links/SKILL.md
   created .agents/skills/orbit-implement-spec/SKILL.md
   created .agents/skills/orbit-status-retro/SKILL.md
   created .agents/skills/orbit-to-tickets/SKILL.md
   created .agents/skills/orbit-triage/SKILL.md
   created .claude/skills/orbit-artifact-links   (one symlink per overlay)
   created .claude/skills/orbit-implement-spec
   created .claude/skills/orbit-status-retro
   created .claude/skills/orbit-to-tickets
   created .claude/skills/orbit-triage
   created docs/agents/issue-tracker.md
   created docs/agents/triage-labels.md
   created AGENTS.md          (a "Creating Orbit tickets" guidance block)
   created CLAUDE.md
   profile `mattpocock` applied on <board>
   ```

   It also applies the `mattpocock` workflow profile to the Board's `config.toml`. Inside a git repository it ends with a hint to commit the generated files; on a non-git Board anchor the hint is omitted. `.claude/skills/<name>` is a relative symlink to `../../.agents/skills/<name>` (a managed copy where symlinks fail), so Claude Code, which does not read `.agents/skills/`, sees the overlays. A hand-made `.claude/skills/<name>` is reported `skipped` and never overwritten.
5. **Verify.** `orbit setup mattpocock --check` (every file `unchanged`, `profile mattpocock is installed`), `orbit doctor`, and `orbit capabilities` (`profiles: mattpocock`; a warning appears if the installed mattpocock-skills version is outside the tested range). Re-running step 4 is safe: every file reports `unchanged`.
6. **Use it.** Run the skills as usual: `grill`, `to-spec`, then `orbit-to-tickets` to publish, `orbit-implement-spec` to build, the stock `code-review`, and `pr`. See the routing rule and the worked example above.

## Install, check, disable, uninstall

```bash
orbit setup mattpocock             # tracker docs, mattpocock profile, and every overlay
orbit setup mattpocock --check     # reports missing / stale / installed
orbit setup mattpocock --print     # preview the files, write nothing
orbit setup mattpocock --remove    # delete the Orbit-managed files
orbit setup mattpocock --scope user  # install under ~/.agents instead
```

- Project scope installs to `.agents/skills/orbit-<stock-skill>/SKILL.md` and `docs/agents/`, plus a `## Creating Orbit tickets` block in `AGENTS.md` and `CLAUDE.md` under its own `ORBIT MATTPOCOCK` markers — it points every agent at the publish layout whether or not a skill is running and coexists with a harness's `ORBIT INTEGRATION` block. User scope installs to `~/.agents/skills/...`, `~/.agents/issue-tracker.md` and `~/.agents/triage-labels.md`, and writes no guidance block.
- Re-running is idempotent (`unchanged`); a stale file is rewritten.
- Every file carries Orbit's managed marker block, so setup updates and removes only files it owns. A hand-written file at an overlay path is an error, and `--remove` does not delete it.
- A hand-written `docs/agents/issue-tracker.md` (no Orbit marker) is skipped, not overwritten. Setup prints a warning naming the headings the upstream skills look up and the file lacks (`## Conventions`, the publish/fetch sections, `## Wayfinding operations`).
- Overlays install together; there is no per-overlay switch. To disable one, do not invoke it: the stock skill still works on its own.
- `--remove` deletes the overlays, the generated `docs/agents` files, and the `ORBIT MATTPOCOCK` block in `AGENTS.md`/`CLAUDE.md` (other blocks and user text stay), but not the profile: it stays applied (`profile mattpocock stays applied; profiles are declarative`). Edit `config.toml` or apply a different profile to change it. Only one profile may set the Board's workflow; a second one fails with `PROFILE_CONFLICT` and writes nothing. See [Agent setup](./agents.md).

## Kinetic

Kinetic is a separate, optional plugin. Orbit does not depend on it and the overlays do not require it: they work with only the mattpocock skills and the `orbit` binary installed. Installing or removing overlays never touches kinetic, and kinetic's own skills are not overlays.

## Drift guards

- Upstream version drift (ORBIT-178): `orbit doctor` and `orbit capabilities` warn when the installed mattpocock-skills version is outside the `mattpocock` profile's tested range (`[upstream]`).
- Conformance (ORBIT-179): `tests/setup_conformance.rs` executes every tracker operation the upstream skills document against a Board, so a new or changed upstream operation fails a test.
