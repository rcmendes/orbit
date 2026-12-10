use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

use clap::ValueEnum;
use serde::Serialize;
use serde_json::{Value, json};

use crate::error::{OrbitError, Result, code};
use crate::output::CommandOutput;

pub const BEGIN_MARKER: &str = "<!-- BEGIN ORBIT INTEGRATION (managed by orbit setup) -->";
pub const END_MARKER: &str = "<!-- END ORBIT INTEGRATION -->";
pub const MATTPOCOCK_BEGIN_MARKER: &str =
    "<!-- BEGIN ORBIT MATTPOCOCK (managed by orbit setup mattpocock) -->";
pub const MATTPOCOCK_END_MARKER: &str = "<!-- END ORBIT MATTPOCOCK -->";

/// The marker pair delimiting one managed section. Each managed block gets
/// its own pair so blocks coexist in one file and are replaced or removed
/// independently.
#[derive(Clone, Copy)]
struct Markers {
    begin: &'static str,
    end: &'static str,
}

const ORBIT_MARKERS: Markers = Markers {
    begin: BEGIN_MARKER,
    end: END_MARKER,
};

const MATTPOCOCK_MARKERS: Markers = Markers {
    begin: MATTPOCOCK_BEGIN_MARKER,
    end: MATTPOCOCK_END_MARKER,
};

/// Completion guidance shared by `orbit prime` and every generated agent file.
pub const COMPLETION_LINE: &str = "- `orbit done <id> --by <agent> --comment \"...\"` completes it and records the note with the status change; `orbit cancel <id> --by <agent>` abandons it.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SetupClient {
    Claude,
    Cursor,
    Codex,
    Opencode,
    Devin,
    Mattpocock,
    All,
}

impl SetupClient {
    pub fn name(self) -> &'static str {
        match self {
            SetupClient::Claude => "claude",
            SetupClient::Cursor => "cursor",
            SetupClient::Codex => "codex",
            SetupClient::Opencode => "opencode",
            SetupClient::Devin => "devin",
            SetupClient::Mattpocock => "mattpocock",
            SetupClient::All => "all",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "claude" => Some(SetupClient::Claude),
            "cursor" => Some(SetupClient::Cursor),
            "codex" => Some(SetupClient::Codex),
            "opencode" => Some(SetupClient::Opencode),
            "devin" => Some(SetupClient::Devin),
            "mattpocock" => Some(SetupClient::Mattpocock),
            "all" => Some(SetupClient::All),
            _ => None,
        }
    }

    pub fn all() -> Vec<SetupClient> {
        Self::harnesses()
    }

    /// Coding-agent harnesses only. Matt Pocock skills are a separate
    /// compatibility integration, not a harness.
    pub fn harnesses() -> Vec<SetupClient> {
        vec![
            SetupClient::Claude,
            SetupClient::Cursor,
            SetupClient::Codex,
            SetupClient::Opencode,
            SetupClient::Devin,
        ]
    }

    pub fn is_harness(self) -> bool {
        matches!(
            self,
            SetupClient::Claude
                | SetupClient::Cursor
                | SetupClient::Codex
                | SetupClient::Opencode
                | SetupClient::Devin
        )
    }

    pub fn harness_from_name(name: &str) -> Option<Self> {
        Self::from_name(name).filter(|client| client.is_harness())
    }

    /// Clients that accept a SessionStart hook running `orbit prime`.
    pub fn supports_hooks(self) -> bool {
        matches!(self, SetupClient::Claude | SetupClient::Devin)
    }

    pub fn uses_mcp(self) -> bool {
        !matches!(self, SetupClient::Mattpocock | SetupClient::All)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SetupScope {
    Project,
    User,
}

impl SetupScope {
    pub fn name(self) -> &'static str {
        match self {
            SetupScope::Project => "project",
            SetupScope::User => "user",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Created,
    Updated,
    Removed,
    Unchanged,
    Skipped,
}

impl Action {
    pub fn as_str(self) -> &'static str {
        match self {
            Action::Created => "created",
            Action::Updated => "updated",
            Action::Removed => "removed",
            Action::Unchanged => "unchanged",
            Action::Skipped => "skipped",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum McpJsonKind {
    Servers,
    Opencode,
}

struct McpJsonLayout {
    container_path: &'static [&'static str],
    legacy_container_path: Option<&'static [&'static str]>,
    schema: Option<&'static str>,
}

impl McpJsonKind {
    /// Every container path — current layout first, then legacy — that may
    /// hold the `orbit` server entry in this JSON flavor.
    fn containers(self) -> &'static [&'static [&'static str]] {
        match self {
            McpJsonKind::Servers => &[&["mcpServers"]],
            McpJsonKind::Opencode => &[&["mcp", "servers"], &["mcp"]],
        }
    }

    fn layout(self) -> McpJsonLayout {
        let containers = self.containers();
        McpJsonLayout {
            container_path: containers[0],
            legacy_container_path: containers.get(1).copied(),
            schema: match self {
                McpJsonKind::Servers => None,
                McpJsonKind::Opencode => Some("https://opencode.ai/config.json"),
            },
        }
    }
}

fn nested_object_mut<'a>(
    object: &'a mut serde_json::Map<String, Value>,
    path: &[&str],
) -> Option<&'a mut serde_json::Map<String, Value>> {
    let (head, rest) = path.split_first()?;
    let child = object.get_mut(*head)?.as_object_mut()?;
    if rest.is_empty() {
        Some(child)
    } else {
        nested_object_mut(child, rest)
    }
}

fn ensure_nested_object_mut<'a>(
    object: &'a mut serde_json::Map<String, Value>,
    path: &[&str],
    relative: &str,
) -> Result<&'a mut serde_json::Map<String, Value>> {
    let (head, rest) = path.split_first().expect("container path is not empty");
    let child = object
        .entry((*head).to_string())
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or_else(|| {
            OrbitError::config(format!("{relative} `{}` must be an object", path.join(".")))
        })?;
    if rest.is_empty() {
        Ok(child)
    } else {
        ensure_nested_object_mut(child, rest, relative)
    }
}

fn prune_empty_object_path(object: &mut serde_json::Map<String, Value>, path: &[&str]) {
    let Some((head, rest)) = path.split_first() else {
        return;
    };
    let Some(child) = object.get_mut(*head).and_then(Value::as_object_mut) else {
        return;
    };
    if !rest.is_empty() {
        prune_empty_object_path(child, rest);
    }
    if child.is_empty() {
        object.remove(*head);
    }
}

#[derive(Debug, Clone)]
struct FilePlan {
    absolute: PathBuf,
    relative: PathBuf,
    action: Action,
    content: Option<String>,
    warning: Option<String>,
    /// Set for a skill exposure: the relative symlink target. `content` is the
    /// copy fallback body written when symlinks fail.
    link: Option<PathBuf>,
}

/// The typed result for one file setup touched. Callers consume this instead
/// of re-parsing the `files` array inside the JSON command output.
#[derive(Debug, Clone)]
pub struct FileOutcome {
    pub relative: PathBuf,
    pub action: Action,
    pub content: Option<String>,
    pub warning: Option<String>,
}

impl FileOutcome {
    /// Serialize in the wire shape used by `data["files"]`. `content` is only
    /// emitted for previews, matching the historical contract.
    pub fn to_json(&self, include_content: bool) -> Value {
        let mut value = json!({
            "path": self.relative.to_string_lossy(),
            "action": self.action,
        });
        if include_content && let Some(content) = &self.content {
            value["content"] = json!(content);
        }
        value
    }
}

impl From<FilePlan> for FileOutcome {
    fn from(plan: FilePlan) -> Self {
        FileOutcome {
            relative: plan.relative,
            action: plan.action,
            content: plan.content,
            warning: plan.warning,
        }
    }
}

/// Typed result of an install: per-file outcomes plus the rendered command
/// output, so callers never round-trip through `output.data["files"]`.
pub struct InstallOutcome {
    pub files: Vec<FileOutcome>,
    pub output: CommandOutput,
}

pub struct InstallOptions {
    pub scope: SetupScope,
    pub clients: Vec<SetupClient>,
    pub hooks: bool,
    pub hook_bin: Option<PathBuf>,
    pub mcp_bin: Option<PathBuf>,
    pub print: bool,
    pub remove: bool,
    /// Whether the Board shows Remote Tracker material, so generated agent
    /// guidance documents the `ISSUE` column and link filters only then.
    pub remote_details: bool,
}

pub fn run(args: crate::cli::SetupArgs, dir: Option<&Path>) -> Result<CommandOutput> {
    let target = args.client.trim();
    let client = SetupClient::from_name(&target.to_ascii_lowercase());
    // `all` installs every harness; it is not a profile name.
    let profile = if client == Some(SetupClient::All) {
        None
    } else {
        crate::profile::find(target, dir)?
    };

    match (client, profile) {
        (None, None) => Err(unknown_setup_target(target)),
        (None, Some(resolved)) => run_profile(&args, dir, &resolved),
        (Some(client), resolved) => {
            // The workflow guard runs before any harness file is written:
            // setup must not leave agent docs that describe a workflow the
            // Board does not run.
            if let Some(resolved) = &resolved
                && !args.remove
            {
                guard_workflow_ownership(dir, &resolved.profile)?;
            }
            let mut output = run_harness(&args, dir, client)?;
            if let Some(resolved) = resolved {
                merge_profile(&args, dir, &resolved, &mut output)?;
            }
            Ok(output)
        }
    }
}

/// Refuses to apply a workflow-bearing profile when the Board's workflow
/// already belongs to a different profile. Runs before any file is written
/// so a conflicting `orbit setup` writes nothing. A missing Board is not a
/// conflict — there is no workflow to clobber.
fn guard_workflow_ownership(dir: Option<&Path>, profile: &crate::profile::Profile) -> Result<()> {
    if profile.workflow.is_none() {
        return Ok(());
    }
    let access = match crate::board::BoardAccess::open(dir, crate::board::AccessMode::Read) {
        Ok(access) => access,
        Err(error) if error.code == code::BOARD_NOT_FOUND => return Ok(()),
        Err(error) => return Err(error),
    };
    ensure_workflow_compatible(&access.board().config, profile)
}

/// `PROFILE_CONFLICT` when `profile` wants to set the Board's `[workflow]`
/// but a `[[profiles]]` record shows another profile already did.
fn ensure_workflow_compatible(
    config: &crate::board::Config,
    profile: &crate::profile::Profile,
) -> Result<()> {
    if profile.workflow.is_none() {
        return Ok(());
    }
    if let Some(conflicting) = config
        .profiles
        .iter()
        .find(|applied| applied.name != profile.name() && applied.workflow.is_some())
    {
        return Err(OrbitError::new(
            code::PROFILE_CONFLICT,
            format!(
                "profile `{}` cannot be applied: the Board's workflow was set by profile `{}`",
                profile.name(),
                conflicting.name
            ),
        )
        .with_details(json!({
            "profile": profile.name(),
            "conflicting_profile": conflicting.name,
        })));
    }
    Ok(())
}

fn unknown_setup_target(target: &str) -> OrbitError {
    OrbitError::invalid_argument(format!(
        "`{target}` is neither an agent integration nor a profile; integrations are claude, cursor, codex, opencode, devin, mattpocock, all — profiles resolve from `profiles/<name>.toml` in the Board, the repository, or `~/.config/orbit/profiles/`"
    ))
}

/// The harness half of `orbit setup`: instruction files, skills, MCP
/// entries, and hooks for one `SetupClient`.
fn run_harness(
    args: &crate::cli::SetupArgs,
    dir: Option<&Path>,
    client: SetupClient,
) -> Result<CommandOutput> {
    let project = project_root()?;
    let remote_details = crate::remote::details_visible_for(dir);
    let root = scope_root(args.scope, &project)?;
    let mut warnings = Vec::new();

    if matches!(client, SetupClient::Mattpocock)
        && (args.mcp || args.mcp_bin.is_some() || args.portable_mcp)
    {
        warnings.push("mattpocock is not an MCP client; ignoring MCP options".to_string());
    }

    let hooks =
        args.hooks && !args.remove && (client == SetupClient::All || client.supports_hooks());
    if args.hooks && !args.remove && !hooks {
        warnings
            .push("hooks are only supported for Claude and Devin; ignoring --hooks".to_string());
    }

    let mcp = !args.no_mcp;
    let clients = expand(client);
    let mcp_bin = if mcp && !args.remove {
        Some(configured_mcp_bin(
            args.portable_mcp,
            args.mcp_bin.as_deref(),
        )?)
    } else {
        None
    };
    let hook_bin = if hooks {
        Some(configured_hook_bin(args.mcp_bin.as_deref())?)
    } else {
        None
    };

    if args.check {
        let preview = install(
            &root,
            InstallOptions {
                scope: args.scope,
                clients,
                hooks,
                hook_bin: hook_bin.clone(),
                mcp_bin: mcp_bin.clone(),
                print: true,
                remove: false,
                remote_details,
            },
        )?;
        let mut output = check_output(&root, args.scope, preview);
        output.warnings.extend(warnings);
        return Ok(output);
    }

    let mut outcome = install(
        &root,
        InstallOptions {
            scope: args.scope,
            clients,
            hooks,
            hook_bin,
            mcp_bin,
            print: args.print,
            remove: args.remove,
            remote_details,
        },
    )?;
    outcome.output.warnings.extend(warnings);
    Ok(outcome.output)
}

/// The result of previewing, checking, or applying one profile.
struct ProfileOutcome {
    /// Merged into `data["profile"]` (and `data["files"]` for previews).
    data: Value,
    files: Vec<FileOutcome>,
    human_extra: String,
    warnings: Vec<String>,
    exit_code: i32,
}

/// `orbit setup <plugin>` where `<plugin>` is not an agent integration:
/// the profile is the whole target.
fn run_profile(
    args: &crate::cli::SetupArgs,
    dir: Option<&Path>,
    resolved: &crate::profile::ResolvedProfile,
) -> Result<CommandOutput> {
    if args.remove {
        return Err(OrbitError::invalid_argument(format!(
            "`{}` is a profile; profiles are declarative — remove its `[[profiles]]` record and applied settings from the Board's config.toml, or apply a different profile",
            resolved.profile.name()
        )));
    }
    let outcome = profile_outcome(args, dir, resolved)?;
    let mut data = outcome.data;
    if let Some(object) = data.as_object_mut() {
        object.insert(
            "files".to_string(),
            json!(
                outcome
                    .files
                    .iter()
                    .map(|f| f.to_json(args.print))
                    .collect::<Vec<_>>()
            ),
        );
    }
    let mut output = CommandOutput::new(data, outcome.human_extra);
    output.warnings = outcome.warnings;
    output.exit_code = outcome.exit_code;
    Ok(output)
}

/// Applies (or previews/checks) a profile found for a known agent
/// integration, merging the result into the harness output.
fn merge_profile(
    args: &crate::cli::SetupArgs,
    dir: Option<&Path>,
    resolved: &crate::profile::ResolvedProfile,
    output: &mut CommandOutput,
) -> Result<()> {
    if args.remove {
        output.warnings.push(format!(
            "profile `{}` stays applied; profiles are declarative — edit the Board's config.toml to change it",
            resolved.profile.name()
        ));
        return Ok(());
    }
    let outcome = match profile_outcome(args, dir, resolved) {
        Ok(outcome) => outcome,
        Err(error) if error.code == code::BOARD_NOT_FOUND => {
            // Harness setup (for example `setup mattpocock`) must still
            // write its agent files on a repository that has no Board yet;
            // the profile simply has nothing to apply to.
            output.warnings.push(format!(
                "no Orbit Board found; profile `{}` was not applied",
                resolved.profile.name()
            ));
            return Ok(());
        }
        Err(error) => return Err(error),
    };
    if let (Some(target), Value::Object(extra)) = (output.data.as_object_mut(), &outcome.data) {
        for (key, value) in extra {
            target.insert(key.clone(), value.clone());
        }
        if let Some(files) = target.get_mut("files").and_then(Value::as_array_mut) {
            files.extend(outcome.files.iter().map(|file| file.to_json(args.print)));
        }
    }
    output.human.push_str(&outcome.human_extra);
    output.warnings.extend(outcome.warnings);
    output.exit_code = output.exit_code.max(outcome.exit_code);
    Ok(())
}

