# Releasing Orbit

Orbit uses [cargo-dist](https://axodotdev.github.io/cargo-dist/) for release builds. The configuration lives in `dist-workspace.toml`; `.github/workflows/release.yml` is generated and should not be edited by hand.

## Released versions

Entries record what each release delivered. Some name commands that were later retired or renamed; [CHANGELOG.md](../CHANGELOG.md) maps each retired command to its replacement.

- `v0.19.0` — breaking removal of bundled workflow overlays, the built-in `mattpocock` profile, and the `ORBIT MATTPOCOCK` block writer; neutral tracker guides and label-based triage (ADR 0025). Existing Board workflows remain in `config.toml`
- `v0.18.0` — Board view toolbar and responsive filtering, actionable summaries, completed-work states, accessible Issue details, touch sizing, and URL/history restoration
- `v0.16.1` — Board view run folder in the tab title and a full-width header line, markdown Issue descriptions, hover outlines for Parent/sub-issues, and Decks
- `v0.14.0` — `orbit setup mattpocock` makes the `orbit-to-tickets` layout the default for creating tickets; Board view lanes rework (Backlog and Pending lanes with reason chips, collapsible lanes); `[policy.close]` policy-driven closing of Parent Issues
- `v0.13.1` — `orbit setup mattpocock` links overlays into `.claude/skills/` for Claude Code and omits the commit hint outside a git work tree
- `v0.13.0` — `orbit doctor`/`orbit capabilities` warn when mattpocock-skills is outside the `mattpocock` profile's tested range; conformance test covering every upstream tracker operation; implement-spec overlay defers `approve` until after merge and fixes the integration branch and implementer naming; overlay guide and worked multi-repo example. Supersedes the untagged 0.12.5–0.12.10 bumps
- `v0.12.4` — Issues record `resolved_at` on closed Statuses and the Board view Closed columns filter on it; Board view gains a Closed window picker; summary indexes are built once for search/export; `Graph::descendants`/`is_ready` use a prebuilt children index; multi-clone board-sync regression test; CI version-bump check pinned to PR event commits (ADR 0024). Supersedes the untagged 0.12.1–0.12.3 bumps
- `v0.12.0` — `orbit board view` local kanban (ADR 0023), batched change-feed Git calls, critical-path scheduler index; Board contract 1.1.0. Supersedes the untagged 0.11.1 bump
- `v0.11.0` — the Issue model and platform rebuild (ADR 0022): Issue types and hierarchy, declarative workflow, typed links, named priorities, project keys, review and evidence, change feed, profiles, opt-in scheduler/hooks/index, contract handshake; breaking, see CHANGELOG
- `v0.10.15` — Board-per-repository storage and migration, provider-neutral `orbit remote` commands, atomic batch operations, task Annotations and Source Keys, worktree claims, and safer Child-Board consolidation
- `v0.10.10` — maintenance republish of v0.10.9; no source or behavior changes
- `v0.10.9` — `orbit doctor` matches orbit MCP commands case-insensitively on Windows, and `orbit workspace doctor` finds nested local Boards like `workspace migrate`
- `v0.10.8` — adds the `devin` harness to `orbit init`/`orbit setup`, and `orbit remote issues` honors custom Issue Field names
- `v0.10.7` — `orbit remote sync` compares labels as a set, so label order no longer causes repeated pushes or false conflicts
- `v0.10.6` — `orbit remote auto-push on|off` toggles opt-in push, and `orbit remote create` uses `--include-closed`
- `v0.10.5` — `orbit init .` initializes a repository-root target, and opt-in `[github] auto_push` publishes mapped Task changes to linked Issues
- `v0.10.4` — `orbit list` marks Local, Linked, and detached Tasks in an `ISSUE` column with `--linked`/`--local` filters, and Task frontmatter parsing no longer ends early on an indented `---`
- `v0.10.3` — agent setup preserves an `AGENTS.md` symlink, plus Windows-only test fixes
- `v0.10.2` — Workspace migration preserves the legacy configuration; refresh infers the organization. GitHub Release, installers, and npm published; superseded by v0.10.3
- `v0.10.1` — packaging patch after the v0.10.0 npm publish was skipped
- `v0.10.0` — GitHub Release published; npm publication superseded by v0.10.1
- `v0.9.4`
- `v0.9.3`
- `v0.9.2`
- `v0.9.1`
- `v0.9.0`
- `v0.8.2`
- `v0.8.1`
- `v0.8.0` — deprecated (Windows CI failure; npm only)
- `v0.7.0`
- `v0.6.0`
- `v0.5.0`
- `v0.4.0`
- `v0.3.0`
- `v0.2.0`
- `v0.1.0` — initial release

## One-time setup

1. Ensure the `@rcmendes` npm scope exists and is owned by the publishing account. No organization is needed when `rcmendes` is the npm username.
2. Create an npm granular access token with read/write access to `@rcmendes`.
3. Enable **Bypass 2FA** on the token. Without it, `npm publish` fails with `E403` even when the token has publish permission. npm also rejects `npm unpublish` with a bypass-2FA granular token (`E403`), so a bad version must be superseded by a new version or unpublished interactively with an OTP.
4. Add the token to GitHub Actions as the `NPM_TOKEN` repository secret:

   ```bash
   gh secret set NPM_TOKEN -R rcmendes/orbit
   ```

## Homebrew (gated)

Homebrew support is configured through cargo-dist but stays disabled until a tap exists:

1. Create `rcmendes/homebrew-tap`.
2. Ensure the release token can write to it.
3. Add `"homebrew"` to `installers`, add `"homebrew"` to `publish-jobs`, and set `tap = "rcmendes/homebrew-tap"` and `formula = "orbit"` in `dist-workspace.toml`.
4. Run `dist generate` and commit the regenerated workflow.

Until then, the README install section and [Install details](./guides/install.md) lead with the shell, PowerShell, and npm installers.

## Cut a release

Every pull request targeting `main` must set the `Cargo.toml` package version
higher than the version in its base commit and update `Cargo.lock` accordingly.
The CI `version bump` check compares the exact base and head commits from the
pull request event, so advancing `main` or rerunning an older workflow cannot
change its comparison. An unchanged or lower version still fails. Reproduce the
comparison regression tests with `python3 scripts/test-version-bump.py`.

1. Update `version` in `Cargo.toml` and add a matching heading to `../CHANGELOG.md` (for example `## 0.10.1 - 2026-10-29`). The changelog must stay at the repository root: cargo-dist only discovers release-note entries there.
2. Commit the changes.
3. Tag and push:

   ```bash
   git tag v0.10.1
   git push origin v0.10.1
   ```

4. The `Release` workflow:
   - plans and builds macOS arm64/x86_64, Linux x86_64/arm64, and Windows x86_64;
   - produces `.tar.xz`/`.zip` archives, shell and PowerShell installers, checksums, and the npm package;
   - creates the GitHub Release with changelog notes;
   - publishes `@rcmendes/orbit` to npm using `NPM_TOKEN`.

   Newer npm versions may accept the upload into the staging queue instead of publishing immediately. A maintainer must approve the staged version with 2FA before it becomes installable:

   ```bash
   npm stage list @rcmendes/orbit
   npm stage approve <stage-id>
   ```

   The npm website's **Staged Packages** tab exposes the same action. A granular token that bypasses 2FA cannot approve a staged version, so approval always needs a human with the second factor. An `E409` from `npm publish` means the version is already staged or published; verify `npm view @rcmendes/orbit version` instead of retrying the upload.

5. Trigger the post-release smoke check immediately after the Release workflow finishes:

   ```bash
   gh workflow run "Install smoke" --ref v0.10.1
   ```

    A release created by `GITHUB_TOKEN` does not emit a downstream workflow event, so `Install smoke` does not start automatically. It installs the latest public shell/PowerShell installers and the npm package, then exercises `orbit --version`, onboarding, `orbit remote`/`orbit triage` help, and a fixture-backed GitHub flow (connect, status, adopt/create, sync preview/apply, and Triage review/apply) without network access, plus a real MCP initialize/tools-list handshake. A red run means the published artifacts are broken even though the release exists.

### Recover a skipped npm publish

`publish-npm` runs only after every artifact smoke job succeeds. If a runner is cancelled before it starts, publish the release's npm asset directly instead of re-running the whole release:

```bash
gh release download v0.10.7 -p orbit-tracker-npm-package.tar.gz
tar -xzf orbit-tracker-npm-package.tar.gz
npm publish --access public ./package
```

Maintainers can also run the `Publish npm` workflow with the release tag. Both paths use the same `NPM_TOKEN`, so a staged upload still needs `npm stage approve` with 2FA.

## Packaging checks

`scripts/onboarding-smoke.sh` and `scripts/onboarding-smoke.ps1` are the single onboarding sequence used by CI and available locally:

```bash
cargo build --release
ORBIT_BIN="$PWD/target/release/orbit" bash scripts/onboarding-smoke.sh
```

Both scripts run in a temporary Git repository with a temporary `HOME`/`USERPROFILE`, create a project-local `.claude` marker so at least Claude is always detected, and never read or write the developer's real agent configuration. They must stay in sync with the documented quick start; do not add a second smoke sequence. GitHub operations use `ORBIT_GITHUB_FIXTURE`; never remove that fixture or let the release smoke contact GitHub.

The GitHub Remote Tracker adapter (ADR 0018) is always compiled in; there is no
`github-provider` feature to keep in `[features].default`, so cargo-dist
archives, installers, and the binary bundled by npm all include it. CI still
checks the public CLI help in the archived binaries. Feature integration PRs must
bump the package version and update the lockfile and changelog as described above.
The release owner chooses when to tag and publish that version.

## npm notes

- The first publish of a new package can briefly create a `0.0.0-stage` placeholder while npm processes the upload. It is not the `latest` tag; the real version appears after processing.
- Push tags one at a time, oldest first, so npm's `latest` tag ends on the newest version.
- A published npm version is immutable. Fix a bad release by publishing a new version, not by moving its tag.
- npm rejects unpublish with a granular token that bypasses 2FA (`E403`). Use a new version, or unpublish interactively with an OTP within npm's 72-hour window.

## Known issues

- The `v0.12.0` Release run is red: the `host` job's `gh release create` hit repeated `HTTP 500` responses from the GitHub Releases API (four attempts over ~40 minutes, while GitHub reported all systems operational), and each attempt left a partial draft release behind. The release was completed by hand from the run's own artifacts — the missing assets were uploaded to the workflow's leftover draft, the notes were kept, and it was published as Latest; npm `0.12.0` went out through the `Publish npm` recovery workflow, and the post-release Install smoke passed. When a `host` failure leaves a draft for the tag, check `gh api repos/<owner>/<repo>/releases` for it before retrying, since a rerun's `gh release create` fails with "already exists" on the leftover draft.
- The `v0.10.5` tag first pointed at a commit whose Release run was cancelled by the scheduled macOS 14 runner-image brownout on 2026-10-30: the `aarch64-apple-darwin` job was cancelled before a runner was assigned. The tag was moved to `e605abb`, which overrides the cargo-dist runner to `macos-15` and updates the artifact smoke matrix; the rerun published the GitHub Release, installers, and npm, and the post-release Install smoke passed. macOS 14 runner images retire on 2026-11-02.
- The `v0.10.4` tag's CI check is red on Windows because `tests/discovery.rs` compared the Board root from `dunce` with `std::fs::canonicalize`'s verbatim path. The Release workflow, artifact smoke, npm publication, and post-release Install smoke all passed; the test-only fix is on `main` after the tag.
- The `v0.10.3` release run is red because GitHub cancelled the queued `macos-14` artifact smoke job after 15 minutes on two attempts, so `publish-npm` was skipped. The GitHub Release and installers are complete; npm `0.10.3` was published with the `Publish npm` recovery workflow, and the post-release install smoke passed.
- The `v0.10.2` tag's CI check is red on Windows because `tests/discovery.rs`, `tests/doctor.rs`, and `tests/workspace_migrate.rs` compared platform paths with LF-only strings or `std::fs::canonicalize` verbatim paths. The Release workflow, its Windows artifact smoke, and the post-release install smoke all passed; the test-only fixes are on `main` after the tag. A retry of `publish-npm` reported `E409` even though npm had registered `0.10.2`; treat `E409` as "already published or staged" and verify the registry instead of retrying.
- `v0.8.0` failed Windows CI because the doctor tests used Unix-only absolute paths and `git worktree move` could not move a clean worktree out of `.git`. Its GitHub release and tag were removed. The npm package remains published and deprecated in favor of `v0.8.1`; the bypass-2FA token cannot unpublish it, so fix a bad version by publishing a new one rather than trying to remove it by tag.
- The `v0.7.0` tag's CI check is red on Windows because `tests/slug_migrate.rs` asserted an LF-only YAML dependency line; Git checked the migrated file out with CRLF. The Release workflow and its Windows artifact smoke passed, and npm published successfully. The test-only fix is on `main` after the tag.
- The `v0.1.0` tag's CI check is red on Windows because it predates the Unix-only lock-test import fix. Its Release workflow succeeded and its artifacts are valid; `v0.2.0` has the fix.
- The `v0.4.0` tag's CI check is red on Windows because the new workspace tests compared `std::fs::canonicalize` verbatim paths with the CLI's `dunce` paths. The Release workflow and the Windows artifact smoke passed; the test-only fix is on `main` after the tag.
- The generated release workflow creates the GitHub Release in the `host` phase and then runs the artifact smoke before publishing npm. A broken binary therefore blocks npm publication, but the GitHub Release can already exist; the post-publication `Install smoke` workflow is what verifies the public installer URLs.

## Local checks

```bash
dist generate --check   # release.yml matches dist-workspace.toml
dist plan               # inspect the release plan and artifacts
dist build --target aarch64-apple-darwin --allow-dirty
```

The local build writes artifacts under `target/distrib/`. macOS binaries are unsigned in v1; Homebrew, musl static builds, and code signing are deferred.