/// Shared profile handling for `--check`, `--print`, and a normal apply.
/// Requirements are negotiated first: an unmet profile fails (or reports
/// `unmet` under `--check`) before the Board is touched.
fn profile_outcome(
    args: &crate::cli::SetupArgs,
    dir: Option<&Path>,
    resolved: &crate::profile::ResolvedProfile,
) -> Result<ProfileOutcome> {
    let profile = &resolved.profile;
    let unmet = profile.unmet();
    if !unmet.is_empty() && !args.check {
        return Err(OrbitError::new(
            code::PROFILE_UNMET,
            format!(
                "profile `{}` cannot be applied: this orbit does not provide {}",
                profile.name(),
                unmet.describe().join(", ")
            ),
        )
        .with_details(json!({
            "profile": profile.name(),
            "missing_capabilities": unmet.capabilities,
            "required_contract": unmet.contract,
            "binary_contract": crate::contract::VERSION,
        })));
    }

    let write = !args.check && !args.print;
    let access = crate::board::BoardAccess::open(
        dir,
        if write {
            crate::board::AccessMode::Write
        } else {
            crate::board::AccessMode::Read
        },
    )?;
    let board = access.board();
    ensure_workflow_compatible(&board.config, profile)?;

    // Simulate the apply to learn whether the Board would change.
    let mut simulated = board.config.clone();
    profile.apply(&mut simulated, Some(&resolved.source))?;
    let before = board.config.to_toml()?;
    let after = simulated.to_toml()?;
    let changed = before != after;

    let config_action = if changed {
        Action::Updated
    } else {
        Action::Unchanged
    };
    let config_file = FileOutcome {
        relative: PathBuf::from("config.toml"),
        action: config_action,
        content: args.print.then(|| after.clone()),
        warning: None,
    };

    let mut data = json!({
        "profile": {
            "name": profile.name(),
            "source": resolved.source,
            "path": resolved.path,
            "board": board.root,
        },
    });
    let mut human = String::new();
    let mut warnings = Vec::new();
    let mut exit_code = 0;

    if args.check {
        let status = if !unmet.is_empty() {
            "unmet"
        } else if changed {
            "stale"
        } else {
            "installed"
        };
        data["status"] = json!(status);
        data["changed"] = json!(changed);
        human.push_str(&format!(
            "orbit setup check: profile `{}` is {status}\n",
            profile.name()
        ));
        human.push_str(&format!("{} {}\n", config_action.as_str(), "config.toml"));
        exit_code = if status == "installed" { 0 } else { 1 };
        if !unmet.is_empty() {
            warnings.push(format!(
                "profile `{}` is missing: {}",
                profile.name(),
                unmet.describe().join(", ")
            ));
        }
    } else if args.print {
        data["preview"] = json!(true);
        data["changed"] = json!(changed);
        human.push_str(&format!(
            "profile `{}` would {} the Board's config.toml\n",
            profile.name(),
            if changed { "update" } else { "leave unchanged" }
        ));
    } else {
        let outcome = board.save_config(
            &format!("orbit: apply profile {}", profile.name()),
            |config| profile.apply(config, Some(&resolved.source)),
        )?;
        let committed = matches!(outcome, crate::git::CommitOutcome::Committed);
        data["changed"] = json!(changed);
        data["committed"] = json!(committed);
        human.push_str(&format!(
            "profile `{}` {} on {}\n",
            profile.name(),
            if changed {
                "applied"
            } else {
                "already applied"
            },
            board.root.display()
        ));
    }

    Ok(ProfileOutcome {
        data,
        files: vec![config_file],
        human_extra: human,
        warnings,
        exit_code,
    })
}

pub fn install(root: &Path, options: InstallOptions) -> Result<InstallOutcome> {
    let mut plan = BTreeMap::new();
    let mut warnings = Vec::new();
    let has_mcp_client = options.clients.iter().any(|client| client.uses_mcp());
    if has_mcp_client && let Some(bin) = options.mcp_bin.as_deref() {
        if bin.components().count() == 1 {
            warnings.push(
                "MCP config uses the portable `orbit` command; install Orbit and make sure the editor or agent that launches it can find `orbit` on PATH"
                    .to_string(),
            );
        } else if is_build_artifact(bin) {
            warnings.push(format!(
                "agent config points at a build artifact ({}); install Orbit to a stable location or re-run setup after rebuilding",
                bin.display()
            ));
        }
    }

    for client in options.clients {
        if options.remove {
            plan_remove(root, client, &mut plan, &mut warnings, options.scope)?;
        } else {
            plan_install(
                root,
                client,
                &PlanOptions {
                    scope: options.scope,
                    hooks: options.hooks,
                    hook_bin: options.hook_bin.as_deref(),
                    mcp_bin: options.mcp_bin.as_deref(),
                    remote_details: options.remote_details,
                },
                &mut plan,
                &mut warnings,
            )?;
        }
    }

    let files: Vec<FileOutcome> = if options.print {
        plan.into_values().map(FileOutcome::from).collect()
    } else {
        apply_plan(plan)?
    };

    let file_values: Vec<Value> = files
        .iter()
        .map(|file| file.to_json(options.print))
        .collect();

    for file in &files {
        if let Some(warning) = &file.warning {
            warnings.push(warning.clone());
        }
    }

    let human = render_human(root, options.print, &files, options.scope);
    let mut output = CommandOutput::new(
        json!({
            "root": root.to_string_lossy(),
            "scope": options.scope.name(),
            "preview": options.print,
            "files": file_values,
        }),
        human,
    );
    output.warnings = warnings;
    Ok(InstallOutcome { files, output })
}

/// Install or remove only the anchor-level agent instruction entry points.
/// These files are guidance inherited by member Repositories; the Board
/// anchor does not need harness MCP configuration of its own.
pub fn workspace_guidance(root: &Path, print: bool, remove: bool) -> Result<InstallOutcome> {
    let mut plan = BTreeMap::new();
    let remote_details = crate::remote::details_visible_for(Some(root));
    for relative in ["AGENTS.md", "CLAUDE.md"] {
        if remove {
            plan_section_remove(root, relative, ORBIT_MARKERS, &mut plan)?;
        } else {
            plan_section(
                root,
                relative,
                &workflow_section(remote_details),
                ORBIT_MARKERS,
                &mut plan,
            )?;
        }
    }
    let files: Vec<FileOutcome> = if print {
        plan.into_values().map(FileOutcome::from).collect()
    } else {
        apply_plan(plan)?
    };
    let file_values = files
        .iter()
        .map(|file| file.to_json(print))
        .collect::<Vec<_>>();
    let human = render_human(root, print, &files, SetupScope::Project);
    Ok(InstallOutcome {
        files,
        output: CommandOutput::new(
            json!({
                "root": root.to_string_lossy(),
                "scope": SetupScope::Project.name(),
                "preview": print,
                "files": file_values,
            }),
            human,
        ),
    })
}

pub fn refresh(root: &Path) -> Result<InstallOutcome> {
    let clients = configured_clients(root);
    if clients.is_empty() {
        return Ok(InstallOutcome {
            files: Vec::new(),
            output: CommandOutput::new(
                json!({
                    "root": root.to_string_lossy(),
                    "scope": SetupScope::Project.name(),
                    "preview": false,
                    "files": [],
                }),
                "no agent integration to refresh\n",
            ),
        });
    }

    let mut files: BTreeMap<PathBuf, FileOutcome> = BTreeMap::new();
    let mut warnings = Vec::new();
    for client in clients {
        let portable = configured_portable_mcp(root, client).unwrap_or(false);
        let bin = configured_mcp_bin(portable, None)?;
        let outcome = install(
            root,
            InstallOptions {
                scope: SetupScope::Project,
                clients: vec![client],
                hooks: false,
                hook_bin: None,
                mcp_bin: Some(bin),
                print: false,
                remove: false,
                // `root` is a member Repository, which has no Board of its
                // own; the governing Board resolves from the
                // directory the refresh was triggered in.
                remote_details: crate::remote::details_visible_for(None),
            },
        )?;
        for file in outcome.files {
            let entry = files
                .entry(file.relative.clone())
                .or_insert_with(|| file.clone());
            if entry.action == Action::Unchanged && file.action != Action::Unchanged {
                *entry = file;
            }
        }
        warnings.extend(outcome.output.warnings);
    }

    let files: Vec<FileOutcome> = files.into_values().collect();
    let mut human = String::new();
    for file in &files {
        human.push_str(&format!(
            "{} {}\n",
            file.action.as_str(),
            file.relative.to_string_lossy()
        ));
    }
    warnings.sort();
    warnings.dedup();
    let file_values: Vec<Value> = files.iter().map(|file| file.to_json(false)).collect();
    let mut output = CommandOutput::new(
        json!({
            "root": root.to_string_lossy(),
            "preview": false,
            "files": file_values,
        }),
        human,
    );
    output.warnings = warnings;
    Ok(InstallOutcome { files, output })
}

pub(crate) fn has_orbit_hook(root: &Path) -> bool {
    [
        (".claude/settings.json", true),
        (".devin/hooks.v1.json", false),
    ]
    .iter()
    .any(|(relative, nested)| {
        let Ok(content) = std::fs::read_to_string(root.join(relative)) else {
            return false;
        };
        let Ok(value) = serde_json::from_str::<Value>(&content) else {
            return false;
        };
        session_start_has_orbit_hook(&value, *nested)
    })
}

/// Whether the file's SessionStart groups include an Orbit hook. Settings
/// files nest the event map under a `hooks` key; Devin's standalone
/// `hooks.v1.json` is the event map itself.
fn session_start_has_orbit_hook(value: &Value, nested: bool) -> bool {
    let events = if nested {
        value.get("hooks")
    } else {
        Some(value)
    };
    events
        .and_then(|events| events.get("SessionStart"))
        .and_then(Value::as_array)
        .is_some_and(|groups| {
            groups.iter().any(|group| {
                group
                    .get("hooks")
                    .and_then(Value::as_array)
                    .is_some_and(|handlers| handlers.iter().any(is_orbit_hook))
            })
        })
}

pub(crate) fn configured_clients(root: &Path) -> Vec<SetupClient> {
    let contains = |relative: &str, needle: &str| {
        std::fs::read_to_string(root.join(relative)).is_ok_and(|content| content.contains(needle))
    };
    let mut clients = Vec::new();

    if contains("CLAUDE.md", BEGIN_MARKER)
        || contains(".mcp.json", "\"orbit\"")
        || contains(".claude/settings.json", "orbit prime")
    {
        clients.push(SetupClient::Claude);
    }
    if contains(".cursor/rules/orbit.mdc", BEGIN_MARKER)
        || contains(".cursor/mcp.json", "\"orbit\"")
    {
        clients.push(SetupClient::Cursor);
    }
    if contains(".codex/config.toml", "orbit")
        || contains(".agents/skills/orbit/SKILL.md", BEGIN_MARKER)
    {
        clients.push(SetupClient::Codex);
    }
    if contains("opencode.json", "\"orbit\"") {
        clients.push(SetupClient::Opencode);
    }
    if contains(".devin/rules/orbit.md", BEGIN_MARKER)
        || contains(".devin/mcp_config.json", "\"orbit\"")
        || contains(".devin/hooks.v1.json", "orbit prime")
    {
        clients.push(SetupClient::Devin);
    }
    if root.join("docs/agents/issue-tracker.md").is_file()
        || root.join("docs/agents/triage-labels.md").is_file()
    {
        clients.push(SetupClient::Mattpocock);
    }

    clients
}

/// Report whether the selected harnesses already have an Orbit MCP entry.
fn has_configured_mcp(root: &Path, clients: &[SetupClient]) -> bool {
    clients
        .iter()
        .any(|client| configured_mcp_command(root, *client).is_some())
}

fn configured_portable_mcp(root: &Path, client: SetupClient) -> Option<bool> {
    configured_mcp_command(root, client).map(|command| is_portable_mcp_bin(Path::new(&command)))
}

pub(crate) fn configured_mcp_command(root: &Path, client: SetupClient) -> Option<String> {
    match client {
        SetupClient::Claude => read_json_orbit_command(root, ".mcp.json", &["mcpServers", "orbit"]),
        SetupClient::Cursor => {
            read_json_orbit_command(root, ".cursor/mcp.json", &["mcpServers", "orbit"])
        }
        SetupClient::Codex => read_toml_orbit_command(root, ".codex/config.toml"),
        SetupClient::Opencode => {
            read_json_orbit_command(root, "opencode.json", &["mcp", "servers", "orbit"])
                .or_else(|| read_json_orbit_command(root, "opencode.json", &["mcp", "orbit"]))
        }
        SetupClient::Devin => {
            read_json_orbit_command(root, ".devin/mcp_config.json", &["mcpServers", "orbit"])
        }
        SetupClient::Mattpocock | SetupClient::All => None,
    }
}

fn read_json_orbit_command(root: &Path, relative: &str, path: &[&str]) -> Option<String> {
    let content = std::fs::read_to_string(root.join(relative)).ok()?;
    let value: Value = serde_json::from_str(&content).ok()?;
    let mut current = &value;
    for key in path {
        current = current.get(*key)?;
    }
    entry_command(current).map(str::to_string)
}

fn read_toml_orbit_command(root: &Path, relative: &str) -> Option<String> {
    let content = std::fs::read_to_string(root.join(relative)).ok()?;
    let value: toml::Value = toml::from_str(&content).ok()?;
    value
        .get("mcp_servers")?
        .get("orbit")?
        .get("command")?
        .as_str()
        .map(str::to_string)
}

fn check_output(root: &Path, scope: SetupScope, preview: InstallOutcome) -> CommandOutput {
    // The preview ran in print mode, so its files carry content like before.
    let files: Vec<Value> = preview
        .files
        .iter()
        .map(|file| file.to_json(true))
        .collect();
    let status = check_status(&preview.files);

    let mut human = format!("orbit setup check: {status}\n");
    for file in &preview.files {
        human.push_str(&format!(
            "{} {}\n",
            file.action.as_str(),
            display_path(root, scope, &file.relative.to_string_lossy())
        ));
    }

    let mut output = CommandOutput::new(
        json!({
            "root": root.to_string_lossy(),
            "scope": scope.name(),
            "status": status,
            "files": files,
        }),
        human,
    );
    output.warnings = preview.output.warnings;
    output.exit_code = if status == "installed" { 0 } else { 1 };
    output
}

fn check_status(files: &[FileOutcome]) -> &'static str {
    let mut created = false;
    let mut updated = false;
    for file in files {
        match file.action {
            Action::Created => created = true,
            Action::Updated => updated = true,
            _ => {}
        }
    }
    if updated {
        "stale"
    } else if created {
        "missing"
    } else {
        "installed"
    }
}

fn expand(client: SetupClient) -> Vec<SetupClient> {
    match client {
        SetupClient::All => SetupClient::all(),
        other => vec![other],
    }
}

pub fn detect(root: &Path) -> Vec<SetupClient> {
    let home = crate::git::home_dir();
    let home_has = |relative: &str| {
        home.as_ref()
            .is_some_and(|home| home.join(relative).exists())
    };

    SetupClient::all()
        .into_iter()
        .filter(|client| match client {
            SetupClient::Claude => {
                find_on_path("claude").is_some()
                    || home_has(".claude")
                    || root.join(".claude").is_dir()
            }
            SetupClient::Cursor => {
                find_on_path("cursor").is_some()
                    || home_has(".cursor")
                    || root.join(".cursor").is_dir()
            }
            SetupClient::Codex => {
                find_on_path("codex").is_some()
                    || home_has(".codex")
                    || root.join(".codex").is_dir()
            }
            SetupClient::Opencode => {
                find_on_path("opencode").is_some()
                    || home_has(".config/opencode")
                    || root.join("opencode.json").exists()
            }
            SetupClient::Devin => {
                find_on_path("devin").is_some()
                    || home_has(".config/devin")
                    || home_has(".devin")
                    || root.join(".devin").is_dir()
            }
            SetupClient::Mattpocock | SetupClient::All => false,
        })
        .collect()
}

/// Detect only coding-agent harnesses. Matt Pocock skills are a separate
/// compatibility integration and must not participate in harness selection.
pub fn detect_harnesses(root: &Path) -> Vec<SetupClient> {
    detect(root)
        .into_iter()
        .filter(|client| client.is_harness())
        .collect()
}

/// Detect the Matt Pocock skills plugin without inferring it from generic
/// documentation directories or from an existing Orbit tracker guide.
pub fn detects_mattpocock_skills(root: &Path) -> bool {
    let skill = ".agents/skills/setup-matt-pocock-skills";
    root.join(skill).is_dir()
        || crate::git::home_dir().is_some_and(|home| home.join(skill).is_dir())
}

/// Installed mattpocock-skills plugin version, read from Claude Code's
/// `installed_plugins.json` under `home`.
fn mattpocock_skills_version(home: &Path) -> Option<String> {
    let text = std::fs::read_to_string(home.join(".claude/plugins/installed_plugins.json")).ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    json["plugins"]
        .as_object()?
        .iter()
        .find(|(key, _)| key.starts_with("mattpocock-skills@"))?
        .1
        .get(0)?["version"]
        .as_str()
        .map(str::to_string)
}

/// A warning when the installed mattpocock-skills version falls outside the
/// range the `mattpocock` profile was tested against. `None` when the skills
/// are not installed, the version is unreadable, or it is in range.
pub fn mattpocock_upstream_warning(home: Option<&Path>) -> Option<String> {
    let version = mattpocock_skills_version(home?)?;
    let range = mattpocock_profile().upstream?;
    let installed = crate::contract::Semver::parse(&version).ok()?;
    (!range.contains(installed)).then(|| {
        format!(
            "mattpocock-skills {version} is outside the tested range >={}, <{}; Orbit's overlay and tracker docs may not match",
            range.tested_from, range.tested_below
        )
    })
}

/// The drift warning for this machine's home directory, as a 0-or-1 list.
pub fn mattpocock_upstream_warnings() -> Vec<String> {
    mattpocock_upstream_warning(crate::git::home_dir().as_deref())
        .into_iter()
        .collect()
}

pub fn parse_agents(selector: &str, root: &Path) -> Result<Vec<SetupClient>> {
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let mut prompt = std::io::stderr();
    parse_agents_with(selector, root, &mut input, &mut prompt)
}

fn parse_agents_with(
    selector: &str,
    root: &Path,
    input: &mut impl BufRead,
    prompt: &mut impl Write,
) -> Result<Vec<SetupClient>> {
    let selector = selector.trim();
    match selector {
        "auto" => Ok(detect(root)),
        "all" => Ok(SetupClient::all()),
        "none" => Ok(Vec::new()),
        "ask" => prompt_agents(&detect(root), input, prompt),
        "" => Err(OrbitError::invalid_argument(
            "`--agents` must be auto, all, none, ask, or a comma-separated list",
        )),
        _ => {
            let mut clients = Vec::new();
            for token in
                selector.split(|character: char| character == ',' || character.is_whitespace())
            {
                if token.is_empty() {
                    continue;
                }
                let client = SetupClient::harness_from_name(token).ok_or_else(|| {
                    OrbitError::invalid_argument(format!(
                        "unknown harness `{token}`; expected claude, cursor, codex, opencode, or devin"
                    ))
                })?;
                if client == SetupClient::All {
                    return Ok(SetupClient::all());
                }
                if !clients.contains(&client) {
                    clients.push(client);
                }
            }
            Ok(clients)
        }
    }
}

pub fn selected_agents(args: &crate::cli::InitArgs, root: &Path) -> Result<Vec<SetupClient>> {
    let stdin = std::io::stdin();
    let interactive = stdin.is_terminal();
    let mut input = stdin.lock();
    let mut prompt = std::io::stderr();
    select_agents(args, root, interactive, &mut input, &mut prompt)
}

/// Choose the MCP command for first-run setup. An explicit flag wins, an
/// existing managed configuration skips the prompt, and a terminal gets the
/// choice with the absolute path as the default.
pub fn selected_portable_mcp(
    args: &crate::cli::InitArgs,
    clients: &[SetupClient],
    root: &Path,
) -> Result<bool> {
    let stdin = std::io::stdin();
    let interactive = stdin.is_terminal();
    let mut input = stdin.lock();
    let mut prompt = std::io::stderr();
    select_portable_mcp(args, clients, root, interactive, &mut input, &mut prompt)
}

fn select_portable_mcp(
    args: &crate::cli::InitArgs,
    clients: &[SetupClient],
    root: &Path,
    interactive: bool,
    input: &mut impl BufRead,
    prompt: &mut impl Write,
) -> Result<bool> {
    if !clients.iter().any(|client| client.uses_mcp()) {
        return Ok(false);
    }
    if args.portable_mcp {
        return Ok(true);
    }
    if args.mcp_bin.is_some() {
        return Ok(false);
    }
    if args.print || !interactive || has_configured_mcp(root, clients) {
        return Ok(false);
    }
    prompt_portable_mcp(input, prompt)
}

fn prompt_portable_mcp(input: &mut impl BufRead, prompt: &mut impl Write) -> Result<bool> {
    writeln!(prompt, "MCP command for the selected agents:")
        .map_err(|error| OrbitError::io("write the MCP prompt", error))?;
    writeln!(
        prompt,
        "  1. absolute path (default): records this Orbit binary; GUI-launched editors need no PATH setup"
    )
    .map_err(|error| OrbitError::io("write the MCP prompt", error))?;
    writeln!(
        prompt,
        "  2. portable `orbit`: records the bare command; every editor that launches it must find Orbit on PATH"
    )
    .map_err(|error| OrbitError::io("write the MCP prompt", error))?;
    writeln!(prompt, "Choose 1 or 2 [Enter = 1 absolute, p = 2 portable]")
        .map_err(|error| OrbitError::io("write the MCP prompt", error))?;

    loop {
        write!(prompt, "> ").map_err(|error| OrbitError::io("write the MCP prompt", error))?;
        prompt
            .flush()
            .map_err(|error| OrbitError::io("flush the MCP prompt", error))?;
        let mut line = String::new();
        if input
            .read_line(&mut line)
            .map_err(|error| OrbitError::io("read the MCP choice", error))?
            == 0
        {
            return Ok(false);
        }

        let answer = line.trim();
        if answer.is_empty()
            || answer == "1"
            || answer.eq_ignore_ascii_case("absolute")
            || answer.eq_ignore_ascii_case("a")
        {
            return Ok(false);
        }
        if answer == "2"
            || answer.eq_ignore_ascii_case("portable")
            || answer.eq_ignore_ascii_case("p")
        {
            return Ok(true);
        }
        writeln!(
            prompt,
            "unknown MCP choice `{answer}`; enter 1 for absolute or 2 for portable"
        )
        .map_err(|error| OrbitError::io("write the MCP prompt", error))?;
    }
}

/// Preview runs must never block on input, so they use detection even in a
/// terminal and never prompt for `--agents ask`. Interactive `init` keeps its
/// prompt; a non-interactive run writes no agent files.
fn select_agents(
    args: &crate::cli::InitArgs,
    root: &Path,
    interactive: bool,
    input: &mut impl BufRead,
    prompt: &mut impl Write,
) -> Result<Vec<SetupClient>> {
    if args.no_agents {
        return Ok(Vec::new());
    }
    if let Some(selector) = &args.agents {
        if selector.trim() == "ask" && args.print {
            return Ok(detect(root));
        }
        return parse_agents_with(selector, root, input, prompt);
    }
    if args.print {
        return Ok(detect(root));
    }
    if interactive {
        return prompt_agents(&detect(root), input, prompt);
    }
    Ok(Vec::new())
}

fn prompt_agents(
    detected: &[SetupClient],
    input: &mut impl BufRead,
    prompt: &mut impl Write,
) -> Result<Vec<SetupClient>> {
    let all = SetupClient::all();
    prompt_agents_from(&all, detected, input, prompt)
}

/// Prompt for the agent harnesses supported by Board-anchor integration.
pub fn prompt_workspace_harnesses(detected: &[SetupClient]) -> Result<Vec<SetupClient>> {
    let all = [
        SetupClient::Claude,
        SetupClient::Cursor,
        SetupClient::Codex,
        SetupClient::Opencode,
        SetupClient::Devin,
    ];
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let mut prompt = std::io::stderr();
    prompt_agents_from(&all, detected, &mut input, &mut prompt)
}

fn prompt_agents_from(
    all: &[SetupClient],
    detected: &[SetupClient],
    input: &mut impl BufRead,
    prompt: &mut impl Write,
) -> Result<Vec<SetupClient>> {
    writeln!(
        prompt,
        "Orbit can wire its task workflow into these coding agents:"
    )
    .map_err(|error| OrbitError::io("write the harness prompt", error))?;
    for (index, client) in all.iter().enumerate() {
        let mark = if detected.contains(client) {
            " (detected)"
        } else {
            ""
        };
        writeln!(prompt, "  {}. {}{mark}", index + 1, client.name())
            .map_err(|error| OrbitError::io("write the harness prompt", error))?;
    }
    writeln!(
        prompt,
        "Select harnesses by number or name [Enter = detected, a = all, none = skip]"
    )
    .map_err(|error| OrbitError::io("write the harness prompt", error))?;

    loop {
        write!(prompt, "> ").map_err(|error| OrbitError::io("write the harness prompt", error))?;
        prompt
            .flush()
            .map_err(|error| OrbitError::io("flush the prompt", error))?;
        let mut line = String::new();
        if input
            .read_line(&mut line)
            .map_err(|error| OrbitError::io("read the harness selection", error))?
            == 0
        {
            return Ok(detected.to_vec());
        }

        let answer = line.trim();
        if answer.is_empty() {
            return Ok(detected.to_vec());
        }
        if answer.eq_ignore_ascii_case("a") || answer.eq_ignore_ascii_case("all") {
            return Ok(all.to_vec());
        }
        if answer.eq_ignore_ascii_case("none") {
            return Ok(Vec::new());
        }

        let mut selected = Vec::new();
        let mut unknown = None;
        for token in answer.split([',', ' ', '\t']) {
            if token.is_empty() {
                continue;
            }
            let client = token
                .parse::<usize>()
                .ok()
                .and_then(|number| number.checked_sub(1))
                .and_then(|index| all.get(index).copied())
                .or_else(|| SetupClient::from_name(token))
                .filter(|client| all.contains(client));
            match client {
                Some(client) => {
                    if !selected.contains(&client) {
                        selected.push(client);
                    }
                }
                None => {
                    unknown = Some(token.to_string());
                    break;
                }
            }
        }

        if let Some(token) = unknown {
            writeln!(
                prompt,
                "unknown harness `{token}`; enter a number or a name"
            )
            .map_err(|error| OrbitError::io("write the harness prompt", error))?;
            continue;
        }
        return Ok(selected);
    }
}

fn scope_root(scope: SetupScope, project: &Path) -> Result<PathBuf> {
    match scope {
        SetupScope::Project => Ok(project.to_path_buf()),
        SetupScope::User => crate::git::home_dir()
            .map(|home| dunce::canonicalize(&home).unwrap_or(home))
            .ok_or_else(|| {
                OrbitError::config("HOME or USERPROFILE must be set for `setup --scope user`")
            }),
    }
}

fn project_root() -> Result<PathBuf> {
    match crate::git::repo_root() {
        Ok(root) => Ok(root),
        Err(_) => std::env::current_dir()
            .map_err(|error| OrbitError::io("resolve current directory", error)),
    }
}

struct PlanOptions<'a> {
    scope: SetupScope,
    hooks: bool,
    hook_bin: Option<&'a Path>,
    mcp_bin: Option<&'a Path>,
    remote_details: bool,
}

/// One file that can hold a SessionStart hook. Settings-style files nest the
/// event map under a `hooks` key; Devin's standalone `hooks.v1.json` is the
/// event map itself.
#[derive(Clone, Copy)]
struct HooksPath {
    relative: &'static str,
    nested: bool,
}

type RuleTemplate = (&'static str, fn(bool) -> String);

#[derive(Default)]
struct ClientPaths {
    instructions: Option<&'static str>,
    rule: Option<RuleTemplate>,
    skill: Option<&'static str>,
    hooks: Option<HooksPath>,
    mcp_json: Option<(&'static str, McpJsonKind)>,
    mcp_toml: Option<&'static str>,
    tracker: Option<&'static str>,
    triage_labels: Option<&'static str>,
    /// Files that hold the client's own guidance block (mattpocock only),
    /// managed under `MATTPOCOCK_MARKERS` so it coexists with a harness's
    /// `ORBIT INTEGRATION` block in the same file.
    guidance: &'static [&'static str],
    overlays: bool,
    /// Also expose each overlay under `.claude/skills/` (Claude Code does not
    /// read `.agents/skills/`).
    claude_skills: bool,
}

fn client_paths(client: SetupClient, scope: SetupScope) -> ClientPaths {
    let user = scope == SetupScope::User;
    match client {
        SetupClient::Claude => ClientPaths {
            instructions: Some(if user {
                ".claude/CLAUDE.md"
            } else {
                "CLAUDE.md"
            }),
            hooks: Some(HooksPath {
                relative: ".claude/settings.json",
                nested: true,
            }),
            mcp_json: Some((
                if user { ".claude.json" } else { ".mcp.json" },
                McpJsonKind::Servers,
            )),
            ..ClientPaths::default()
        },
        SetupClient::Cursor => ClientPaths {
            rule: Some((".cursor/rules/orbit.mdc", cursor_rule)),
            skill: Some(".agents/skills/orbit/SKILL.md"),
            mcp_json: Some((".cursor/mcp.json", McpJsonKind::Servers)),
            ..ClientPaths::default()
        },
        SetupClient::Codex => ClientPaths {
            instructions: Some(if user {
                ".codex/AGENTS.md"
            } else {
                "AGENTS.md"
            }),
            skill: Some(".agents/skills/orbit/SKILL.md"),
            mcp_toml: Some(".codex/config.toml"),
            ..ClientPaths::default()
        },
        SetupClient::Opencode => ClientPaths {
            instructions: Some(if user {
                ".config/opencode/AGENTS.md"
            } else {
                "AGENTS.md"
            }),
            mcp_json: Some((
                if user {
                    ".config/opencode/opencode.json"
                } else {
                    "opencode.json"
                },
                McpJsonKind::Opencode,
            )),
            ..ClientPaths::default()
        },
        SetupClient::Devin => ClientPaths {
            // `~/.devin/rules/*.md` is the user-level location, so the same
            // relative path serves both scopes.
            rule: Some((".devin/rules/orbit.md", devin_rule)),
            skill: Some(if user {
                ".config/devin/skills/orbit/SKILL.md"
            } else {
                ".devin/skills/orbit/SKILL.md"
            }),
            hooks: Some(if user {
                HooksPath {
                    relative: ".config/devin/config.json",
                    nested: true,
                }
            } else {
                HooksPath {
                    relative: ".devin/hooks.v1.json",
                    nested: false,
                }
            }),
            mcp_json: Some((
                if user {
                    ".config/devin/mcp_config.json"
                } else {
                    ".devin/mcp_config.json"
                },
                McpJsonKind::Servers,
            )),
            ..ClientPaths::default()
        },
        SetupClient::Mattpocock => ClientPaths {
            tracker: Some(if user {
                ".agents/issue-tracker.md"
            } else {
                "docs/agents/issue-tracker.md"
            }),
            triage_labels: Some(if user {
                ".agents/triage-labels.md"
            } else {
                "docs/agents/triage-labels.md"
            }),
            guidance: if user {
                &[]
            } else {
                &["AGENTS.md", "CLAUDE.md"]
            },
            overlays: true,
            claude_skills: true,
            ..ClientPaths::default()
        },
        SetupClient::All => unreachable!("All is expanded before planning"),
    }
}

/// One MCP config file setup can write, with the locations the `orbit` server
/// entry may occupy. Doctor uses this to scan managed files instead of keeping
/// its own copy of the client layout.
pub(crate) enum McpConfigFile {
    Json {
        relative: &'static str,
        containers: &'static [&'static [&'static str]],
    },
    Toml {
        relative: &'static str,
    },
}

/// Every MCP config file any harness may write, across project and user
/// scopes, deduplicated by relative path. Adding a client to `client_paths`
/// automatically extends this list — and therefore the doctor checks that
/// consume it.
pub(crate) fn mcp_config_files() -> Vec<McpConfigFile> {
    let mut files = Vec::new();
    let mut seen = BTreeSet::new();
    for client in SetupClient::harnesses() {
        for scope in [SetupScope::Project, SetupScope::User] {
            let paths = client_paths(client, scope);
            if let Some((relative, kind)) = paths.mcp_json
                && seen.insert(relative)
            {
                files.push(McpConfigFile::Json {
                    relative,
                    containers: kind.containers(),
                });
            }
            if let Some(relative) = paths.mcp_toml
                && seen.insert(relative)
            {
                files.push(McpConfigFile::Toml { relative });
            }
        }
    }
    files
}

#[derive(Clone, Copy)]
struct PlanTarget<'a> {
    root: &'a Path,
    scope: SetupScope,
}

fn plan_install(
    root: &Path,
    client: SetupClient,
    options: &PlanOptions<'_>,
    plan: &mut BTreeMap<PathBuf, FilePlan>,
    warnings: &mut Vec<String>,
) -> Result<()> {
    let mcp = options.mcp_bin.is_some();
    let paths = client_paths(client, options.scope);
    let target = PlanTarget {
        root,
        scope: options.scope,
    };
    let bin = || {
        options
            .mcp_bin
            .expect("MCP binary resolved when MCP is enabled")
    };

    if let Some(instructions) = paths.instructions {
        plan_section(
            root,
            instructions,
            &workflow_section(options.remote_details),
            ORBIT_MARKERS,
            plan,
        )?;
    }
    if let Some((rule, content)) = paths.rule {
        plan_full_file(root, rule, &content(options.remote_details), plan)?;
    }
    if let Some(skill) = paths.skill {
        plan_full_file(root, skill, &skill_file(options.remote_details), plan)?;
    }
    if let Some(tracker) = paths.tracker {
        plan_section_unless_custom(
            root,
            tracker,
            &mattpocock_section(options.remote_details),
            UPSTREAM_TRACKER_HEADINGS,
            ORBIT_MARKERS,
            plan,
        )?;
    }
    if let Some(triage_labels) = paths.triage_labels {
        plan_section_unless_custom(
            root,
            triage_labels,
            &mattpocock_triage_labels_section(),
            UPSTREAM_TRIAGE_LABEL_COLUMNS,
            ORBIT_MARKERS,
            plan,
        )?;
    }
    for guidance in paths.guidance {
        plan_section(
            root,
            guidance,
            &mattpocock_guidance_section(),
            MATTPOCOCK_MARKERS,
            plan,
        )?;
    }
    if paths.overlays {
        for overlay in crate::overlay::ALL {
            plan_full_file(root, &overlay.path(), overlay.body, plan)?;
            if paths.claude_skills {
                plan_skill_link(root, &overlay.name(), overlay.body, plan)?;
            }
        }
    }
    if options.hooks
        && let Some(hooks) = paths.hooks
    {
        plan_hooks(root, hooks, options.hook_bin, client.name(), false, plan)?;
    }
    if mcp {
        if let Some((relative, kind)) = paths.mcp_json {
            let entry = match kind {
                McpJsonKind::Servers => mcp_servers_entry(bin()),
                McpJsonKind::Opencode => opencode_entry(bin()),
            };
            plan_mcp_json(target, relative, kind, entry, false, plan, warnings)?;
        }
        if let Some(relative) = paths.mcp_toml {
            plan_mcp_toml(target, relative, bin(), mcp_args(), false, plan, warnings)?;
        }
    }
    Ok(())
}

fn plan_remove(
    root: &Path,
    client: SetupClient,
    plan: &mut BTreeMap<PathBuf, FilePlan>,
    warnings: &mut Vec<String>,
    scope: SetupScope,
) -> Result<()> {
    let paths = client_paths(client, scope);
    let orbit = Path::new("orbit");
    let target = PlanTarget { root, scope };

    if let Some(instructions) = paths.instructions {
        plan_section_remove(root, instructions, ORBIT_MARKERS, plan)?;
    }
    if let Some((rule, _)) = paths.rule {
        plan_full_file_remove(root, rule, plan)?;
    }
    if let Some(skill) = paths.skill {
        plan_full_file_remove(root, skill, plan)?;
    }
    if let Some(tracker) = paths.tracker {
        plan_section_remove(root, tracker, ORBIT_MARKERS, plan)?;
    }
    if let Some(triage_labels) = paths.triage_labels {
        plan_section_remove(root, triage_labels, ORBIT_MARKERS, plan)?;
    }
    for guidance in paths.guidance {
        plan_section_remove(root, guidance, MATTPOCOCK_MARKERS, plan)?;
    }
    if paths.overlays {
        for overlay in crate::overlay::ALL {
            plan_full_file_remove(root, &overlay.path(), plan)?;
            if paths.claude_skills {
                plan_skill_link_remove(root, &overlay.name(), plan)?;
            }
        }
    }
    if let Some(hooks) = paths.hooks {
        plan_hooks(root, hooks, None, client.name(), true, plan)?;
    }
    if let Some((relative, kind)) = paths.mcp_json {
        let entry = match kind {
            McpJsonKind::Servers => mcp_servers_entry(orbit),
            McpJsonKind::Opencode => opencode_entry(orbit),
        };
        plan_mcp_json(target, relative, kind, entry, true, plan, warnings)?;
    }
    if let Some(relative) = paths.mcp_toml {
        plan_mcp_toml(target, relative, orbit, Vec::new(), true, plan, warnings)?;
    }
    Ok(())
}

/// The text a section plan builds on: the content an earlier client already
/// planned for `relative`, or the file on disk. Section planning composes so
/// a harness block and the mattpocock block can land in one file during a
/// combined install without tripping `insert_plan`'s conflict check.
fn section_base<'a>(
    plan: &'a BTreeMap<PathBuf, FilePlan>,
    relative: &str,
    existing: &'a Option<String>,
) -> &'a str {
    plan.get(Path::new(relative))
        .and_then(|planned| planned.content.as_deref())
        .or(existing.as_deref())
        .unwrap_or("")
}

fn plan_section(
    root: &Path,
    relative: &str,
    section: &str,
    markers: Markers,
    plan: &mut BTreeMap<PathBuf, FilePlan>,
) -> Result<()> {
    let absolute = root.join(relative);
    let existing = read_optional(&absolute)?;
    let base = section_base(plan, relative, &existing);
    let content = upsert_section(base, section, relative, markers)?;
    let action = match &existing {
        None => Action::Created,
        Some(existing) if existing == &content => Action::Unchanged,
        Some(_) => Action::Updated,
    };
    plan.insert(
        PathBuf::from(relative),
        FilePlan {
            absolute,
            relative: PathBuf::from(relative),
            action,
            content: Some(content),
            warning: None,
            link: None,
        },
    );
    Ok(())
}

/// Install a managed section only when the file is absent or already managed.
/// A hand-written file is reported as skipped instead of gaining a second
/// section; the skip warning names the `expected` headings or markers the
/// skills look up there that the file lacks, so a missing one is visible.
fn plan_section_unless_custom(
    root: &Path,
    relative: &str,
    section: &str,
    expected: &[&str],
    markers: Markers,
    plan: &mut BTreeMap<PathBuf, FilePlan>,
) -> Result<()> {
    let absolute = root.join(relative);
    let existing = read_optional(&absolute)?;
    if let Some(existing) = existing.as_deref()
        && !existing.contains(BEGIN_MARKER)
        && !existing.contains(END_MARKER)
    {
        return insert_plan(
            plan,
            skipped_plan(absolute, PathBuf::from(relative), expected, existing),
        );
    }
    plan_section(root, relative, section, markers, plan)
}

fn skipped_plan(
    absolute: PathBuf,
    relative: PathBuf,
    expected: &[&str],
    existing: &str,
) -> FilePlan {
    let missing: Vec<&str> = expected
        .iter()
        .copied()
        .filter(|heading| !existing.contains(heading))
        .collect();
    let mut warning = format!(
        "{} is not managed by Orbit; leaving it in place",
        relative.display()
    );
    if !missing.is_empty() {
        warning.push_str(&format!(
            " — the skills look up these headings there, which the file lacks: {}",
            missing.join(", ")
        ));
    }
    FilePlan {
        absolute,
        relative,
        action: Action::Skipped,
        content: None,
        warning: Some(warning),
        link: None,
    }
}

fn plan_section_remove(
    root: &Path,
    relative: &str,
    markers: Markers,
    plan: &mut BTreeMap<PathBuf, FilePlan>,
) -> Result<()> {
    let absolute = root.join(relative);
    let existing = read_optional(&absolute)?;
    if existing.is_none() && !plan.contains_key(Path::new(relative)) {
        return Ok(());
    }
    let base = section_base(plan, relative, &existing);
    let (content, changed) = remove_section(base, relative, markers)?;
    if !changed {
        return Ok(());
    }
    if existing.is_none() && content.trim().is_empty() {
        // A prior client planned the file and this removal empties it:
        // nothing to write at all.
        plan.remove(Path::new(relative));
        return Ok(());
    }
    let (action, content) = if content.trim().is_empty() {
        (Action::Removed, None)
    } else {
        (Action::Updated, Some(content))
    };
    plan.insert(
        PathBuf::from(relative),
        FilePlan {
            absolute,
            relative: PathBuf::from(relative),
            action,
            content,
            warning: None,
            link: None,
        },
    );
    Ok(())
}

fn plan_full_file(
    root: &Path,
    relative: &str,
    content: &str,
    plan: &mut BTreeMap<PathBuf, FilePlan>,
) -> Result<()> {
    let absolute = root.join(relative);
    let existing = read_optional(&absolute)?;
    let action = match &existing {
        None => Action::Created,
        Some(existing) if !existing.contains(BEGIN_MARKER) => {
            return Err(OrbitError::config(format!(
                "{relative} exists and is not managed by Orbit; move it or use --print"
            )));
        }
        Some(existing) if existing == content => Action::Unchanged,
        Some(_) => Action::Updated,
    };
    insert_plan(
        plan,
        FilePlan {
            absolute,
            relative: PathBuf::from(relative),
            action,
            content: Some(content.to_string()),
            warning: None,
            link: None,
        },
    )
}

/// Exposes `.agents/skills/<name>` to Claude Code as a relative symlink at
/// `.claude/skills/<name>`. A managed copy (the fallback where symlinks fail)
/// is kept current; anything else at that path is the user's and left alone.
fn plan_skill_link(
    root: &Path,
    name: &str,
    body: &str,
    plan: &mut BTreeMap<PathBuf, FilePlan>,
) -> Result<()> {
    let relative = format!(".claude/skills/{name}");
    let absolute = root.join(&relative);
    let target = skill_link_target(name);
    let (action, warning) = match std::fs::symlink_metadata(&absolute) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (Action::Created, None),
        Err(error) => return Err(OrbitError::io(format!("inspect {relative}"), error)),
        Ok(meta) if meta.file_type().is_symlink() => {
            if std::fs::read_link(&absolute).is_ok_and(|current| current == target) {
                (Action::Unchanged, None)
            } else {
                (
                    Action::Skipped,
                    Some(format!(
                        "{relative} is a symlink Orbit does not manage; left alone"
                    )),
                )
            }
        }
        Ok(_) => {
            let copy = format!("{relative}/SKILL.md");
            if read_optional(&root.join(&copy))?.is_some_and(|text| text.contains(BEGIN_MARKER)) {
                return plan_full_file(root, &copy, body, plan);
            }
            (
                Action::Skipped,
                Some(format!("{relative} is not managed by Orbit; left alone")),
            )
        }
    };
    insert_plan(
        plan,
        FilePlan {
            absolute,
            relative: PathBuf::from(relative),
            action,
            content: Some(body.to_string()),
            warning,
            link: Some(target),
        },
    )
}

fn plan_skill_link_remove(
    root: &Path,
    name: &str,
    plan: &mut BTreeMap<PathBuf, FilePlan>,
) -> Result<()> {
    let relative = format!(".claude/skills/{name}");
    let absolute = root.join(&relative);
    let target = skill_link_target(name);
    if std::fs::read_link(&absolute).is_ok_and(|current| current == target) {
        insert_plan(
            plan,
            FilePlan {
                absolute,
                relative: PathBuf::from(relative),
                action: Action::Removed,
                content: None,
                warning: None,
                link: Some(target),
            },
        )?;
    } else {
        plan_full_file_remove(root, &format!("{relative}/SKILL.md"), plan)?;
    }
    Ok(())
}

fn skill_link_target(name: &str) -> PathBuf {
    Path::new("../../.agents/skills").join(name)
}

/// Symlink `link` to `target`; on failure (Windows without privilege, odd
/// filesystems) write `body` as a real skill directory instead.
fn create_skill_link(link: &Path, target: &Path, body: &str) -> Result<()> {
    if symlink_skill(target, link).is_ok() {
        return Ok(());
    }
    std::fs::create_dir_all(link)
        .map_err(|error| OrbitError::io(format!("create {}", link.display()), error))?;
    crate::atomic::write_atomic(&link.join("SKILL.md"), body.as_bytes(), true)
}

#[cfg(unix)]
fn symlink_skill(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(not(unix))]
fn symlink_skill(_target: &Path, _link: &Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

fn plan_full_file_remove(
    root: &Path,
    relative: &str,
    plan: &mut BTreeMap<PathBuf, FilePlan>,
) -> Result<()> {
    let absolute = root.join(relative);
    let Some(existing) = read_optional(&absolute)? else {
        return Ok(());
    };
    if existing.contains(BEGIN_MARKER) {
        insert_plan(
            plan,
            FilePlan {
                absolute,
                relative: PathBuf::from(relative),
                action: Action::Removed,
                content: None,
                warning: None,
                link: None,
            },
        )?;
    } else {
        insert_plan(
            plan,
            skipped_plan(absolute, PathBuf::from(relative), &[], &existing),
        )?;
    }
    Ok(())
}

fn plan_hooks(
    root: &Path,
    hooks: HooksPath,
    bin: Option<&Path>,
    agent: &str,
    remove: bool,
    plan: &mut BTreeMap<PathBuf, FilePlan>,
) -> Result<()> {
    let relative = hooks.relative;
    let absolute = root.join(relative);
    let existing = read_optional(&absolute)?;
    let mut value: Value = match &existing {
        Some(content) => serde_json::from_str(content)
            .map_err(|error| OrbitError::config(format!("invalid {relative}: {error}")))?,
        None => json!({}),
    };

    let changed = if remove {
        remove_orbit_hook(&mut value, hooks.nested, relative)?
    } else {
        let bin = bin.ok_or_else(|| OrbitError::config("hooks require a resolved Orbit binary"))?;
        add_orbit_hook(&mut value, bin, agent, hooks.nested, relative)?
    };
    if !changed {
        return Ok(());
    }

    let content = format!(
        "{}\n",
        serde_json::to_string_pretty(&value)
            .map_err(|error| OrbitError::config(format!("serialize settings.json: {error}")))?
    );
    let empty = value.as_object().is_some_and(|object| object.is_empty());
    let action = if existing.is_none() {
        Action::Created
    } else if remove && empty {
        Action::Removed
    } else {
        Action::Updated
    };
    let content = if action == Action::Removed {
        None
    } else {
        Some(content)
    };
    insert_plan(
        plan,
        FilePlan {
            absolute,
            relative: PathBuf::from(relative),
            action,
            content,
            warning: None,
            link: None,
        },
    )
}

fn mcp_args() -> Vec<String> {
    vec!["mcp".to_string()]
}

fn mcp_servers_entry(bin: &Path) -> Value {
    json!({
        "command": bin.to_string_lossy(),
        "args": mcp_args()
    })
}

fn opencode_entry(bin: &Path) -> Value {
    let mut command = vec![bin.to_string_lossy().to_string()];
    command.extend(mcp_args());
    json!({
        "type": "local",
        "command": command
    })
}

fn plan_mcp_json(
    target: PlanTarget<'_>,
    relative: &str,
    kind: McpJsonKind,
    entry: Value,
    remove: bool,
    plan: &mut BTreeMap<PathBuf, FilePlan>,
    warnings: &mut Vec<String>,
) -> Result<()> {
    let PlanTarget { root, scope } = target;
    let layout = kind.layout();
    let container_path = layout.container_path;
    let absolute = root.join(relative);
    let existing = read_optional(&absolute)?;
    let mut value: Value = match &existing {
        Some(content) => serde_json::from_str(content)
            .map_err(|error| OrbitError::config(format!("invalid {relative}: {error}")))?,
        None => json!({}),
    };
    let object = value
        .as_object_mut()
        .ok_or_else(|| OrbitError::config(format!("{relative} must contain a JSON object")))?;

    let mut changed = false;
    let mut warning = None;
    let absolute_command =
        entry_command(&entry).is_some_and(|command| Path::new(command).is_absolute());

    if remove {
        for path in std::iter::once(container_path).chain(layout.legacy_container_path) {
            if let Some(container_value) = nested_object_mut(object, path)
                && let Some(existing_entry) = container_value.get("orbit")
            {
                if is_orbit_mcp_entry(existing_entry) {
                    container_value.remove("orbit");
                    changed = true;
                } else {
                    warning = Some(format!(
                        "{relative} has an unrelated `orbit` server; leaving it"
                    ));
                }
            }
        }
        prune_empty_object_path(object, container_path);
    } else {
        if existing.is_none()
            && let Some(schema) = layout.schema
        {
            object.insert("$schema".to_string(), json!(schema));
        }
        if let Some(legacy_path) = layout.legacy_container_path
            && let Some(legacy) = nested_object_mut(object, legacy_path)
        {
            match legacy.get("orbit").cloned() {
                Some(legacy_entry) if is_orbit_mcp_entry(&legacy_entry) => {
                    legacy.remove("orbit");
                    changed = true;
                }
                Some(_) => {
                    return Err(OrbitError::config(format!(
                        "{relative} already has an `orbit` server that Orbit does not manage; move it first"
                    )));
                }
                None => {}
            }
        }
        let container_value = ensure_nested_object_mut(object, container_path, relative)?;

        let existing_entry = container_value.get("orbit").cloned();
        match existing_entry {
            Some(existing_entry) if existing_entry == entry => {}
            Some(existing_entry) if is_orbit_mcp_entry(&existing_entry) => {
                container_value.insert("orbit".to_string(), entry);
                changed = true;
            }
            Some(_) => {
                return Err(OrbitError::config(format!(
                    "{relative} already has an `orbit` server that Orbit does not manage; move it first"
                )));
            }
            None => {
                container_value.insert("orbit".to_string(), entry);
                changed = true;
            }
        }
    }

    if !remove
        && scope == SetupScope::Project
        && absolute_command
        && crate::git::is_git_tracked(root, relative)
    {
        warnings.push(format!(
            "{relative} is tracked by git and will contain a machine-specific MCP command; keep it untracked or pass `--mcp-bin orbit` for a portable config"
        ));
    }
    if let Some(warning) = warning {
        warnings.push(warning);
    }
    if !changed {
        if existing.is_some() {
            return insert_plan(
                plan,
                FilePlan {
                    absolute,
                    relative: PathBuf::from(relative),
                    action: Action::Unchanged,
                    content: None,
                    warning: None,
                    link: None,
                },
            );
        }
        return Ok(());
    }

    let empty = value.as_object().is_some_and(|object| {
        object.is_empty() || (object.len() == 1 && object.contains_key("$schema"))
    });
    let action = if existing.is_none() {
        Action::Created
    } else if empty {
        Action::Removed
    } else {
        Action::Updated
    };
    let content = if action == Action::Removed {
        None
    } else {
        Some(format!(
            "{}\n",
            serde_json::to_string_pretty(&value).map_err(|error| {
                OrbitError::config(format!("serialize {relative}: {error}"))
            })?
        ))
    };

    insert_plan(
        plan,
        FilePlan {
            absolute,
            relative: PathBuf::from(relative),
            action,
            content,
            warning: None,
            link: None,
        },
    )
}

fn plan_mcp_toml(
    target: PlanTarget<'_>,
    relative: &str,
    bin: &Path,
    args: Vec<String>,
    remove: bool,
    plan: &mut BTreeMap<PathBuf, FilePlan>,
    warnings: &mut Vec<String>,
) -> Result<()> {
    let PlanTarget { root, scope } = target;
    let absolute = root.join(relative);
    let existing = read_optional(&absolute)?;
    let mut value: toml::Value = match &existing {
        Some(content) => toml::from_str(content)
            .map_err(|error| OrbitError::config(format!("invalid {relative}: {error}")))?,
        None => toml::Value::Table(toml::Table::new()),
    };
    let table = value
        .as_table_mut()
        .ok_or_else(|| OrbitError::config(format!("{relative} must contain a TOML table")))?;

    let mut changed = false;
    let mut warning = None;

    if remove {
        if let Some(servers) = table
            .get_mut("mcp_servers")
            .and_then(toml::Value::as_table_mut)
        {
            if let Some(existing_entry) = servers.get("orbit") {
                if is_orbit_toml_entry(existing_entry) {
                    servers.remove("orbit");
                    changed = true;
                } else {
                    warning = Some(format!(
                        "{relative} has an unrelated `orbit` server; leaving it"
                    ));
                }
            }
            if servers.is_empty() {
                table.remove("mcp_servers");
            }
        }
    } else {
        if !table.contains_key("mcp_servers") {
            table.insert(
                "mcp_servers".to_string(),
                toml::Value::Table(toml::Table::new()),
            );
        }
        let servers = table
            .get_mut("mcp_servers")
            .and_then(toml::Value::as_table_mut)
            .ok_or_else(|| {
                OrbitError::config(format!("{relative} `mcp_servers` must be a table"))
            })?;
        let expected = toml_mcp_entry(bin, &args);
        let existing_entry = servers.get("orbit").cloned();
        match existing_entry {
            Some(existing_entry) if existing_entry == expected => {}
            Some(existing_entry) if is_orbit_toml_entry(&existing_entry) => {
                servers.insert("orbit".to_string(), expected);
                changed = true;
            }
            Some(_) => {
                return Err(OrbitError::config(format!(
                    "{relative} already has an `orbit` server that Orbit does not manage; move it first"
                )));
            }
            None => {
                servers.insert("orbit".to_string(), expected);
                changed = true;
            }
        }
    }

    if !remove
        && scope == SetupScope::Project
        && bin.is_absolute()
        && crate::git::is_git_tracked(root, relative)
    {
        warnings.push(format!(
            "{relative} is tracked by git and will contain a machine-specific MCP command; keep it untracked or pass `--mcp-bin orbit` for a portable config"
        ));
    }
    if let Some(warning) = warning {
        warnings.push(warning);
    }
    if !changed {
        if existing.is_some() {
            return insert_plan(
                plan,
                FilePlan {
                    absolute,
                    relative: PathBuf::from(relative),
                    action: Action::Unchanged,
                    content: None,
                    warning: None,
                    link: None,
                },
            );
        }
        return Ok(());
    }

    let empty = value.as_table().is_some_and(|table| table.is_empty());
    let action = if existing.is_none() {
        Action::Created
    } else if empty {
        Action::Removed
    } else {
        Action::Updated
    };
    let content = if action == Action::Removed {
        None
    } else {
        Some(
            toml::to_string_pretty(&value)
                .map_err(|error| OrbitError::config(format!("serialize {relative}: {error}")))?,
        )
    };

    insert_plan(
        plan,
        FilePlan {
            absolute,
            relative: PathBuf::from(relative),
            action,
            content,
            warning: None,
            link: None,
        },
    )
}

fn toml_mcp_entry(bin: &Path, args: &[String]) -> toml::Value {
    let mut table = toml::Table::new();
    table.insert(
        "command".to_string(),
        toml::Value::String(bin.to_string_lossy().to_string()),
    );
    table.insert(
        "args".to_string(),
        toml::Value::Array(args.iter().cloned().map(toml::Value::String).collect()),
    );
    toml::Value::Table(table)
}

fn entry_command(entry: &Value) -> Option<&str> {
    entry.get("command").and_then(Value::as_str).or_else(|| {
        entry
            .get("command")
            .and_then(Value::as_array)
            .and_then(|command| command.first())
            .and_then(Value::as_str)
    })
}

fn is_orbit_mcp_entry(entry: &Value) -> bool {
    let command_is_orbit = entry
        .get("command")
        .and_then(Value::as_str)
        .is_some_and(is_orbit_command)
        || entry
            .get("command")
            .and_then(Value::as_array)
            .and_then(|command| command.first())
            .and_then(Value::as_str)
            .is_some_and(is_orbit_command);

    let has_mcp = entry
        .get("args")
        .and_then(Value::as_array)
        .is_some_and(|args| args.iter().any(|arg| arg.as_str() == Some("mcp")))
        || entry
            .get("command")
            .and_then(Value::as_array)
            .is_some_and(|command| command.iter().any(|arg| arg.as_str() == Some("mcp")));

    command_is_orbit && has_mcp
}

fn is_orbit_toml_entry(entry: &toml::Value) -> bool {
    let command_is_orbit = entry
        .get("command")
        .and_then(toml::Value::as_str)
        .is_some_and(is_orbit_command);
    let has_mcp = entry
        .get("args")
        .and_then(toml::Value::as_array)
        .is_some_and(|args| args.iter().any(|arg| arg.as_str() == Some("mcp")));
    command_is_orbit && has_mcp
}

pub(crate) fn is_orbit_command(command: &str) -> bool {
    if command == "orbit" || command == "orbit.exe" {
        return true;
    }
    let Some(name) = Path::new(command)
        .file_name()
        .and_then(|name| name.to_str())
    else {
        return false;
    };
    #[cfg(windows)]
    {
        name.eq_ignore_ascii_case("orbit") || name.eq_ignore_ascii_case("orbit.exe")
    }
    #[cfg(not(windows))]
    {
        name == "orbit" || name == "orbit.exe"
    }
}

pub(crate) fn is_portable_mcp_bin(path: &Path) -> bool {
    path.components().count() == 1 && is_orbit_command(&path.to_string_lossy())
}

pub(crate) fn configured_mcp_bin(portable: bool, explicit: Option<&Path>) -> Result<PathBuf> {
    if portable {
        Ok(PathBuf::from("orbit"))
    } else {
        resolve_mcp_bin(explicit)
    }
}

pub(crate) fn configured_hook_bin(explicit: Option<&Path>) -> Result<PathBuf> {
    let resolved = resolve_mcp_bin(explicit)?;
    if is_portable_mcp_bin(&resolved) {
        resolve_mcp_bin(None)
    } else {
        Ok(resolved)
    }
}

pub(crate) fn resolve_mcp_bin(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = explicit {
        if path.components().count() == 1 {
            if !is_orbit_command(&path.to_string_lossy()) {
                return Err(OrbitError::config(
                    "`--mcp-bin` must name `orbit` or `orbit.exe`",
                ));
            }
            return Ok(path.to_path_buf());
        }
        let absolute = absolute_executable(path)?;
        if !is_orbit_command(&absolute.to_string_lossy()) {
            return Err(OrbitError::config(
                "`--mcp-bin` must point to an executable named `orbit` or `orbit.exe`",
            ));
        }
        reject_ephemeral(&absolute)?;
        return Ok(absolute);
    }

    if let Some(arg0) = std::env::args_os().next().map(PathBuf::from)
        && arg0.components().count() > 1
    {
        let absolute = absolute_executable(&arg0)?;
        if !is_orbit_command(&absolute.to_string_lossy()) {
            return Err(OrbitError::config(format!(
                "the running executable is named `{}`; rename it to `orbit` or pass `--mcp-bin`",
                absolute
                    .file_name()
                    .map(|name| name.to_string_lossy())
                    .unwrap_or_default()
            )));
        }
        reject_ephemeral(&absolute)?;
        return Ok(absolute);
    }

    if let Some(found) = find_on_path(binary_name()) {
        reject_ephemeral(&found)?;
        return Ok(found);
    }

    let current = std::env::current_exe()
        .map_err(|error| OrbitError::io("resolve the orbit executable", error))?;
    if !is_executable(&current) {
        return Err(OrbitError::config(format!(
            "the running executable is not accessible: {}",
            current.display()
        )));
    }
    reject_ephemeral(&current)?;
    Ok(current)
}

fn reject_ephemeral(path: &Path) -> Result<()> {
    let in_npx_cache = path
        .components()
        .any(|component| component.as_os_str() == "_npx");
    #[cfg(unix)]
    let temp_roots = [
        std::env::temp_dir(),
        PathBuf::from("/tmp"),
        PathBuf::from("/private/tmp"),
        PathBuf::from("/var/tmp"),
        PathBuf::from("/private/var/tmp"),
    ];
    #[cfg(not(unix))]
    let temp_roots = [std::env::temp_dir()];
    let in_temp = temp_roots.iter().any(|root| path.starts_with(root));
    if in_npx_cache || in_temp {
        return Err(OrbitError::new(
            code::EPHEMERAL_BIN,
            format!(
                "refusing to record the ephemeral path {}; run `npm install -g @rcmendes/orbit` or pass `--mcp-bin orbit`",
                path.display()
            ),
        ));
    }
    Ok(())
}

fn absolute_executable(path: &Path) -> Result<PathBuf> {
    let absolute = std::path::absolute(path)
        .map_err(|error| OrbitError::io(format!("resolve {}", path.display()), error))?;
    if !is_executable(&absolute) {
        return Err(OrbitError::config(format!(
            "{} is not an executable file",
            absolute.display()
        )));
    }
    Ok(absolute)
}

pub(crate) fn find_on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = if dir.as_os_str().is_empty() {
            PathBuf::from(name)
        } else {
            dir.join(name)
        };
        let Ok(absolute) = std::path::absolute(&candidate) else {
            continue;
        };
        if is_executable(&absolute) {
            return Some(absolute);
        }
    }
    None
}

fn binary_name() -> &'static str {
    if cfg!(windows) { "orbit.exe" } else { "orbit" }
}

fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        metadata.is_file()
    }
}

fn is_build_artifact(path: &Path) -> bool {
    let mut components = path.components().peekable();
    while let Some(component) = components.next() {
        if component.as_os_str() == "target"
            && let Some(next) = components.peek()
            && (next.as_os_str() == "debug" || next.as_os_str() == "release")
        {
            return true;
        }
    }
    false
}

fn insert_plan(plan: &mut BTreeMap<PathBuf, FilePlan>, file: FilePlan) -> Result<()> {
    if let Some(existing) = plan.get(&file.relative) {
        if existing.action != file.action || existing.content != file.content {
            return Err(OrbitError::config(format!(
                "setup produced conflicting plans for {}",
                file.relative.display()
            )));
        }
    } else {
        plan.insert(file.relative.clone(), file);
    }
    Ok(())
}

fn apply_plan(plan: BTreeMap<PathBuf, FilePlan>) -> Result<Vec<FileOutcome>> {
    let mut results = Vec::new();
    for file in plan.into_values() {
        match file.action {
            Action::Created if file.link.is_some() => {
                if let Some(parent) = file.absolute.parent() {
                    std::fs::create_dir_all(parent).map_err(|error| {
                        OrbitError::io(format!("create {}", parent.display()), error)
                    })?;
                }
                let target = file.link.as_deref().unwrap_or(Path::new(""));
                create_skill_link(
                    &file.absolute,
                    target,
                    file.content.as_deref().unwrap_or(""),
                )?;
            }
            Action::Created | Action::Updated => {
                if let Some(content) = &file.content {
                    if let Some(parent) = file.absolute.parent() {
                        std::fs::create_dir_all(parent).map_err(|error| {
                            OrbitError::io(format!("create {}", parent.display()), error)
                        })?;
                    }
                    let target = follow_symlink(&file.absolute);
                    crate::atomic::write_atomic(&target, content.as_bytes(), true)?;
                }
            }
            Action::Removed => match std::fs::remove_file(&file.absolute) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(OrbitError::io(
                        format!("remove {}", file.absolute.display()),
                        error,
                    ));
                }
            },
            Action::Unchanged | Action::Skipped => {}
        }
        results.push(FileOutcome::from(file));
    }
    Ok(results)
}

fn follow_symlink(path: &Path) -> PathBuf {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return path.to_path_buf();
    };
    if !metadata.file_type().is_symlink() {
        return path.to_path_buf();
    }
    let Ok(target) = std::fs::read_link(path) else {
        return path.to_path_buf();
    };
    if target.is_absolute() {
        target
    } else {
        path.parent()
            .map(|parent| parent.join(&target))
            .unwrap_or(target)
    }
}

fn read_optional(path: &Path) -> Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(content) => Ok(Some(content)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(OrbitError::io(format!("read {}", path.display()), error)),
    }
}

fn upsert_section(
    existing: &str,
    section: &str,
    relative: &str,
    markers: Markers,
) -> Result<String> {
    let begin = existing.find(markers.begin);
    let end = existing.find(markers.end);
    match (begin, end) {
        (Some(begin), Some(end)) if end > begin => {
            let end = end + markers.end.len();
            let before = existing[..begin].trim_end_matches('\n');
            let after = existing[end..]
                .trim_start_matches('\n')
                .trim_end_matches('\n');
            let mut result = String::new();
            if !before.is_empty() {
                result.push_str(before);
                result.push_str("\n\n");
            }
            result.push_str(section);
            if !after.is_empty() {
                result.push_str("\n\n");
                result.push_str(after);
            }
            result.push('\n');
            Ok(result)
        }
        (None, None) => {
            let trimmed = existing.trim_end_matches('\n');
            if trimmed.is_empty() {
                Ok(format!("{section}\n"))
            } else {
                Ok(format!("{trimmed}\n\n{section}\n"))
            }
        }
        _ => Err(OrbitError::config(format!(
            "{relative} has an incomplete Orbit managed section"
        ))),
    }
}

fn remove_section(existing: &str, relative: &str, markers: Markers) -> Result<(String, bool)> {
    let begin = existing.find(markers.begin);
    let end = existing.find(markers.end);
    match (begin, end) {
        (Some(begin), Some(end)) if end > begin => {
            let end = end + markers.end.len();
            let before = existing[..begin].trim_end_matches('\n');
            let after = existing[end..].trim_start_matches('\n');
            let mut result = String::new();
            if !before.is_empty() {
                result.push_str(before);
                result.push('\n');
            }
            if !after.is_empty() {
                result.push_str(after);
                result.push('\n');
            }
            Ok((result, true))
        }
        (None, None) => Ok((existing.to_string(), false)),
        _ => Err(OrbitError::config(format!(
            "{relative} has an incomplete Orbit managed section"
        ))),
    }
}

fn add_orbit_hook(
    value: &mut Value,
    bin: &Path,
    agent: &str,
    nested: bool,
    relative: &str,
) -> Result<bool> {
    let desired = hook_command(bin, agent);
    {
        let object = value
            .as_object()
            .ok_or_else(|| OrbitError::config(format!("{relative} must contain a JSON object")))?;
        let events = if nested {
            object.get("hooks").and_then(Value::as_object)
        } else {
            Some(object)
        };
        if let Some(groups) = events
            .and_then(|events| events.get("SessionStart"))
            .and_then(Value::as_array)
            && groups.iter().any(|group| {
                group
                    .get("hooks")
                    .and_then(Value::as_array)
                    .is_some_and(|handlers| {
                        handlers.iter().any(|handler| {
                            handler.get("command").and_then(Value::as_str) == Some(desired.as_str())
                        })
                    })
            })
        {
            return Ok(false);
        }
    }

    // Migrate away from a bare `orbit` command or a previous binary path.
    remove_orbit_hook(value, nested, relative)?;

    let object = value
        .as_object_mut()
        .ok_or_else(|| OrbitError::config(format!("{relative} must contain a JSON object")))?;
    let events = if nested {
        object
            .entry("hooks")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or_else(|| OrbitError::config(format!("{relative} hooks must be an object")))?
    } else {
        object
    };
    let event_path = if nested {
        "hooks.SessionStart"
    } else {
        "SessionStart"
    };
    let session_start = events
        .entry("SessionStart")
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or_else(|| OrbitError::config(format!("{relative} {event_path} must be an array")))?;

    session_start.push(json!({
        "matcher": "",
        "hooks": [
            { "type": "command", "command": desired }
        ]
    }));
    Ok(true)
}

fn hook_command(bin: &Path, agent: &str) -> String {
    let rendered = bin.to_string_lossy();
    let rendered = if rendered.contains(' ') {
        format!("\"{rendered}\"")
    } else {
        rendered.to_string()
    };
    format!("{rendered} prime --hook-json --by {agent}")
}

fn remove_orbit_hook(value: &mut Value, nested: bool, relative: &str) -> Result<bool> {
    let object = value
        .as_object_mut()
        .ok_or_else(|| OrbitError::config(format!("{relative} must contain a JSON object")))?;
    let (changed, remove_hooks_key) = {
        let events = if nested {
            match object.get_mut("hooks").and_then(Value::as_object_mut) {
                Some(events) => events,
                None => return Ok(false),
            }
        } else {
            &mut *object
        };
        let Some(session_start) = events.get_mut("SessionStart").and_then(Value::as_array_mut)
        else {
            return Ok(false);
        };

        let mut changed = false;
        session_start.retain_mut(|group| {
            let Some(handlers) = group.get_mut("hooks").and_then(Value::as_array_mut) else {
                return true;
            };
            let before = handlers.len();
            handlers.retain(|handler| !is_orbit_hook(handler));
            if handlers.len() != before {
                changed = true;
            }
            !handlers.is_empty()
        });

        if session_start.is_empty() {
            events.remove("SessionStart");
        }
        (changed, nested && events.is_empty())
    };
    if remove_hooks_key {
        object.remove("hooks");
    }
    Ok(changed)
}

fn is_orbit_hook(handler: &Value) -> bool {
    let Some(command) = handler.get("command").and_then(Value::as_str) else {
        return false;
    };
    let Some((binary, args)) = command.split_once(" prime --hook-json") else {
        return false;
    };
    if !args.starts_with(" --by") {
        return false;
    }
    Path::new(binary.trim_matches('"'))
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == "orbit" || name == "orbit.exe")
}

/// The `orbit list` bullet shared by the managed agent sections. Remote
/// Tracker material — the `ISSUE` column and the link filters — is only
/// documented when the Board can actually show it.
fn list_guidance(remote_details: bool) -> &'static str {
    if remote_details {
        "- `orbit list` prints a table for humans; the `ISSUE` column is `-` for a Local Task, `#N` for a Linked Task, and `~#N` for detached provenance. Filter with `--linked` or `--local`; parse `--json` in automation. `orbit ready`, `orbit search`, `orbit digest`, and `orbit tree` print compact summary lines; `list`/`search` page with `--limit`/`--cursor`."
    } else {
        "- `orbit list` prints a table for humans; parse `--json` in automation. `orbit ready`, `orbit search`, `orbit digest`, and `orbit tree` print compact summary lines; `list`/`search` page with `--limit`/`--cursor`."
    }
}

fn workflow_section(remote_details: bool) -> String {
    let list = list_guidance(remote_details);
    format!(
        "{BEGIN_MARKER}
## Orbit issue tracking

Orbit is the issue tracker for this project. Use the `orbit` CLI; never edit task files or YAML frontmatter directly.

From any member Repository, these commands resolve the shared Board across the Git boundary. Issues, dependencies, and claims are shared across its Repositories.

- `orbit ready --claim --by <agent>` claims the highest-priority ready Issue atomically.
- `orbit claim <id> --by <agent> --worktree` claims one Issue and creates `.worktrees/<id>` on `ticket/<id>` in the Issue's Repository; `--base <ref>` starts the branch at that ref, for example a spec's integration branch.
- `orbit assign <id> --to <name>` assigns an Issue to a person or agent without a lease.
- `orbit heartbeat <id> --by <agent>` extends the lease while you work.
- `orbit checkpoint <id> --by <agent> --progress \"...\" [--next \"...\"] [--blocker \"...\"]` records a handoff that survives release and takeover.
{COMPLETION_LINE}
- `orbit add \"title\" -p high` creates work; `orbit depend <id> <dep-id>` adds a blocker.
- `orbit add \"title\" --parent <id>` creates a child Issue. Issue types and the parent hierarchy are configured per Board under `board.types` and `board.hierarchy` (default: `epic` above `story`/`task`/`bug` above `sub-task`); a child must sit below its parent in the hierarchy, `--parent` without `--type` files a `sub-task`, and the parent waits for every descendant to resolve.
- Never use `done --force` or `cancel --force` on a parent with open sub-issues; it cancels them.
- Use `--type epic` or `--exclude-type epic` on `orbit ready` or `orbit list` to find or skip spec/epic containers. `--exclude-label epic` remains for legacy boards.
- Use `orbit tree <id>` to inspect one epic/spec with its sub-issues and blockers.
- Inside a member Repository, `orbit ready` and `orbit list` scope to it plus Board-wide Issues; `--all` widens to the whole Board.
- `orbit depend <id> <dep-id>` links work; cycles and unfinished dependencies are rejected.
- `orbit show <id>` reads the full body and acceptance criteria.
- Use `orbit label add/remove` for triage labels and `orbit comment add/list` for durable notes.
- `orbit batch --file plan.json` applies many changes in one commit, all or none; per-operation `key`/`if_version` make retries safe.
- Pass `--if-version <updated_at>` (from `orbit show`) on a mutation to fail with a retryable `VERSION_CONFLICT` on stale reads, and `--idempotency-key <key>` so a retry returns the first result instead of reapplying.
- Run `orbit prime` at session start for ready work, stale claims, and counts.
{list}

Parse the JSON envelope: `ok`, `data`, `error.code`, and `error.retryable`. If a command returns `LOCKED`, retry after a short backoff. Never infer state from prose.
{END_MARKER}"
    )
}

fn cursor_rule(remote_details: bool) -> String {
    format!(
        "---
description: \"Orbit issue tracker workflow\"
globs: [\"**/*\"]
alwaysApply: true
---

{}
",
        workflow_section(remote_details)
    )
}

fn devin_rule(remote_details: bool) -> String {
    format!(
        "---
description: \"Orbit issue tracker workflow\"
trigger: always_on
---

{}
",
        workflow_section(remote_details)
    )
}

fn skill_file(remote_details: bool) -> String {
    format!(
        "---
name: orbit
description: \"Use the Orbit CLI to claim, track, and complete tasks in this repository. Trigger when the user asks what to work on, asks to create or update a task, or starts a multi-step implementation.\"
---

{}
",
        workflow_section(remote_details)
    )
}

/// The built-in profile `orbit setup mattpocock` applies; the `docs/agents/`
/// guides are generated from its vocabulary, so editing the profile TOML in
/// `src/profile.rs` changes what setup writes.
fn mattpocock_profile() -> crate::profile::Profile {
    crate::profile::builtin("mattpocock").expect("the mattpocock profile ships with orbit")
}

/// The profile's `[workflow]` section resolved against this binary, when it
/// defines one.
fn mattpocock_workflow(profile: &crate::profile::Profile) -> Option<crate::workflow::Workflow> {
    crate::workflow::Workflow::from_config(&crate::board::Config {
        workflow: profile.workflow.clone().unwrap_or_default(),
        ..crate::board::Config::default()
    })
    .ok()
}

/// The Orbit status a triage role maps to under the profile, when the
/// profile's `vocabulary.status` table names one.
fn profile_role_status<'a>(profile: &'a crate::profile::Profile, role: &str) -> Option<&'a str> {
    profile
        .vocabulary
        .get("status")
        .and_then(|map| map.get(role))
        .map(String::as_str)
}

/// The headings the upstream mattpocock skills look up in
/// `docs/agents/issue-tracker.md`. A rename upstream must break a test, not
/// silently break the skills — `mattpocock_section_generates_every_upstream_heading`
/// asserts each of these appears in the generated document.
const UPSTREAM_TRACKER_HEADINGS: &[&str] = &[
    "## Conventions",
    "## When a skill says \"publish to the issue tracker\"",
    "## When a skill says \"fetch the relevant ticket\"",
    "## Wayfinding operations",
];

/// The markers the upstream skills look up in `docs/agents/triage-labels.md`:
/// the upstream column names for the role mapping table.
const UPSTREAM_TRIAGE_LABEL_COLUMNS: &[&str] =
    &["Label in mattpocock/skills", "Label in our tracker"];

fn mattpocock_section(remote_details: bool) -> String {
    let list = list_guidance(remote_details);
    let profile = mattpocock_profile();
    let workflow = mattpocock_workflow(&profile);
    let ready = workflow
        .as_ref()
        .and_then(|workflow| workflow.ready_status().map(str::to_string))
        .unwrap_or_else(|| "Ready".to_string());
    let initial = profile
        .workflow
        .as_ref()
        .and_then(|section| section.initial.clone())
        .unwrap_or_else(|| "Triage".to_string());
    format!(
        "{BEGIN_MARKER}
## Orbit

We use Orbit, a Git-native issue tracker for coding agents. Issues live as Markdown on the board and are served by the `orbit` CLI; the board is shared by every Git worktree. This repository applies the `mattpocock` profile: the five triage roles are workflow statuses and transitions, not labels — see `docs/agents/triage-labels.md` for the mapping.

- To find actionable work, run `orbit ready --json` and parse `data.issues`. Only Issues in the `{ready}` status appear there.
- To take work, run `orbit ready --claim --by <agent>` or `orbit claim <ID> --by <agent>`.
- To claim a known Issue and prepare its worktree, run `orbit claim <ID> --by <agent> --worktree`; it creates or reuses `.worktrees/<ID>` on `ticket/<ID>` in the Issue's Repository, and `--base <ref>` starts the branch at that ref (for example a spec's integration branch). If preparation fails after claiming, `CLAIM_WORKTREE_FAILED` means the claim remains active; fix the cause and retry.
- To hand off work, run `orbit checkpoint <ID> --by <agent> --progress \"...\" --next \"...\"`; the record survives release and takeover, and never affects readiness.
- Triage state moves with `orbit transition <ID> <role>`: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, and `wontfix`. `ready-for-human` work is assigned to a person with `orbit assign <ID> --to <name>` (assignee kind `human`), which takes it out of the agent queue.
- Closing an Issue as `wontfix` instead runs `orbit transition <ID> wontfix`, which records resolution `Won't Do`; `orbit reopen <ID>` returns it to the initial status.
- `type` is a Board-configured Issue type. This profile maps the `bug` category to type `bug` and `enhancement` to type `story`; pass `--type` on `orbit add` or `orbit update` rather than adding category labels.
- To label work, use `orbit label add <ID> <label>...` and `orbit label remove <ID> <label>...`; filter with `orbit list --label <label>` or `orbit list --unlabeled`. Labels are free-form metadata — triage state is a status, not a label.
- Never edit task frontmatter directly; that bypasses dependency validation, leases, and the write lock.
- Use `orbit show <ID>` to read acceptance criteria.
- Never use `done --force` or `cancel --force` on a parent with open sub-issues; it cancels them.
- Use `--type epic` or `--exclude-type epic` on `orbit ready` or `orbit list` to find or skip spec/epic containers. `--exclude-label epic` remains for legacy boards.
- Use `orbit tree <id>` to inspect one epic/spec with its sub-issues and blockers.
- Inside a member Repository, `orbit ready` and `orbit list` scope to it plus Board-wide Issues; `--all` widens to the whole Board.
{list}

## Conventions

- **Create:** `orbit add \"Title\" -p high`. New Issues start in `{initial}`.
- **Read:** `orbit show <ID> --json` returns the full Issue — body, labels, parent, dependents, and comments.
- **List:** `orbit list --json` for the board, `orbit ready --json` for claimable work.
- **Sub-issue:** `orbit add \"Title\" --parent <PARENT_ID>` files a child Issue; the parent waits for every descendant to resolve.
- **Blocking:** `orbit depend <ID> <DEP-ID>` adds a blocker. Use it only for real blockers — never for parentage; `--parent` does that.
- **Count open blockers:** `orbit tree <ID>` lists an Issue's sub-issues and blockers; `orbit ready --json` reports `blocking` per Issue.
- **Comment:** `orbit comment add <ID> --body \"...\" --by <agent>` and `orbit comment list <ID>`.
- **Close:** `orbit done <ID> --by <agent> --comment \"...\"` or `orbit cancel <ID> --by <agent>`; the note is recorded with the status change. Work closes through `orbit done`, not through PRs.

## When a skill says \"publish to the issue tracker\"

Use this layout whenever pending work becomes Orbit tickets: when a skill publishes a breakdown, and when a prompt asks to turn a plan, review findings, or follow-ups into tasks. It is the layout the `orbit-to-tickets` overlay publishes and the one `orbit-implement-spec` reads.

- Spec parent: every ticket is a sub-issue of one spec Issue with `type: epic` — the existing source Issue, or a new one in the same plan.
- Ticket: one `add` per ticket with a stable Source Key (`<spec-key>:<slug>`), the member `repository` it lands in, the spec as `parent`, and a Markdown body with testable acceptance criteria.
- Blocking edge: one `depend` per real blocker, including edges across Repositories. Never use `depend` for parentage.
- Ready: one `transition` to `ready-for-agent` per ticket; a ticket left in `{initial}` never reaches `orbit ready`.

Write the plan to `plan.json`, blockers first. When the spec already exists, drop its `add` and use its id as `parent`:

```json
{{\"operations\": [
  {{\"op\": \"add\", \"key\": \"<spec-key>\", \"title\": \"<spec title>\", \"type\": \"epic\", \"body\": \"<scope and decisions>\"}},
  {{\"op\": \"add\", \"key\": \"<spec-key>:<slug-a>\", \"title\": \"<ticket A>\", \"parent\": \"key:<spec-key>\", \"repository\": \"<repository>\", \"body\": \"<acceptance criteria>\"}},
  {{\"op\": \"add\", \"key\": \"<spec-key>:<slug-b>\", \"title\": \"<ticket B>\", \"parent\": \"key:<spec-key>\", \"repository\": \"<repository>\", \"body\": \"<acceptance criteria>\"}},
  {{\"op\": \"depend\", \"id\": \"key:<spec-key>:<slug-b>\", \"on\": \"key:<spec-key>:<slug-a>\"}},
  {{\"op\": \"transition\", \"id\": \"key:<spec-key>:<slug-a>\", \"name\": \"ready-for-agent\"}},
  {{\"op\": \"transition\", \"id\": \"key:<spec-key>:<slug-b>\", \"name\": \"ready-for-agent\"}}
]}}
```

```bash
orbit batch --file plan.json --dry-run --json
orbit batch --file plan.json --json
```

Show the dry run to the user and write nothing until they approve it. The batch is all-or-none and lands as one commit; `data.keys` maps each Source Key to its Issue id. After a failure, re-run the same file: Source Keys match the tickets already created, so the retry adds no duplicates.

One standalone ticket that belongs to no spec may skip the plan:

```bash
orbit add \"<title>\" -p high --body-file - --json
orbit transition <ID> ready-for-agent
```

Feed the Markdown body on stdin. When a single ticket belongs to a spec, add `--parent <spec-id> --source-key <spec-key>:<slug>`. `orbit add` records the Repository it runs in; run it there, or fix it with `orbit update <ID> --repository <name>`. Add a blocker with `orbit depend <dependent-id> <blocker-id>`.

Without `batch`: when `orbit capabilities --json` does not list `batch`, publish the same layout one ticket at a time with the commands above, blockers first, using each returned `data.id` for its dependents.

## When a skill says \"fetch the relevant ticket\"

```bash
orbit show <ID> --json
```

Use `orbit list --all --include-closed --json` to inspect the whole board. `orbit ready --json` lists only unclaimed Issues in the workflow's ready status whose dependencies are in a closed status category and which carry no hold label.

## Wayfinding operations

A map is a parent Issue labelled `wayfinder:map`; map membership is the parent edge, not a per-map label.

- **Map:** `orbit add \"Wayfinder: <destination>\" --label wayfinder:map --body-file - --json`. Find maps with `orbit list --label wayfinder:map --json`.
- **Child ticket:** one sub-issue per child with the map as its parent and one type label — `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling`, or `wayfinder:task`: `orbit add \"<child title>\" --parent <map-id> --label wayfinder:task --body-file - --json`.
- **Blocking:** `orbit depend <task-id> <dependency-id>` — the first Issue cannot become Ready until the second is closed. Never use `depend` to record parentage; `--parent` does that, and the map waits for its sub-issues automatically.
- **Frontier query:** `orbit ready --parent <map-id> --json` (or `orbit list --parent <map-id> --json`) returns only that map's Ready sub-issues — the frontier, not the whole Board.
- **Claim:** `orbit claim <id> --by <agent>` or `orbit ready --parent <map-id> --claim --by <agent>`. Tracker assignees are not Orbit claims.
- **Resolve:** `orbit done <id> --by <agent>` or `orbit cancel <id> --by <agent>` each sub-issue as its work lands; the map becomes Ready when every sub-issue is closed, and `orbit done` closes it. Work closes through `orbit done`, not through PRs.
{END_MARKER}",
        ready = ready,
        initial = initial,
    )
}

/// The block `orbit setup mattpocock` manages in `AGENTS.md`/`CLAUDE.md`:
/// it points every agent — skill running or not — at the tracker doc's
/// publish layout. Its own markers keep it independent of a harness's
/// `ORBIT INTEGRATION` block in the same file.
fn mattpocock_guidance_section() -> String {
    format!(
        "{MATTPOCOCK_BEGIN_MARKER}
## Creating Orbit tickets

When pending work becomes Orbit tickets — a skill's breakdown, or a prompt asking to turn a plan, findings, or follow-ups into tasks — follow \"When a skill says \\\"publish to the issue tracker\\\"\" in `docs/agents/issue-tracker.md`, whether or not a skill is running. In short: every ticket is a sub-issue of a `type: epic` spec, carries a Source Key and its `repository`, gets a `depend` per real blocker and a `ready-for-agent` transition, and the set is published as one `orbit batch` plan shown to the user as a `--dry-run` first.
{MATTPOCOCK_END_MARKER}"
    )
}

fn mattpocock_triage_labels_section() -> String {
    let profile = mattpocock_profile();
    let status = |role: &str| {
        profile_role_status(&profile, role)
            .unwrap_or(role)
            .to_string()
    };
    // `wontfix` maps to a resolution, so its target status comes from the
    // workflow transition named after the role rather than the status
    // vocabulary.
    let wontfix_status = mattpocock_workflow(&profile)
        .and_then(|workflow| {
            workflow
                .transition_named("wontfix")
                .map(|transition| transition.to.clone())
        })
        .unwrap_or_else(|| status("wontfix"));
    let wontfix_resolution = profile
        .vocabulary
        .get("resolution")
        .and_then(|map| map.get("wontfix"))
        .map(String::as_str)
        .unwrap_or("Won't Do");
    let human_kind = profile
        .roles
        .get("ready-for-human")
        .map(String::as_str)
        .unwrap_or("human");
    let issue_type = |role: &str| {
        profile
            .vocabulary
            .get("type")
            .and_then(|map| map.get(role))
            .map(String::as_str)
            .unwrap_or(role)
            .to_string()
    };
    format!(
        "{BEGIN_MARKER}
# Orbit triage labels

The skills speak in terms of five canonical triage roles. This repository's
Orbit Board applies the `mattpocock` profile, which maps each role onto the
Issue workflow — a status reached through `orbit transition`, an assignee
kind, a resolution, or an Issue type — instead of a label.

| Label in mattpocock/skills | Label in our tracker | Meaning |
| --- | --- | --- |
| `needs-triage` | `orbit transition <ID> needs-triage` → status `{needs_triage}` | Maintainer needs to evaluate this issue |
| `needs-info` | `orbit transition <ID> needs-info` → status `{needs_info}` | Waiting on reporter for more information |
| `ready-for-agent` | `orbit transition <ID> ready-for-agent` → status `{ready_for_agent}` | Fully specified, ready for an AFK agent |
| `ready-for-human` | `orbit transition <ID> ready-for-human` → status `{ready_for_human}`, then `orbit assign <ID> --to <name>` | Requires human implementation |
| `wontfix` | `orbit transition <ID> wontfix` → status `{wontfix_status}`, resolution `{wontfix_resolution}` | Will not be actioned |

## Category roles → Issue types

- `bug` → Issue type `{bug_type}`: `orbit add \"<title>\" --type {bug_type}` or `orbit update <ID> --type {bug_type}`
- `enhancement` → Issue type `{enhancement_type}`

## Orbit semantics

Only the Ready status lists in `orbit ready`, and only while the Issue is
unassigned, unblocked, and free of hold labels. `Triage` and `Needs Info`
Issues are never Ready, so they cannot be claimed. A `ready-for-human`
Issue is assigned to a person with `orbit assign <ID> --to <name>` — the
assignee kind is `{human_kind}` — which takes it out of the agent queue.

`wontfix` closes the Issue through the workflow's `wontfix` transition,
which records resolution `{wontfix_resolution}`; `orbit reopen <ID>`
returns it to the initial status.

When a skill mentions a role (e.g. \"apply the AFK-ready triage label\"), run
the matching `orbit transition`. Each transition replaces the previous
triage state, so there is no label to remove first.
{END_MARKER}",
        needs_triage = status("needs-triage"),
        needs_info = status("needs-info"),
        ready_for_agent = status("ready-for-agent"),
        ready_for_human = status("ready-for-human"),
        wontfix_status = wontfix_status,
        wontfix_resolution = wontfix_resolution,
        human_kind = human_kind,
        bug_type = issue_type("bug"),
        enhancement_type = issue_type("enhancement"),
    )
}

fn display_path(root: &Path, scope: SetupScope, relative: &str) -> String {
    match scope {
        SetupScope::Project => relative.to_string(),
        SetupScope::User => root.join(relative).to_string_lossy().to_string(),
    }
}

fn render_human(root: &Path, preview: bool, files: &[FileOutcome], scope: SetupScope) -> String {
    let mut output = String::new();
    if preview {
        output.push_str(&format!("setup preview (root: {})\n", root.display()));
    }
    if files.is_empty() {
        output.push_str("no changes\n");
        return output;
    }

    for file in files {
        let relative = file.relative.to_string_lossy();
        output.push_str(&format!(
            "{} {}\n",
            file.action.as_str(),
            display_path(root, scope, &relative)
        ));
        if preview && let Some(content) = &file.content {
            output.push_str(&format!("--- {relative} ---\n{content}"));
            if !content.ends_with('\n') {
                output.push('\n');
            }
        }
    }
    if !preview
        && crate::git::git_output(root, &["rev-parse", "--is-inside-work-tree"]).is_ok()
        && files.iter().any(|file| {
            matches!(
                file.action,
                Action::Created | Action::Updated | Action::Removed
            )
        })
    {
        output.push_str("commit the generated files so agent guidance stays in sync\n");
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_config_files_cover_every_client_scope_without_duplicates() {
        let files = mcp_config_files();
        let mut relatives = Vec::new();
        for file in &files {
            match file {
                McpConfigFile::Json {
                    relative,
                    containers,
                } => {
                    relatives.push(*relative);
                    assert!(!containers.is_empty(), "{relative} has no container");
                }
                McpConfigFile::Toml { relative } => relatives.push(*relative),
            }
        }
        let unique: BTreeSet<&&str> = relatives.iter().collect();
        assert_eq!(relatives.len(), unique.len(), "duplicate config paths");
        for expected in [
            ".mcp.json",
            ".claude.json",
            ".cursor/mcp.json",
            ".codex/config.toml",
            "opencode.json",
            ".config/opencode/opencode.json",
            ".devin/mcp_config.json",
            ".config/devin/mcp_config.json",
        ] {
            assert!(relatives.contains(&expected), "missing {expected}");
        }
    }

    /// The upstream skills look up tracker sections by heading — an upstream
    /// rename must break this test, not silently break the skills.
    #[test]
    fn mattpocock_section_generates_every_upstream_heading() {
        for remote_details in [false, true] {
            let section = mattpocock_section(remote_details);
            for heading in UPSTREAM_TRACKER_HEADINGS {
                assert!(
                    section.contains(heading),
                    "missing `{heading}` (remote_details={remote_details}) in:\n{section}"
                );
            }
            // implement-spec needs to learn that work closes through
            // `orbit done`, not through PRs.
            assert!(
                section.contains("`orbit done`") && section.contains("not through PRs"),
                "section does not name `orbit done` as the close path:\n{section}"
            );
            // The publish section documents the orbit-to-tickets batch
            // layout, the single-ticket path, and the no-batch fallback.
            for needle in [
                "orbit batch --file plan.json --dry-run",
                "ready-for-agent",
                "\"op\": \"depend\"",
                "--source-key",
                "orbit capabilities --json",
            ] {
                assert!(
                    section.contains(needle),
                    "publish section missing `{needle}` (remote_details={remote_details}):\n{section}"
                );
            }
        }
        let labels = mattpocock_triage_labels_section();
        for marker in UPSTREAM_TRIAGE_LABEL_COLUMNS {
            assert!(labels.contains(marker), "missing `{marker}` in:\n{labels}");
        }
    }

    #[test]
    fn upsert_and_remove_section_round_trip() {
        let existing = "# Project\n\nExisting instructions.\n";
        let section = workflow_section(true);
        let updated = upsert_section(existing, &section, "CLAUDE.md", ORBIT_MARKERS).unwrap();
        assert!(updated.contains("Existing instructions."));
        assert!(updated.contains(BEGIN_MARKER));
        assert!(updated.contains(END_MARKER));

        let (restored, changed) = remove_section(&updated, "CLAUDE.md", ORBIT_MARKERS).unwrap();
        assert!(changed);
        assert!(!restored.contains(BEGIN_MARKER));
        assert!(restored.contains("Existing instructions."));
    }

    #[test]
    fn upsert_and_remove_sections_with_different_markers() {
        let orbit = workflow_section(true);
        let mattpocock = mattpocock_guidance_section();
        let file = upsert_section("# Project\n", &orbit, "AGENTS.md", ORBIT_MARKERS).unwrap();
        let file = upsert_section(&file, &mattpocock, "AGENTS.md", MATTPOCOCK_MARKERS).unwrap();
        assert_eq!(file.matches(BEGIN_MARKER).count(), 1);
        assert_eq!(file.matches(MATTPOCOCK_BEGIN_MARKER).count(), 1);
        assert!(file.contains("# Project"));

        // Replacing one block leaves the other untouched.
        let file = upsert_section(&file, &mattpocock, "AGENTS.md", MATTPOCOCK_MARKERS).unwrap();
        assert_eq!(file.matches(BEGIN_MARKER).count(), 1);
        assert_eq!(file.matches(MATTPOCOCK_BEGIN_MARKER).count(), 1);

        let (file, changed) = remove_section(&file, "AGENTS.md", MATTPOCOCK_MARKERS).unwrap();
        assert!(changed);
        assert!(!file.contains(MATTPOCOCK_BEGIN_MARKER));
        assert!(file.contains(BEGIN_MARKER));

        let (file, changed) = remove_section(&file, "AGENTS.md", ORBIT_MARKERS).unwrap();
        assert!(changed);
        assert!(!file.contains(BEGIN_MARKER));
        assert!(file.contains("# Project"));
    }

    /// A harness and mattpocock can plan the same file in one install: the
    /// mattpocock block composes onto the harness's planned `ORBIT
    /// INTEGRATION` block instead of conflicting.
    #[test]
    fn combined_harness_and_mattpocock_install_shares_agents_md() {
        let root = tempfile::tempdir().unwrap();
        let outcome = install(
            root.path(),
            InstallOptions {
                scope: SetupScope::Project,
                clients: vec![SetupClient::Opencode, SetupClient::Mattpocock],
                hooks: false,
                hook_bin: None,
                mcp_bin: None,
                print: false,
                remove: false,
                remote_details: false,
            },
        )
        .unwrap();
        let agents = std::fs::read_to_string(root.path().join("AGENTS.md")).unwrap();
        assert_eq!(agents.matches(BEGIN_MARKER).count(), 1, "{agents}");
        assert_eq!(
            agents.matches(MATTPOCOCK_BEGIN_MARKER).count(),
            1,
            "{agents}"
        );
        let claude = std::fs::read_to_string(root.path().join("CLAUDE.md")).unwrap();
        assert!(!claude.contains(BEGIN_MARKER), "{claude}");
        assert_eq!(
            claude.matches(MATTPOCOCK_BEGIN_MARKER).count(),
            1,
            "{claude}"
        );
        assert!(
            outcome
                .files
                .iter()
                .any(|file| file.relative == Path::new("AGENTS.md")
                    && file.action == Action::Created)
        );

        // Re-running the pair reports both blocks unchanged.
        let outcome = install(
            root.path(),
            InstallOptions {
                scope: SetupScope::Project,
                clients: vec![SetupClient::Opencode, SetupClient::Mattpocock],
                hooks: false,
                hook_bin: None,
                mcp_bin: None,
                print: false,
                remove: false,
                remote_details: false,
            },
        )
        .unwrap();
        assert!(outcome.files.iter().all(|file| {
            file.relative != Path::new("AGENTS.md") || file.action == Action::Unchanged
        }));

        // A combined removal strips both blocks, deleting the file.
        install(
            root.path(),
            InstallOptions {
                scope: SetupScope::Project,
                clients: vec![SetupClient::Opencode, SetupClient::Mattpocock],
                hooks: false,
                hook_bin: None,
                mcp_bin: None,
                print: false,
                remove: true,
                remote_details: false,
            },
        )
        .unwrap();
        assert!(!root.path().join("AGENTS.md").exists());
        assert!(!root.path().join("CLAUDE.md").exists());
    }

    #[test]
    fn checked_in_agents_md_matches_the_generated_section() {
        // Windows checkouts may use CRLF; compare normalized text.
        let agents = include_str!("../AGENTS.md").replace("\r\n", "\n");
        assert!(
            agents.contains(workflow_section(crate::remote::details_visible_for(None)).as_str()),
            "AGENTS.md is stale; run `orbit setup opencode --no-mcp` to refresh the managed block"
        );
    }

    #[test]
    fn upsert_is_idempotent() {
        let section = workflow_section(true);
        let first = upsert_section("", &section, "AGENTS.md", ORBIT_MARKERS).unwrap();
        let second = upsert_section(&first, &section, "AGENTS.md", ORBIT_MARKERS).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.matches(BEGIN_MARKER).count(), 1);
    }

    #[test]
    fn upsert_does_not_accumulate_trailing_blank_lines() {
        let section = workflow_section(true);
        let existing = format!("Before.\n\n{section}\n\nAfter.\n\n\n");
        let first = upsert_section(&existing, &section, "AGENTS.md", ORBIT_MARKERS).unwrap();
        let second = upsert_section(&first, &section, "AGENTS.md", ORBIT_MARKERS).unwrap();
        assert_eq!(first, second);
        assert!(first.ends_with("After.\n"));

        let only_section = upsert_section(
            &format!("{section}\n\n\n"),
            &section,
            "AGENTS.md",
            ORBIT_MARKERS,
        )
        .unwrap();
        let again = upsert_section(&only_section, &section, "AGENTS.md", ORBIT_MARKERS).unwrap();
        assert_eq!(only_section, again);
        assert_eq!(only_section, format!("{section}\n"));
    }

    #[test]
    fn incomplete_markers_are_rejected() {
        let error =
            upsert_section(BEGIN_MARKER, "section", "CLAUDE.md", ORBIT_MARKERS).unwrap_err();
        assert_eq!(error.code, crate::error::code::CONFIG_ERROR);
    }

    fn init_args(print: bool, agents: Option<&str>) -> crate::cli::InitArgs {
        crate::cli::InitArgs {
            target: None,
            agents: agents.map(str::to_string),
            no_agents: false,
            hooks: false,
            mcp_bin: None,
            portable_mcp: false,
            slug: None,
            visible: None,
            host: None,
            print,
        }
    }

    fn home_with_skills(version: Option<&str>) -> tempfile::TempDir {
        let home = tempfile::tempdir().unwrap();
        if let Some(version) = version {
            let dir = home.path().join(".claude/plugins");
            std::fs::create_dir_all(&dir).unwrap();
            let json = format!(
                r#"{{"plugins":{{"mattpocock-skills@mattpocock":[{{"version":"{version}"}}]}}}}"#
            );
            std::fs::write(dir.join("installed_plugins.json"), json).unwrap();
        }
        home
    }

    #[test]
    fn upstream_warning_covers_in_range_out_of_range_and_not_installed() {
        let warn = |v| mattpocock_upstream_warning(Some(home_with_skills(v).path()));
        assert_eq!(warn(Some("1.3.1")), None);
        assert_eq!(warn(None), None);
        for v in ["1.2.9", "2.0.0"] {
            let message = warn(Some(v)).unwrap();
            assert!(
                message.contains(v) && message.contains(">=1.3.0, <2.0.0"),
                "{message}"
            );
        }
    }

    #[test]
    fn preview_selects_agents_without_reading_input() {
        let root = tempfile::tempdir().unwrap();
        let mut input = std::io::Cursor::new(b"1\n");
        let mut prompt = Vec::new();

        let selected = select_agents(
            &init_args(true, None),
            root.path(),
            true,
            &mut input,
            &mut prompt,
        )
        .unwrap();

        assert_eq!(selected, detect(root.path()));
        assert_eq!(input.position(), 0, "preview consumed stdin");
        assert!(prompt.is_empty(), "preview wrote a prompt");
    }

    #[test]
    fn preview_ask_does_not_read_input_or_prompt() {
        let root = tempfile::tempdir().unwrap();
        let mut input = std::io::Cursor::new(b"1\n");
        let mut prompt = Vec::new();

        let selected = select_agents(
            &init_args(true, Some("ask")),
            root.path(),
            false,
            &mut input,
            &mut prompt,
        )
        .unwrap();

        assert_eq!(selected, detect(root.path()));
        assert_eq!(input.position(), 0, "preview consumed stdin");
        assert!(prompt.is_empty(), "preview wrote a prompt");
    }

    #[test]
    fn interactive_init_prompts_with_a_terminal() {
        let root = tempfile::tempdir().unwrap();
        let mut input = std::io::Cursor::new(b"\n");
        let mut prompt = Vec::new();

        let selected = select_agents(
            &init_args(false, None),
            root.path(),
            true,
            &mut input,
            &mut prompt,
        )
        .unwrap();

        assert_eq!(selected, detect(root.path()));
        assert!(input.position() > 0);
        assert!(!prompt.is_empty());
    }

    #[test]
    fn non_interactive_init_writes_no_agent_files() {
        let root = tempfile::tempdir().unwrap();
        let mut input = std::io::Cursor::new(b"1\n");
        let mut prompt = Vec::new();

        let selected = select_agents(
            &init_args(false, None),
            root.path(),
            false,
            &mut input,
            &mut prompt,
        )
        .unwrap();

        assert!(selected.is_empty());
        assert_eq!(input.position(), 0);
        assert!(prompt.is_empty());
    }

    #[test]
    fn explicit_agents_skip_the_prompt_without_a_terminal() {
        let root = tempfile::tempdir().unwrap();
        let mut input = std::io::Cursor::new(b"1\n");
        let mut prompt = Vec::new();

        let selected = select_agents(
            &init_args(false, Some("claude")),
            root.path(),
            false,
            &mut input,
            &mut prompt,
        )
        .unwrap();

        assert_eq!(selected, vec![SetupClient::Claude]);
        assert_eq!(input.position(), 0);
        assert!(prompt.is_empty());
    }

    #[test]
    fn interactive_init_defaults_the_mcp_choice_to_an_absolute_path() {
        let root = tempfile::tempdir().unwrap();
        let mut input = std::io::Cursor::new(b"\n");
        let mut prompt = Vec::new();

        let portable = select_portable_mcp(
            &init_args(false, None),
            &[SetupClient::Claude],
            root.path(),
            true,
            &mut input,
            &mut prompt,
        )
        .unwrap();

        assert!(!portable);
        assert!(input.position() > 0);
        let prompt = String::from_utf8(prompt).unwrap();
        assert!(prompt.contains("absolute path"), "{prompt}");
        assert!(prompt.contains("PATH"), "{prompt}");
    }

    #[test]
    fn interactive_init_accepts_the_portable_mcp_choice() {
        let root = tempfile::tempdir().unwrap();
        let mut input = std::io::Cursor::new(b"p\n");
        let mut prompt = Vec::new();

        let portable = select_portable_mcp(
            &init_args(false, None),
            &[SetupClient::Opencode],
            root.path(),
            true,
            &mut input,
            &mut prompt,
        )
        .unwrap();

        assert!(portable);
        assert!(input.position() > 0);
        assert!(!prompt.is_empty());
    }

    #[test]
    fn an_explicit_portable_flag_skips_the_mcp_prompt() {
        let root = tempfile::tempdir().unwrap();
        let mut args = init_args(false, None);
        args.portable_mcp = true;
        let mut input = std::io::Cursor::new(b"1\n");
        let mut prompt = Vec::new();

        let portable = select_portable_mcp(
            &args,
            &[SetupClient::Claude],
            root.path(),
            true,
            &mut input,
            &mut prompt,
        )
        .unwrap();

        assert!(portable);
        assert_eq!(input.position(), 0);
        assert!(prompt.is_empty());
    }

    #[test]
    fn an_existing_mcp_config_skips_the_first_run_choice() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(
            root.path().join(".mcp.json"),
            r#"{"mcpServers":{"orbit":{"command":"orbit","args":["mcp"]}}}"#,
        )
        .unwrap();
        let mut input = std::io::Cursor::new(b"p\n");
        let mut prompt = Vec::new();

        let portable = select_portable_mcp(
            &init_args(false, None),
            &[SetupClient::Claude],
            root.path(),
            true,
            &mut input,
            &mut prompt,
        )
        .unwrap();

        assert!(!portable);
        assert_eq!(input.position(), 0);
        assert!(prompt.is_empty());
    }

    #[test]
    fn hook_is_added_once_and_removed_without_touching_other_settings() {
        let mut value = json!({
            "permissions": { "allow": ["Bash(git status)"] }
        });
        let bin = Path::new("/opt/orbit/bin/orbit");
        assert!(add_orbit_hook(&mut value, bin, "claude", true, ".claude/settings.json").unwrap());
        assert!(!add_orbit_hook(&mut value, bin, "claude", true, ".claude/settings.json").unwrap());
        assert_eq!(
            value["hooks"]["SessionStart"][0]["hooks"][0]["command"],
            "/opt/orbit/bin/orbit prime --hook-json --by claude"
        );
        assert_eq!(value["permissions"]["allow"][0], "Bash(git status)");

        assert!(remove_orbit_hook(&mut value, true, ".claude/settings.json").unwrap());
        assert!(value.get("hooks").is_none());
        assert_eq!(value["permissions"]["allow"][0], "Bash(git status)");
    }

    #[test]
    fn devin_hook_uses_the_top_level_event_map() {
        let mut value = json!({
            "PreToolUse": [
                {
                    "matcher": "exec",
                    "hooks": [{ "type": "command", "command": "./check.sh" }]
                }
            ]
        });
        let bin = Path::new("/opt/orbit/bin/orbit");
        assert!(add_orbit_hook(&mut value, bin, "devin", false, ".devin/hooks.v1.json").unwrap());
        assert!(!add_orbit_hook(&mut value, bin, "devin", false, ".devin/hooks.v1.json").unwrap());
        assert_eq!(
            value["SessionStart"][0]["hooks"][0]["command"],
            "/opt/orbit/bin/orbit prime --hook-json --by devin"
        );
        assert_eq!(value["PreToolUse"][0]["hooks"][0]["command"], "./check.sh");

        assert!(remove_orbit_hook(&mut value, false, ".devin/hooks.v1.json").unwrap());
        assert!(value.get("SessionStart").is_none());
        assert_eq!(value["PreToolUse"][0]["hooks"][0]["command"], "./check.sh");
    }
}
