use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::comment::{self, Comment};
use crate::error::{OrbitError, Result, code};
use crate::git::{self, CommitOutcome};
use crate::lock::{self, BoardLock};
use crate::slug;
use crate::task;

pub const LEGACY_LAYOUT: &str = "LEGACY_LAYOUT";
pub const AMBIGUOUS_BOARD: &str = "AMBIGUOUS_BOARD";
pub const ORPHAN_WORKTREE: &str = "ORPHAN_WORKTREE";
pub const STORAGE_MISMATCH: &str = "STORAGE_MISMATCH";
pub const ABSOLUTE_BOARD_PATH: &str = "ABSOLUTE_BOARD_PATH";

/// One candidate in the Board-resolution order. `doctor` prints the whole
/// trace so a missing Board names every place it looked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscoverySource {
    Dir,
    Link,
    Nearest,
    MainCheckout,
    /// The retired `<git-common-dir>/orbit/board` store. Discovery no longer
    /// selects it for ordinary commands; `orbit migrate` still resolves it
    /// through the repository context so pre-ADR-0019 Boards stay reachable.
    LegacyLocal,
    None,
}

impl DiscoverySource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dir => "dir",
            Self::Link => "link",
            Self::Nearest => "nearest",
            Self::MainCheckout => "main_checkout",
            Self::LegacyLocal => "legacy_local",
            Self::None => "none",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveryStep {
    pub source: DiscoverySource,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    pub found: bool,
    pub selected: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl DiscoveryStep {
    fn new(source: DiscoverySource, path: Option<PathBuf>) -> Self {
        Self {
            source,
            found: path.as_deref().is_some_and(Board::is_board),
            path,
            selected: false,
            note: None,
        }
    }

    fn missing(source: DiscoverySource) -> Self {
        Self {
            source,
            path: None,
            found: false,
            selected: false,
            note: None,
        }
    }
}

/// The full resolution result. Commands only need `root`; `doctor` also uses
/// the trace and the layout findings without turning a missing Board into an
/// error.
#[derive(Debug)]
pub struct Discovery {
    pub root: Option<PathBuf>,
    pub source: DiscoverySource,
    pub steps: Vec<DiscoveryStep>,
    pub warnings: Vec<String>,
    pub legacy: Option<String>,
    pub ambiguous: Option<(PathBuf, PathBuf)>,
    /// The `.orbit` folder the resolved Board hangs off, when known.
    pub orbit_dir: Option<PathBuf>,
    /// The authoritative Legacy layout verdict: whether the resolved Board
    /// uses a pre-ADR-0019 layout that `orbit migrate` must convert.
    /// Computed once, here in the discovery pass; `BoardAccess::open`,
    /// `doctor`, and `orbit migrate` consume it instead of re-deriving it.
    pub needs_migration: bool,
    pub error: Option<OrbitError>,
}

impl Default for Discovery {
    fn default() -> Self {
        Self {
            root: None,
            source: DiscoverySource::None,
            steps: Vec::new(),
            warnings: Vec::new(),
            legacy: None,
            ambiguous: None,
            orbit_dir: None,
            needs_migration: false,
            error: None,
        }
    }
}

/// The repository facts shared by discovery, orphan repair, and migration.
#[derive(Debug, Clone)]
pub struct RepoContext {
    pub cwd: PathBuf,
    pub repo_root: PathBuf,
    pub common_dir: PathBuf,
    pub main_checkout: PathBuf,
    pub legacy_local_board: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub board: BoardConfig,
    #[serde(default)]
    pub id: IdConfig,
    /// Legacy GitHub provider section; `orbit migrate` rewrites it to `remote`.
    #[serde(
        default,
        skip_serializing_if = "crate::github::GitHubConfig::is_default"
    )]
    pub github: crate::github::GitHubConfig,
    #[serde(default, skip_serializing_if = "crate::remote::RemoteConfig::is_empty")]
    pub remote: crate::remote::RemoteConfig,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repositories: Vec<crate::repository::RepositoryConfig>,
    #[serde(
        default,
        skip_serializing_if = "crate::workspace::WorkspaceConfig::is_empty"
    )]
    pub workspace: crate::workspace::WorkspaceConfig,
    /// The Board's declarative workflow: a shipped template (`minimal`,
    /// `standard`, `agentic`) or a fully custom `[workflow]` definition.
    #[serde(
        default,
        skip_serializing_if = "crate::workflow::WorkflowConfig::is_default"
    )]
    pub workflow: crate::workflow::WorkflowConfig,
    /// Declarative transition policy (`[policy]`): rules scoped by
    /// transition, type, label, or profile that guard workflow transitions
    /// and carry post-functions. Enforced in `ops` for every surface.
    #[serde(default, skip_serializing_if = "crate::policy::PolicyConfig::is_empty")]
    pub policy: crate::policy::PolicyConfig,
    /// Opt-in ready-queue scheduler (`[scheduler]`): strategy selection,
    /// WIP limit, and per-agent capabilities. Absent keeps the kernel's
    /// default `(priority, created_at, id)` ordering (ADR 0022).
    #[serde(default, skip_serializing_if = "SchedulerConfig::is_empty")]
    pub scheduler: SchedulerConfig,
    /// Local command hooks (`[[hooks]]`): each rule binds feed event kinds to
    /// a shell command spawned detached after a write commits. Best-effort —
    /// hooks never block or fail a write (ADR 0022 opt-in module).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hooks: Vec<HookRule>,
    /// The opt-in derived read index (`[index]`): caches Task parses under
    /// the Board cache dir to accelerate `list`/`ready`/`search` reads on
    /// large Boards. Rebuildable from the Task files; never a source of
    /// truth (ADR 0022 opt-in module).
    #[serde(default, skip_serializing_if = "IndexConfig::is_default")]
    pub index: IndexConfig,
    /// Board view settings (`[board_view]`); see ADR 0023.
    #[serde(default, skip_serializing_if = "BoardViewConfig::is_empty")]
    pub board_view: BoardViewConfig,
    /// Profiles applied to this Board (`orbit setup <plugin>`), recorded so
    /// `orbit doctor` and `orbit capabilities` can re-negotiate their
    /// requirements without re-reading the profile files.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub profiles: Vec<AppliedProfile>,
    /// The contract version the Board was written for (ADR 0022). A binary
    /// refuses a Board whose contract is newer than its own; see
    /// [`crate::contract`]. Boards predating the field read as the current
    /// contract.
    #[serde(default = "crate::contract::default_version")]
    pub contract: String,
}

/// The `[scheduler]` section schema (ADR 0022 opt-in module). The kernel
/// owns the config.toml schema; the `scheduler` module interprets and
/// validates it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SchedulerConfig {
    /// Comma-separated strategy names applied in order, for example
    /// `"critical-path,touches"`. `--strategy` beats it per invocation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<String>,
    /// Most non-terminal assigned Issues one agent may hold under the `wip`
    /// strategy. Required when `wip` is an active strategy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wip_limit: Option<u32>,
    /// Agent name → capabilities that agent can claim, consulted by the
    /// `capability` strategy.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub capabilities: BTreeMap<String, Vec<String>>,
}

impl SchedulerConfig {
    pub fn is_empty(&self) -> bool {
        self.strategy.is_none() && self.wip_limit.is_none() && self.capabilities.is_empty()
    }
}

/// One `[[hooks]]` rule schema: run `command` for each event in `events`.
/// The `hooks` module matches, validates, and spawns rules.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookRule {
    /// Event kinds to fire on; `"*"` matches every event.
    pub events: Vec<String>,
    /// Shell command spawned detached via `sh -c` with `ORBIT_EVENT_*` env.
    pub command: String,
}

/// The `[index]` section schema: `enabled = true` opts the Board into the
/// derived read index (ADR 0022 opt-in module).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndexConfig {
    #[serde(default)]
    pub enabled: bool,
}

impl IndexConfig {
    /// serde `skip_serializing_if`: a Board without the index writes no
    /// `[index]` section at all.
    pub fn is_default(&self) -> bool {
        !self.enabled
    }
}

/// The `[board_view]` section. `closed_window` stays raw text: a malformed
/// value must not fail config load; the Board view falls back and `doctor`
/// reports it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BoardViewConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_window: Option<String>,
}

impl BoardViewConfig {
    pub fn is_empty(&self) -> bool {
        self.closed_window.is_none()
    }
}

/// The `[[profiles]]` record `orbit setup <plugin>` writes into
/// `config.toml`. It captures everything `doctor` and `capabilities` need
/// to re-negotiate the profile's requirements without re-reading the
/// profile file, which may have moved or changed since it was applied.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppliedProfile {
    pub name: String,
    /// Where the profile came from: `builtin`, `board`, `orbit`, `user`,
    /// `project`, `local`, or `file:<path>` for an explicit path argument.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The minimum contract version the profile was written for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optional: Vec<String>,
    /// Hold names the profile contributed to `board.non_ready_labels`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holds: Vec<String>,
    /// Role name → assignee kind (`agent` or `human`) the plugin uses.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub roles: BTreeMap<String, String>,
    /// Plugin-term → Orbit-term maps, one string→string table per
    /// vocabulary area (`status`, `label`, `priority`, `type`, `link`,
    /// `resolution`, `component`, or a plugin-defined area).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub vocabulary: BTreeMap<String, BTreeMap<String, String>>,
    /// The workflow this profile set, when it carried a `[workflow]`
    /// section: the template name, or `custom` for an inline definition.
    /// Recorded so a later `orbit setup` refuses to overwrite a workflow a
    /// different profile owns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            board: BoardConfig::default(),
            id: IdConfig::default(),
            github: crate::github::GitHubConfig::default(),
            remote: crate::remote::RemoteConfig::default(),
            repositories: Vec::new(),
            workspace: crate::workspace::WorkspaceConfig::default(),
            workflow: crate::workflow::WorkflowConfig::default(),
            policy: crate::policy::PolicyConfig::default(),
            scheduler: SchedulerConfig::default(),
            hooks: Vec::new(),
            index: IndexConfig::default(),
            board_view: BoardViewConfig::default(),
            profiles: Vec::new(),
            contract: crate::contract::default_version(),
        }
    }
}

/// `true` when `config.toml` text has no `contract` field — a Board written
/// before the Issue model contract.
pub fn lacks_contract(content: &str) -> bool {
    toml::from_str::<toml::Value>(content).is_ok_and(|raw| raw.get("contract").is_none())
}

pub fn model_not_migrated(root: &Path) -> OrbitError {
    OrbitError::new(
        code::MODEL_NOT_MIGRATED,
        format!(
            "the Board at {} predates the Issue model contract; run `orbit migrate model` to preview and `orbit migrate model --apply` to convert it",
            root.display()
        ),
    )
}

impl Config {
    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join("config.toml");
        let content = match std::fs::read_to_string(&path) {
            Ok(content) => content,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(OrbitError::board_not_found());
            }
            Err(error) => {
                return Err(OrbitError::io(format!("read {}", path.display()), error));
            }
        };

        let config: Config = toml::from_str(&content).map_err(|error| {
            // A pre-model config fails on fields the model changed; name the
            // migration instead of the raw parse error.
            if lacks_contract(&content) {
                return model_not_migrated(root);
            }
            OrbitError::config(format!("invalid {}: {error}", path.display()))
        })?;
        config.validate()?;
        Ok(config)
    }

    /// Parses `config.toml` without semantic validation. `orbit capabilities`
    /// uses this to report the Board's contract and workflow even when the
    /// contract is newer than this binary's — the handshake must answer on a
    /// Board every other command refuses.
    pub fn load_lenient(root: &Path) -> Result<Self> {
        let path = root.join("config.toml");
        let content = match std::fs::read_to_string(&path) {
            Ok(content) => content,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(OrbitError::board_not_found());
            }
            Err(error) => {
                return Err(OrbitError::io(format!("read {}", path.display()), error));
            }
        };
        toml::from_str(&content)
            .map_err(|error| OrbitError::config(format!("invalid {}: {error}", path.display())))
    }

    pub fn validate(&self) -> Result<()> {
        // The contract gate runs first: a newer Board fails before any other
        // check can misread fields this binary does not know.
        crate::contract::check_compatible(&self.contract)?;
        if self.board.lease_minutes <= 0 {
            return Err(OrbitError::config("board.lease_minutes must be positive"));
        }
        if self.board.priorities.is_empty() {
            return Err(OrbitError::config("board.priorities must not be empty"));
        }
        let mut seen_priorities = std::collections::BTreeSet::new();
        for priority in &self.board.priorities {
            if !task::is_valid_label(priority) {
                return Err(OrbitError::config(format!(
                    "board.priorities contains invalid priority `{priority}`"
                )));
            }
            if !seen_priorities.insert(priority.as_str()) {
                return Err(OrbitError::config(format!(
                    "board.priorities contains duplicate priority `{priority}`"
                )));
            }
        }
        if !self.board.priorities.contains(&self.board.default_priority) {
            return Err(OrbitError::config(format!(
                "board.default_priority `{}` is not in board.priorities",
                self.board.default_priority
            )));
        }
        // The Issue model must agree with itself: known default type, every
        // type placed on exactly one hierarchy level.
        crate::hierarchy::Hierarchy::from_config(&self.board)?;
        for label in &self.board.non_ready_labels {
            if !task::is_valid_label(label) {
                return Err(OrbitError::config(format!(
                    "board.non_ready_labels contains invalid label `{label}`"
                )));
            }
        }
        for component in &self.board.components {
            if !crate::task::is_valid_component(component) {
                return Err(OrbitError::config(format!(
                    "board.components contains invalid component `{component}`"
                )));
            }
        }
        if !(6..=8).contains(&self.id.length) {
            return Err(OrbitError::config("id.length must be between 6 and 8"));
        }
        self.id.validate()?;
        if self.board.branch.trim().is_empty() {
            return Err(OrbitError::config("board.branch must be non-empty"));
        }
        if let Some(host) = &self.board.host
            && host.trim().is_empty()
        {
            return Err(OrbitError::config("board.host must be non-empty"));
        }
        self.github.validate()?;
        self.workspace.validate()?;
        self.workflow.validate()?;
        crate::workflow::Workflow::from_config(self)?;
        crate::policy::Policy::from_config(self)?;
        // Module semantics (`[scheduler]`, `[[hooks]]`, `[index]`) are
        // validated by `crate::modules::validate` in the application layer;
        // the kernel only owns their schema (ADR 0022).
        let mut profile_names = std::collections::BTreeSet::new();
        for profile in &self.profiles {
            if !task::is_valid_label(&profile.name) {
                return Err(OrbitError::config(format!(
                    "profiles contains invalid profile name `{}`",
                    profile.name
                )));
            }
            if !profile_names.insert(profile.name.as_str()) {
                return Err(OrbitError::config(format!(
                    "profiles contains duplicate profile `{}`",
                    profile.name
                )));
            }
        }
        let mut names = std::collections::BTreeSet::new();
        let mut paths = std::collections::BTreeSet::new();
        for repository in &self.repositories {
            repository.validate()?;
            if !names.insert(repository.name.to_lowercase()) {
                return Err(OrbitError::config(format!(
                    "repositories contains duplicate name `{}`",
                    repository.name
                )));
            }
            if !paths.insert(crate::repository::canonical_lenient(&repository.path)) {
                return Err(OrbitError::config(format!(
                    "repositories contains duplicate path `{}`",
                    repository.path.display()
                )));
            }
        }
        Ok(())
    }

    pub fn to_toml(&self) -> Result<String> {
        toml::to_string_pretty(self)
            .map_err(|error| OrbitError::config(format!("serialize config: {error}")))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StorageMode {
    Worktree,
    Repository,
}

impl StorageMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Worktree => "worktree",
            Self::Repository => "repository",
        }
    }

    /// Infers the mode from a Board root that predates the `storage` field.
    pub fn detect(root: &Path) -> Self {
        if root.join(".git").is_file() {
            Self::Worktree
        } else {
            Self::Repository
        }
    }

    pub fn for_new_dir(root: &Path) -> Self {
        if git::toplevel_containing(root).is_some() {
            Self::Worktree
        } else {
            Self::Repository
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardConfig {
    #[serde(default = "default_branch")]
    pub branch: String,
    /// Retired by ADR 0019: every Board folder is a standalone repository.
    /// Still parsed so `orbit migrate` can read pre-migration Boards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage: Option<StorageMode>,
    /// Optional per-Board Component vocabulary. When empty, any short
    /// lowercase Component name is accepted.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<String>,
    #[serde(default = "default_lease")]
    pub lease_minutes: i64,
    #[serde(default = "task::default_priority")]
    pub default_priority: String,
    /// Ordered Priority names, most important first. Tasks store a name and
    /// sort by its position here; renaming or reordering changes the order.
    #[serde(default = "task::default_priorities")]
    pub priorities: Vec<String>,
    #[serde(default = "default_non_ready_labels")]
    pub non_ready_labels: Vec<String>,
    /// The Board's Issue type vocabulary (`[[board.types]]`). Each entry may
    /// declare `required` frontmatter fields the type demands.
    #[serde(
        default = "crate::hierarchy::default_issue_types",
        skip_serializing_if = "issue_types_are_default"
    )]
    pub types: Vec<crate::hierarchy::IssueTypeConfig>,
    /// The Issue type `orbit add` uses when neither `--type` nor `--parent`
    /// applies.
    #[serde(
        default = "crate::hierarchy::default_issue_type",
        skip_serializing_if = "is_default_issue_type"
    )]
    pub default_type: String,
    /// The ordered Issue hierarchy (`[[board.hierarchy]]`), top level first.
    /// A Task's `parent` is allowed only when its type sits on a strictly
    /// deeper level than the parent's type; the level count is the maximum
    /// depth. Replaces the retired `board.max_subtask_depth` integer (ADR 0022).
    #[serde(
        default = "crate::hierarchy::default_hierarchy",
        skip_serializing_if = "hierarchy_is_default"
    )]
    pub hierarchy: Vec<crate::hierarchy::HierarchyLevelConfig>,
    #[serde(default = "default_true")]
    pub auto_commit: bool,
    #[serde(default = "default_lock_timeout")]
    pub lock_timeout_ms: u64,
    /// The Board host: a member Repository name/path or another git URL whose
    /// remote stores this Board's `orbit` branch (ADR 0019). `None` keeps the
    /// history local.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// When the host is synchronized: `manual` only on `orbit board sync`,
    /// `auto` also at `orbit prime` and after commits.
    #[serde(default, skip_serializing_if = "HostSyncMode::is_manual")]
    pub host_sync: HostSyncMode,
}

/// Opt-in frequency for pushing the Board branch to its host.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HostSyncMode {
    /// Only `orbit board sync` talks to the host.
    #[default]
    Manual,
    /// `orbit prime` and every committed mutation also sync the host.
    Auto,
}

impl HostSyncMode {
    fn is_manual(&self) -> bool {
        *self == Self::Manual
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Auto => "auto",
        }
    }
}

impl BoardConfig {
    /// Validates a priority name against `board.priorities`, returning the
    /// configured spelling. Shared by every surface that sets a priority.
    pub fn validate_priority(&self, priority: &str) -> Result<String> {
        let name = priority.trim().to_lowercase();
        match self.priorities.iter().find(|candidate| *candidate == &name) {
            Some(configured) => Ok(configured.clone()),
            None => Err(OrbitError::invalid_argument(format!(
                "unknown priority `{priority}`; expected one of: {}",
                self.priorities.join(", ")
            ))),
        }
    }

    /// Normalizes one Component value and validates it against
    /// `board.components`; an empty list accepts any component.
    pub fn normalize_component(&self, value: &str) -> Result<String> {
        task::normalize_component(value, &self.components)
    }

    /// Normalizes an optional Component option the same way as
    /// [`BoardConfig::normalize_component`].
    pub fn parse_component_option(&self, component: Option<String>) -> Result<Option<String>> {
        component
            .map(|value| self.normalize_component(&value))
            .transpose()
    }

    /// Normalizes repeatable Component filter flags.
    pub fn normalize_components(&self, components: &[String]) -> Result<Vec<String>> {
        components
            .iter()
            .map(|component| self.normalize_component(component))
            .collect()
    }
}

impl Default for BoardConfig {
    fn default() -> Self {
        Self {
            branch: default_branch(),
            storage: None,
            components: Vec::new(),
            lease_minutes: default_lease(),
            default_priority: task::default_priority(),
            priorities: task::default_priorities(),
            non_ready_labels: default_non_ready_labels(),
            types: crate::hierarchy::default_issue_types(),
            default_type: crate::hierarchy::default_issue_type(),
            hierarchy: crate::hierarchy::default_hierarchy(),
            auto_commit: true,
            lock_timeout_ms: default_lock_timeout(),
            host: None,
            host_sync: HostSyncMode::Manual,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdConfig {
    #[serde(default = "default_id_length")]
    pub length: usize,
    #[serde(default = "default_prefix")]
    pub prefix: String,
    /// Additional legacy prefixes accepted for imported Tasks. New IDs always
    /// use `prefix`; this list lets a combined Board retain source IDs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accepted_prefixes: Vec<String>,
}

impl Default for IdConfig {
    fn default() -> Self {
        Self {
            length: default_id_length(),
            prefix: default_prefix(),
            accepted_prefixes: Vec::new(),
        }
    }
}

impl IdConfig {
    pub fn validate(&self) -> Result<()> {
        validate_id_prefix(&self.prefix)?;
        let mut seen = std::collections::BTreeSet::from([self.prefix.as_str()]);
        for prefix in &self.accepted_prefixes {
            validate_id_prefix(prefix)?;
            if !seen.insert(prefix) {
                return Err(OrbitError::config(format!(
                    "id.accepted_prefixes contains duplicate prefix `{prefix}`"
                )));
            }
        }
        Ok(())
    }

    pub fn is_valid_task_id(&self, id: &str) -> bool {
        self.prefix_for_id(id).is_some()
    }

    pub fn prefix_for_id<'a>(&'a self, id: &str) -> Option<&'a str> {
        std::iter::once(self.prefix.as_str())
            .chain(self.accepted_prefixes.iter().map(String::as_str))
            .find(|prefix| task::is_valid_id(id, prefix))
    }
}

fn validate_id_prefix(prefix: &str) -> Result<()> {
    if prefix.is_empty() {
        return Err(OrbitError::config("id.prefix must be non-empty"));
    }
    if prefix.contains('.')
        || !prefix.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
    {
        return Err(OrbitError::config(
            "id.prefix must contain only lowercase letters, digits, and dashes (no dots)",
        ));
    }

    if let Some(slug) = prefix.strip_suffix('-') {
        if !slug::is_valid(slug) {
            return Err(OrbitError::config(
                "a trailing-dash id.prefix requires a 1-20 character slug with alphanumeric ends and no `--`",
            ));
        }
    } else if prefix.len() > slug::MAX_LEN {
        return Err(OrbitError::config(
            "a legacy id.prefix without a trailing dash must be at most 20 characters",
        ));
    }

    Ok(())
}

fn default_branch() -> String {
    "orbit".to_string()
}

fn default_lease() -> i64 {
    30
}

fn default_non_ready_labels() -> Vec<String> {
    vec![
        "needs-triage".to_string(),
        "needs-info".to_string(),
        "ready-for-human".to_string(),
    ]
}

fn issue_types_are_default(types: &[crate::hierarchy::IssueTypeConfig]) -> bool {
    types == crate::hierarchy::default_issue_types()
}

fn is_default_issue_type(value: &str) -> bool {
    value == crate::hierarchy::default_issue_type()
}

fn hierarchy_is_default(levels: &[crate::hierarchy::HierarchyLevelConfig]) -> bool {
    levels == crate::hierarchy::default_hierarchy()
}

fn default_true() -> bool {
    true
}

fn default_lock_timeout() -> u64 {
    2000
}

fn default_id_length() -> usize {
    task::DEFAULT_ID_LENGTH
}

fn default_prefix() -> String {
    task::DEFAULT_PREFIX.to_string()
}

#[derive(Debug, Clone)]
pub struct InitResult {
    pub board: PathBuf,
    pub branch: String,
    pub external: bool,
    pub prefix: String,
    pub storage: StorageMode,
}

pub struct Board {
    pub root: PathBuf,
    pub lock_path: PathBuf,
    pub config: Config,
    pub warnings: Vec<String>,
    /// The `.orbit` folder anchoring this Board when it resolved through one:
    /// the parent of a hidden `.orbit/board`, or the folder holding the
    /// pointer file for a visible Board folder. `None` for legacy, explicit,
    /// or otherwise unanchored Boards.
    pub orbit_dir: Option<PathBuf>,
    /// The authoritative Legacy layout verdict stored at construction:
    /// `true` when this Board uses a pre-ADR-0019 layout `orbit migrate`
    /// must convert. `from_discovery` carries the verdict discovery computed;
    /// `at_root` derives it with the same classifier and the same legacy
    /// signal an explicit `--dir` discovery pass on the root produces.
    pub(crate) needs_migration: bool,
    /// Set when a non-forced commit failed during this process.
    pub(crate) commit_failed: std::cell::Cell<bool>,
}

/// Opening policy selects the lock mode; discovery never repairs storage.
#[derive(Clone, Copy, Debug)]
pub enum AccessMode {
    /// Ordinary reads take a shared lock.
    Read,
    Write,
    /// Diagnostics resolve storage without repairing it.
    Inspect,
}

/// A Board and its command-scoped lock. Keep this value alive while using it.
pub struct BoardAccess {
    board: Board,
    _lock: crate::lock::BoardLock,
}

impl BoardAccess {
    pub fn open(dir: Option<&Path>, mode: AccessMode) -> Result<Self> {
        let mut discovery = Board::discovery(dir);
        let board = Board::from_discovery(&mut discovery)?;
        if discovery.needs_migration {
            return Err(OrbitError::new(
                code::BOARD_NOT_MIGRATED,
                format!(
                    "the Board at {} uses a pre-ADR-0019 layout; run `orbit migrate` to convert it to a standalone Board folder",
                    board.root.display()
                ),
            ));
        }
        // A config without `contract` is a legacy Board even when it parses. The
        // layout gate above runs first; `Inspect` stays open so doctor can report.
        if !matches!(mode, AccessMode::Inspect)
            && std::fs::read_to_string(board.root.join("config.toml"))
                .is_ok_and(|content| lacks_contract(&content))
        {
            return Err(model_not_migrated(&board.root));
        }
        let lock = if matches!(mode, AccessMode::Write) {
            board.lock_exclusive()?
        } else {
            board.lock_shared()?
        };
        Ok(Self { board, _lock: lock })
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    /// Releases the Board lock and keeps the Board, for work such as host
    /// network I/O that must not block other agents.
    pub fn into_board(self) -> Board {
        self.board
    }
}

impl Board {
    pub fn discover(dir_override: Option<&Path>) -> Result<Self> {
        Self::from_discovery(&mut Self::discovery(dir_override))
    }

    fn from_discovery(discovery: &mut Discovery) -> Result<Self> {
        if let Some(error) = discovery.error.take() {
            return Err(error);
        }
        let Some(root) = discovery.root.clone() else {
            return Err(OrbitError::board_not_found());
        };
        let linked = matches!(discovery.source, DiscoverySource::Link);
        let orbit_dir = discovery.orbit_dir.clone();
        let verdict = discovery.needs_migration;
        let mut board =
            Self::at_root_verdict(root, std::mem::take(&mut discovery.warnings), verdict)?;
        board.orbit_dir = orbit_dir.or_else(|| discovery_orbit_dir(&board.root));
        if linked && verdict {
            push_warning(
                &mut board.warnings,
                format!(
                    "{LEGACY_LAYOUT}: linked Board at {} uses a pre-ADR-0019 layout; run `orbit migrate`",
                    board.root.display()
                ),
            );
        }
        Ok(board)
    }

    /// Loads a Board whose root is already known. The caller decides how the
    /// path was found; discovery warnings are carried through unchanged. The
    /// Legacy verdict is derived by [`at_root_migration_verdict`] — the same
    /// classifier and the same legacy signal an explicit `--dir` discovery
    /// pass on `root` produces.
    pub fn at_root(root: PathBuf, warnings: Vec<String>) -> Result<Self> {
        let config = Config::load(&root)?;
        let needs_migration = at_root_migration_verdict(&root, config.board.storage);
        Self::at_root_loaded(root, config, warnings, needs_migration)
    }

    /// Loads a Board carrying the verdict its discovery pass computed.
    /// Callers holding a `Discovery` use this so every consumer reads the
    /// one verdict instead of `at_root` re-deriving it without discovery's
    /// `orbit_dir` and legacy flag.
    pub(crate) fn at_root_verdict(
        root: PathBuf,
        warnings: Vec<String>,
        verdict: bool,
    ) -> Result<Self> {
        let config = Config::load(&root)?;
        Self::at_root_loaded(root, config, warnings, verdict)
    }

    fn at_root_loaded(
        root: PathBuf,
        config: Config,
        warnings: Vec<String>,
        needs_migration: bool,
    ) -> Result<Self> {
        let lock_path = if config.board.storage.is_none() {
            legacy_local_lock_for(&root).unwrap_or_else(|| root.join(".lock"))
        } else {
            root.join(".lock")
        };
        Ok(Self {
            root,
            lock_path,
            config,
            warnings,
            orbit_dir: None,
            needs_migration,
            commit_failed: Default::default(),
        })
    }

    /// Resolves the Board without failing when none exists. Every candidate is
    /// recorded in order so `doctor` can print the trace.
    pub fn discovery(dir_override: Option<&Path>) -> Discovery {
        let cwd = match std::env::current_dir() {
            Ok(cwd) => cwd,
            Err(error) => {
                return Discovery {
                    error: Some(OrbitError::io("resolve current directory", error)),
                    ..Default::default()
                };
            }
        };
        Self::discovery_at(&cwd, dir_override)
    }

    /// Resolves the Board from an explicit start path — the directory a
    /// relative `--dir` hangs off and the root of the ancestor walk. Ends the
    /// pass by computing `Discovery::needs_migration`, the one Legacy layout
    /// verdict every consumer reads.
    pub(crate) fn discovery_at(start: &Path, dir_override: Option<&Path>) -> Discovery {
        let start = dunce::canonicalize(start).unwrap_or_else(|_| start.to_path_buf());
        let mut discovery = Discovery::default();
        if let Some(dir) = dir_override {
            resolve_explicit(dir, &start, &mut discovery);
        } else {
            resolve_from(&start, &mut discovery);
        }
        if let Some(root) = discovery.root.clone() {
            let storage = Config::load(&root)
                .ok()
                .and_then(|config| config.board.storage);
            discovery.needs_migration = layout_needs_migration(
                &root,
                discovery.orbit_dir.as_deref(),
                storage,
                discovery.legacy.is_some(),
            );
        }
        discovery
    }

    /// Repository facts for the current directory, if it is inside a working
    /// tree. Used by `doctor` and migration when there is no Board to resolve.
    pub fn repo_context() -> Option<RepoContext> {
        let cwd = std::env::current_dir().ok()?;
        let cwd = dunce::canonicalize(&cwd).unwrap_or(cwd);
        Self::repo_context_at(&cwd).ok().flatten()
    }

    pub fn repo_context_at(start: &Path) -> Result<Option<RepoContext>> {
        let Some(repo_root) = git::toplevel_containing(start) else {
            return Ok(None);
        };
        let repo_root = dunce::canonicalize(&repo_root).unwrap_or(repo_root);
        let common_dir = git::common_dir_at(&repo_root)?;
        let main_checkout = main_checkout_for(&repo_root, &common_dir);
        Ok(Some(RepoContext {
            cwd: start.to_path_buf(),
            legacy_local_board: legacy_local_path(&common_dir),
            common_dir,
            main_checkout,
            repo_root,
        }))
    }

    /// The default local Board folder: `<main-checkout>/.orbit/board`.
    pub fn local_root() -> Result<PathBuf> {
        Ok(slug::main_checkout_anchor()?.join(".orbit").join("board"))
    }

    /// The `.orbit` folder anchoring this Board when it resolved through one:
    /// the parent of a hidden `.orbit/board`, or the folder holding the
    /// pointer file for a visible Board folder. `None` for legacy, explicit,
    /// or otherwise unanchored Boards.
    pub fn resolved_orbit_dir(&self) -> Option<PathBuf> {
        self.orbit_dir
            .clone()
            .or_else(|| discovery_orbit_dir(&self.root))
    }

    /// The folder holding the Board's Orbit folder — the Board's anchor:
    /// `<repo>/.orbit` anchors at `<repo>`, a workspace `.orbit` at the
    /// workspace folder, `~/.orbit` at the home directory. Child Repositories
    /// are discovered below it. `None` for unanchored Boards.
    pub fn anchor_dir(&self) -> Option<PathBuf> {
        let orbit = self.resolved_orbit_dir()?;
        let anchor = orbit.parent()?;
        Some(dunce::canonicalize(anchor).unwrap_or_else(|_| anchor.to_path_buf()))
    }

    /// Write the repository link pointer in `common`'s `orbit/link`.
    pub fn write_link_at(common: &Path, root: &Path) -> Result<()> {
        let path = common.join("orbit").join("link");
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| OrbitError::io(format!("create {}", parent.display()), error))?;
        }
        crate::atomic::write_atomic(&path, format!("{}\n", root.display()).as_bytes(), true)
    }

    /// Remove the repository link pointer in `common` when it exists.
    pub fn clear_link_at(common: &Path) -> Result<bool> {
        let path = common.join("orbit").join("link");
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(OrbitError::io(format!("remove {}", path.display()), error)),
        }
    }

    /// A Workspace Board lives internally at `<workspace>/.orbit/board`; the
    /// Workspace root is the user-facing directory. A repository-local Board
    /// at `<repo>/.orbit/board` has the same shape, so the Orbit folder's
    /// parent must sit outside every Git working tree to count as a Workspace.
    pub fn is_workspace_board(&self) -> bool {
        let Some(orbit) = self.resolved_orbit_dir() else {
            return false;
        };
        let Some(workspace) = orbit.parent() else {
            return false;
        };
        git::toplevel_containing(workspace).is_none()
    }

    /// Whether the Board still uses a pre-ADR-0019 layout or configuration
    /// that `orbit migrate` must convert before Board commands may run.
    /// Returns the verdict stored at construction — the same verdict
    /// `Discovery::needs_migration` carries — so every consumer agrees.
    pub fn needs_migration(&self) -> bool {
        self.needs_migration
    }

    pub fn storage_mode(&self) -> StorageMode {
        self.config
            .board
            .storage
            .unwrap_or_else(|| StorageMode::detect(&self.root))
    }

    pub fn exclude_entry(root: &Path) -> Result<Option<String>> {
        let Some((_, entry)) = worktree_exclusion(root)? else {
            return Ok(None);
        };
        Ok(Some(entry))
    }

    pub fn ensure_excluded(root: &Path) -> Result<Option<String>> {
        let Some((repo, entry)) = worktree_exclusion(root)? else {
            return Ok(None);
        };
        git::ensure_exclude_entry(&repo, root)?;
        Ok(Some(entry))
    }

    pub fn resolve_target(path: &Path) -> Result<(PathBuf, bool)> {
        let root = resolve_external(path)?;
        if Self::is_board(&root) {
            return Ok((root, false));
        }
        // An Orbit folder named directly resolves its hidden `board/` or the
        // `board` pointer rather than looking for a nested `.orbit`.
        if root
            .file_name()
            .is_some_and(|name| name == std::ffi::OsStr::new(ORBIT_DIR))
            && let Some(board) = resolve_orbit_dir(&root)
        {
            return Ok((board.root().to_path_buf(), board.is_legacy()));
        }
        // A link can name the `.orbit/board` pointer file itself; resolve it
        // through its `.orbit` folder.
        if root.is_file()
            && root
                .file_name()
                .is_some_and(|name| name == std::ffi::OsStr::new(BOARD_DIR))
            && let Some(orbit) = root.parent()
            && orbit
                .file_name()
                .is_some_and(|name| name == std::ffi::OsStr::new(ORBIT_DIR))
            && let Some(board) = resolve_orbit_dir(orbit)
        {
            return Ok((board.root().to_path_buf(), board.is_legacy()));
        }
        // An Orbit folder resolves its hidden `board/` or the `board` pointer.
        let orbit = root.join(".orbit");
        if let Some(board) = resolve_orbit_dir(&orbit) {
            return Ok((board.root().to_path_buf(), board.is_legacy()));
        }
        let legacy_orbit = root.join(".orbit");
        if Self::is_board(&legacy_orbit) {
            return Ok((legacy_orbit, true));
        }
        let nested = root.join("board");
        if Self::is_board(&nested) {
            return Ok((nested, true));
        }
        Err(link_not_found(&root))
    }

    pub fn link_path() -> Result<PathBuf> {
        Ok(git::common_dir()?.join("orbit").join("link"))
    }

    pub fn legacy_local_root() -> Result<PathBuf> {
        Ok(git::common_dir()?.join("orbit").join("board"))
    }

    pub fn read_link() -> Result<Option<PathBuf>> {
        let path = Self::link_path()?;
        read_link_file(&path)
    }

    pub fn write_link(root: &Path) -> Result<()> {
        let path = Self::link_path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| OrbitError::io(format!("create {}", parent.display()), error))?;
        }
        crate::atomic::write_atomic(&path, format!("{}\n", root.display()).as_bytes(), true)
    }

    pub fn clear_link() -> Result<bool> {
        let path = Self::link_path()?;
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(OrbitError::io(format!("remove {}", path.display()), error)),
        }
    }

    pub fn is_board(root: &Path) -> bool {
        root.join("config.toml").exists()
    }

    /// The Board's resolved workflow: the configured template or custom
    /// `[workflow]` definition. `Config::validate` already checked it, so
    /// this only fails if the config was built programmatically.
    pub fn workflow(&self) -> Result<crate::workflow::Workflow> {
        crate::workflow::Workflow::from_config(&self.config)
    }

    pub fn task_ids(&self) -> Result<Vec<String>> {
        let directory = self.tasks_dir();
        let entries = std::fs::read_dir(&directory).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                OrbitError::board_corrupt(
                    "the board is missing its tasks directory",
                    serde_json::json!({ "path": directory }),
                )
            } else {
                OrbitError::io(format!("read {}", directory.display()), error)
            }
        })?;

        let mut ids = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("md") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            if stem.starts_with('.') {
                continue;
            }
            ids.push(stem.to_string());
        }
        ids.sort();
        Ok(ids)
    }

    pub fn task_path(&self, id: &str) -> PathBuf {
        self.tasks_dir().join(format!("{id}.md"))
    }

    pub fn tasks_dir(&self) -> PathBuf {
        self.root.join("tasks")
    }

    pub fn comments_dir(&self) -> PathBuf {
        self.root.join("comments")
    }

    pub fn comment_path(&self, id: &str) -> PathBuf {
        self.comments_dir().join(format!("{id}.md"))
    }

    pub fn comment_ids(&self) -> Result<Vec<String>> {
        let directory = self.comments_dir();
        let entries = match std::fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => {
                return Err(OrbitError::io(
                    format!("read {}", directory.display()),
                    error,
                ));
            }
        };

        let mut ids = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("md") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            if stem.starts_with('.') {
                continue;
            }
            ids.push(stem.to_string());
        }
        ids.sort();
        Ok(ids)
    }

    pub fn read_comments(&self, id: &str) -> Result<Vec<Comment>> {
        let path = self.comment_path(id);
        let content = match std::fs::read_to_string(&path) {
            Ok(content) => content,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => {
                return Err(OrbitError::io(format!("read {}", path.display()), error));
            }
        };

        comment::parse_comments(&content).map_err(|error| {
            OrbitError::new(
                code::CORRUPT_COMMENT,
                format!("{}: {}", path.display(), error.message),
            )
        })
    }

    pub fn write_comments(&self, id: &str, comments: &[Comment]) -> Result<()> {
        let path = self.comment_path(id);
        let content = comment::render_comments_file(id, comments);
        crate::atomic::write_atomic(&path, content.as_bytes(), true)
    }

    pub fn lock_exclusive(&self) -> Result<BoardLock> {
        lock::BoardLock::acquire(&self.lock_path, self.config.board.lock_timeout_ms, true)
    }

    pub fn lock_shared(&self) -> Result<BoardLock> {
        lock::BoardLock::acquire(&self.lock_path, self.config.board.lock_timeout_ms, false)
    }

    pub fn commit(&self, message: &str, force: bool) -> Result<CommitOutcome> {
        self.commit_as(message, force, None)
    }

    /// [`Board::commit`] that records `actor` in an `Orbit-Actor` commit
    /// trailer so the change feed (`orbit changes`, `orbit history`) can
    /// attribute the events the commit produces. `None` or a blank actor
    /// records no trailer.
    pub fn commit_as(
        &self,
        message: &str,
        force: bool,
        actor: Option<&str>,
    ) -> Result<CommitOutcome> {
        if !force && !self.config.board.auto_commit {
            return Ok(CommitOutcome::Skipped);
        }
        let actor = actor
            .map(str::trim)
            .filter(|actor| !actor.is_empty() && !actor.contains('\n'));
        let trailers: Vec<String> = actor
            .map(|actor| format!("{}: {actor}", crate::feed::ACTOR_TRAILER))
            .into_iter()
            .collect();
        let outcome = if trailers.is_empty() {
            git::commit(&self.root, message)
        } else {
            git::commit_with_trailers(&self.root, message, &trailers)
        };
        match outcome {
            Ok(outcome) => Ok(outcome),
            Err(error) if !force => {
                self.commit_failed.set(true);
                Ok(CommitOutcome::Failed(error.message))
            }
            Err(error) => Err(error),
        }
    }

    /// Whether any non-forced commit on this Board failed in this process.
    pub fn commit_failed(&self) -> bool {
        self.commit_failed.get()
    }

    /// Creates a standalone Board folder at `dir`: its own Git repository on
    /// the `orbit` branch (ADR 0019). `dir` is the Board folder itself —
    /// `<anchor>/.orbit/board` for the hidden layout or a visible folder the
    /// caller anchors with an Orbit-folder pointer.
    pub fn init_dir(dir: &Path, slug: Option<&str>) -> Result<InitResult> {
        let root = resolve_external(dir)?;
        if let Some(existing) = Self::conflicting_board_for(&root)? {
            return Err(already_initialized(&existing));
        }
        init_external(&root, slug)
    }

    pub fn init_repository(dir: &Path, slug: Option<&str>) -> Result<InitResult> {
        let root = resolve_external(dir)?;
        init_external(&root, slug)
    }

    /// Returns the repository-local Board that would compete with `dir`.
    /// A global Board is exempt: it is only an opt-in discovery fallback.
    pub fn conflicting_board_for(dir: &Path) -> Result<Option<PathBuf>> {
        if is_global_board(dir) || Self::is_board(dir) {
            return Ok(None);
        }
        let Some(repo_root) = git::toplevel_containing(dir) else {
            return Ok(None);
        };
        let repo_root = dunce::canonicalize(&repo_root).unwrap_or(repo_root);
        let common = git::common_dir_at(&repo_root)?;

        if let Some(target) = read_link_file(&common.join("orbit").join("link"))? {
            let (linked, _) = classify_link_target(&target)?;
            if linked != dir {
                return Ok(Some(linked));
            }
        }

        let main = main_checkout_for(&repo_root, &common).join(".orbit");
        if let Some(board) = resolve_orbit_dir(&main)
            && board.root() != dir
            && !is_global_board(board.root())
        {
            return Ok(Some(board.root().to_path_buf()));
        }
        if Self::is_board(&main) && main != dir && !is_global_board(&main) {
            return Ok(Some(main));
        }

        let legacy = legacy_local_path(&common);
        if legacy != dir && Self::is_board(&legacy) {
            return Ok(Some(legacy));
        }

        for parent in dir
            .parent()
            .into_iter()
            .flat_map(|parent| git::ancestors_through(parent, Some(repo_root.as_path())))
        {
            let candidate = parent.join(".orbit");
            if let Some(board) = resolve_orbit_dir(&candidate)
                && board.root() != dir
                && !is_global_board(board.root())
            {
                return Ok(Some(board.root().to_path_buf()));
            }
        }

        for path in git::worktree_paths(&repo_root)? {
            let path = dunce::canonicalize(&path).unwrap_or(path);
            if path == dir || is_global_board(&path) {
                continue;
            }
            if Self::is_board(&path) {
                return Ok(Some(path));
            }
            if let Some(board) = resolve_orbit_dir(&path.join(".orbit"))
                && board.root() != dir
                && !is_global_board(board.root())
            {
                return Ok(Some(board.root().to_path_buf()));
            }
        }
        Ok(None)
    }

    pub fn set_storage_mode(&self, storage: StorageMode) -> Result<CommitOutcome> {
        let _lock = self.lock_exclusive()?;
        let mut config = Config::load(&self.root)?;
        if config.board.storage == Some(storage) {
            return Ok(CommitOutcome::NoChanges);
        }
        config.board.storage = Some(storage);
        self.write_config(&config)?;
        self.commit("orbit: migrate board storage", true)
    }

    pub fn save_config<F>(&self, message: &str, mutator: F) -> Result<CommitOutcome>
    where
        F: FnOnce(&mut Config) -> Result<()>,
    {
        let mut config = Config::load(&self.root)?;
        mutator(&mut config)?;
        self.write_config(&config)?;
        self.commit(message, false)
    }

    fn write_config(&self, config: &Config) -> Result<()> {
        config.validate()?;
        let toml = config.to_toml()?;
        crate::atomic::write_atomic(&self.root.join("config.toml"), toml.as_bytes(), true)
    }

    /// Changes the Task-ID prefix on an empty Board. The caller must have
    /// decided that the change is wanted; this method re-checks and locks.
    pub fn set_prefix(&self, prefix: &str) -> Result<CommitOutcome> {
        let _lock = self.lock_exclusive()?;
        let mut config = Config::load(&self.root)?;
        if slug::slug_of_prefix(&config.id.prefix) == slug::slug_of_prefix(prefix) {
            return Ok(CommitOutcome::NoChanges);
        }

        let tasks = self.task_ids()?.len();
        if tasks > 0 {
            return Err(slug_locked_error(&config.id.prefix, prefix, tasks));
        }

        config.id.prefix = prefix.to_string();
        config.validate()?;
        let toml = config.to_toml()?;
        crate::atomic::write_atomic(&self.root.join("config.toml"), toml.as_bytes(), true)?;
        self.commit(&format!("orbit: set issue prefix to {prefix}"), false)
    }
}

pub(crate) fn slug_locked_error(current: &str, requested: &str, tasks: usize) -> OrbitError {
    let requested_slug = slug::slug_of_prefix(requested);
    OrbitError::new(
        code::SLUG_LOCKED,
        format!(
            "board prefix is `{current}`; cannot change it to `{requested}` because {tasks} task(s) exist; run `orbit slug migrate {requested_slug}` to rewrite all IDs, or keep the current prefix"
        ),
    )
    .with_details(serde_json::json!({
        "current": current,
        "requested": requested,
        "issue_count": tasks,
    }))
}

fn resolve_prefix(slug: Option<&str>) -> Result<String> {
    match slug {
        Some(slug) => slug::explicit_prefix(slug),
        None => Ok(task::DEFAULT_PREFIX.to_string()),
    }
}

fn init_external(dir: &Path, slug: Option<&str>) -> Result<InitResult> {
    let root = resolve_external(dir)?;
    let prefix = resolve_prefix(slug)?;

    if root.join("config.toml").exists() {
        return Err(already_initialized(&root));
    }

    let created_root = !root.exists();
    let created_git = !root.join(".git").exists();
    std::fs::create_dir_all(&root)
        .map_err(|error| OrbitError::io(format!("create {}", root.display()), error))?;

    let result = init_external_locked(&root, &prefix, created_git);
    if result.is_err() {
        // A failed init must not strand a half-created Board that blocks the
        // retry with ALREADY_INITIALIZED.
        let _ = std::fs::remove_file(root.join(".init.lock"));
        if created_git {
            let _ = std::fs::remove_dir_all(root.join(".git"));
        }
        if created_root {
            // Only succeeds while empty; also tidies the `.orbit` parent.
            let _ = std::fs::remove_dir(&root);
            if let Some(parent) = root.parent()
                && parent.file_name().is_some_and(|name| name == ".orbit")
            {
                let _ = std::fs::remove_dir(parent);
            }
        }
    }
    result
}

fn init_external_locked(root: &Path, prefix: &str, created_git: bool) -> Result<InitResult> {
    let _init_lock = BoardLock::acquire(&root.join(".init.lock"), 2000, true)?;

    if created_git {
        git::init_repo(root)?;
    }
    if git::has_head(root)? {
        return Err(OrbitError::config(format!(
            "{} is a Git repository with commits; use an empty directory for an external board",
            root.display()
        )));
    }

    for entry in std::fs::read_dir(root)
        .map_err(|error| OrbitError::io(format!("read {}", root.display()), error))?
        .flatten()
    {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name == ".git" || name == ".init.lock" {
            continue;
        }
        return Err(OrbitError::config(format!(
            "external board directory {} must be empty",
            root.display()
        )));
    }

    git::ensure_identity(root)?;
    git::set_head(root, "orbit")?;
    initialize_board_files(root, "orbit", true, prefix)
}

fn initialize_board_files(
    root: &Path,
    branch: &str,
    external: bool,
    prefix: &str,
) -> Result<InitResult> {
    let mut config = Config::default();
    config.id.prefix = prefix.to_string();
    config.validate()?;
    let config_toml = config.to_toml()?;

    write_file(&root.join("config.toml"), config_toml.as_bytes())?;
    write_file(
        &root.join(".gitignore"),
        b".lock\n.init.lock\n.tmp-orbit-*\ntasks/.tmp-orbit-*\ncomments/.tmp-orbit-*\n",
    )?;
    std::fs::create_dir_all(root.join("tasks")).map_err(|error| {
        OrbitError::io(format!("create {}", root.join("tasks").display()), error)
    })?;
    write_file(&root.join("tasks").join(".gitkeep"), b"")?;
    std::fs::create_dir_all(root.join("comments")).map_err(|error| {
        OrbitError::io(format!("create {}", root.join("comments").display()), error)
    })?;
    write_file(&root.join("comments").join(".gitkeep"), b"")?;

    git::commit(root, "orbit: initialize board")?;

    Ok(InitResult {
        board: root.to_path_buf(),
        branch: branch.to_string(),
        external,
        prefix: prefix.to_string(),
        storage: StorageMode::Repository,
    })
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    std::fs::write(path, bytes)
        .map_err(|error| OrbitError::io(format!("write {}", path.display()), error))
}

/// The verdict [`Board::at_root`] computes without a discovery pass: the
/// `layout_needs_migration` classifier an explicit `--dir` pass runs, plus
/// the legacy-local signal discovery's `flagged_legacy` carries for a
/// directly-named retired `<git-common-dir>/orbit/board` store.
fn at_root_migration_verdict(root: &Path, storage: Option<StorageMode>) -> bool {
    layout_needs_migration(root, None, storage, false)
        || legacy_local_board_for(root).is_some_and(|legacy| legacy == root)
}

/// The one Legacy layout classifier: whether a resolved Board folder uses a
/// pre-ADR-0019 layout or configuration that `orbit migrate` must convert.
/// `flagged_legacy` carries discovery's own legacy finding (a linked or
/// explicitly-named layout whose shape this function does not re-derive);
/// `ambiguous` alone does not gate — the selected Board may already be
/// standalone while a shadowed legacy Board remains for `doctor` to report.
fn layout_needs_migration(
    root: &Path,
    orbit_dir: Option<&Path>,
    storage: Option<StorageMode>,
    flagged_legacy: bool,
) -> bool {
    // `board.storage` only existed to pick a worktree or in-repo layout.
    if storage.is_some() {
        return true;
    }
    // A Board backed by a Git worktree of another repository.
    if root.join(".git").is_file() {
        return true;
    }
    // Every Board is a standalone repository. A Board folder without its
    // own `.git` — a plain directory, or the legacy `.git/orbit/board`
    // store reached through an explicit `--dir` — predates ADR 0019.
    if !root.join(".git").exists() {
        return true;
    }
    let root_name = root.file_name().and_then(|name| name.to_str());
    let parent_name = root
        .parent()
        .and_then(|parent| parent.file_name())
        .and_then(|name| name.to_str());
    // A Board folder sitting directly in an Orbit folder, or in the
    // retired `.board` folder: both predate `.orbit/board`.
    if root_name == Some(ORBIT_DIR) || parent_name == Some(LEGACY_BOARD_DIR) {
        return true;
    }
    // A legacy `<workspace>/board` folder: named `board`, outside any Git
    // working tree, and not anchored by an Orbit folder. Anchored Boards
    // (`.orbit/board` hidden or a `board` pointer) are already covered by
    // the checks above.
    let anchored = orbit_dir.is_some_and(|orbit| orbit != root)
        || root
            .parent()
            .is_some_and(|parent| parent.join(ORBIT_DIR).exists());
    if !anchored
        && root_name == Some(BOARD_DIR)
        && parent_name != Some(ORBIT_DIR)
        && root
            .parent()
            .is_some_and(|parent| !crate::git::is_git_repo(parent))
    {
        return true;
    }
    flagged_legacy
}

fn resolve_explicit(dir: &Path, start: &Path, discovery: &mut Discovery) {
    let root = match resolve_external_at(dir, start) {
        Ok(root) => root,
        Err(error) => {
            discovery
                .steps
                .push(DiscoveryStep::missing(DiscoverySource::Dir));
            discovery.error = Some(error);
            return;
        }
    };
    // An Orbit folder passed directly resolves its Board (`board/` or the
    // `board` pointer); a Board folder passed directly is used as-is.
    let orbit_board = if root.file_name().and_then(|name| name.to_str()) == Some(ORBIT_DIR) {
        resolve_orbit_dir(&root)
    } else {
        resolve_orbit_dir(&root.join(ORBIT_DIR))
    };
    let legacy_nested = root.join(BOARD_DIR);
    let legacy_board = root.join(LEGACY_BOARD_DIR);
    let (selected_root, workspace, legacy, orbit_dir) = if Board::is_board(&root) {
        (root.clone(), false, false, None)
    } else if let Some(board) = orbit_board {
        let legacy = board.is_legacy();
        (
            board.root().to_path_buf(),
            !legacy,
            legacy,
            Some(board.orbit().to_path_buf()),
        )
    } else if Board::is_board(&legacy_nested) {
        (legacy_nested, true, true, None)
    } else if Board::is_board(&legacy_board) {
        (legacy_board, true, true, None)
    } else {
        discovery
            .steps
            .push(DiscoveryStep::new(DiscoverySource::Dir, Some(root.clone())));
        discovery.error = Some(OrbitError::board_not_found());
        return;
    };
    let mut step = DiscoveryStep::new(DiscoverySource::Dir, Some(root.clone()));
    step.found = true;
    step.selected = true;
    discovery.root = Some(selected_root.clone());
    discovery.orbit_dir = orbit_dir;
    discovery.source = DiscoverySource::Dir;
    if legacy {
        let warning = format!(
            "{LEGACY_LAYOUT}: using legacy Workspace Board at {}",
            selected_root.display()
        );
        discovery.legacy = Some(warning.clone());
        push_warning(&mut discovery.warnings, warning);
    }
    let legacy_orbit = root.join(ORBIT_DIR);
    if workspace && selected_root != legacy_orbit && Board::is_board(&legacy_orbit) {
        discovery.ambiguous = Some((selected_root.clone(), legacy_orbit.clone()));
        push_warning(
            &mut discovery.warnings,
            format!(
                "{AMBIGUOUS_BOARD}: both Workspace Board {} and legacy Board {} exist; using {}",
                selected_root.display(),
                legacy_orbit.display(),
                selected_root.display()
            ),
        );
    }
    if !workspace {
        match legacy_local_board_for(&selected_root) {
            Some(other) if other == selected_root => {
                let warning = format!(
                    "{LEGACY_LAYOUT}: using legacy Board at {}",
                    selected_root.display()
                );
                discovery.legacy = Some(warning.clone());
                push_warning(&mut discovery.warnings, warning);
            }
            Some(other) => {
                discovery.ambiguous = Some((selected_root.clone(), other.clone()));
                warn_if_ambiguous(&mut discovery.warnings, &selected_root, &other);
            }
            None => {}
        }
    }
    discovery.steps.push(step);
}

/// Board resolution order: `--dir`/`ORBIT_DIR`, the repository link pointer,
/// the nearest `.orbit` walking up across Git boundaries, the same walk
/// restarted from a worktree's main checkout, then nothing. A Board in the
/// home directory is an ordinary Board found by that walk — there is no
/// special global fallback.
fn resolve_from(cwd: &Path, discovery: &mut Discovery) {
    if let Some(repo_root) = git::toplevel_containing(cwd) {
        let repo_root = dunce::canonicalize(&repo_root).unwrap_or(repo_root);
        let common = match git::common_dir_at(&repo_root) {
            Ok(common) => common,
            Err(error) => {
                discovery.error = Some(error);
                return;
            }
        };
        let main_checkout = main_checkout_for(&repo_root, &common);
        let legacy_local = legacy_local_path(&common);

        // 1. The link pointer shared by every worktree of this repository.
        let link = common.join("orbit").join("link");
        let mut link_root = None;
        let mut link_nested = false;
        match read_link_file(&link) {
            Ok(Some(target)) => match classify_link_target(&target) {
                Ok((root, nested)) => {
                    link_root = Some(root);
                    link_nested = nested;
                }
                Err(error) => discovery.error = Some(error),
            },
            Ok(None) => {}
            Err(error) => discovery.error = Some(error),
        }
        discovery.steps.push(DiscoveryStep::new(
            DiscoverySource::Link,
            Some(link.clone()),
        ));
        let link_step = discovery.steps.len() - 1;
        discovery.steps[link_step].found = link_root.is_some();

        // 2. The nearest `.orbit` walking up from the current directory,
        //    across Git boundaries.
        let nearest = nearest_orbit_board(cwd);
        discovery.steps.push(DiscoveryStep::new(
            DiscoverySource::Nearest,
            nearest.as_ref().map(orbit_root),
        ));

        // 3. The same walk restarted from the worktree's main checkout. Only
        //    a linked worktree can resolve differently: for the main checkout
        //    itself the first walk already covered these ancestors.
        let main_walk = if dunce::canonicalize(&main_checkout)
            .unwrap_or_else(|_| main_checkout.clone())
            != repo_root
        {
            nearest_orbit_board(&main_checkout)
        } else {
            None
        };
        let mut main_step = DiscoveryStep::new(
            DiscoverySource::MainCheckout,
            main_walk.as_ref().map(orbit_root),
        );
        if main_walk.is_none() && main_step.path.is_none() {
            main_step.note = Some(
                "not a linked worktree; the nearest walk already covered the main checkout"
                    .to_string(),
            );
        }
        discovery.steps.push(main_step);

        // The retired in-Git store stays visible in the trace so `doctor`
        // can point at `orbit migrate`; it never wins over a real Board.
        discovery.steps.push(DiscoveryStep::new(
            DiscoverySource::LegacyLocal,
            Some(legacy_local.clone()),
        ));

        let selected = if discovery.error.is_some() {
            None
        } else if let Some(root) = link_root {
            if link_nested {
                let warning = format!(
                    "{LEGACY_LAYOUT}: linked Board is nested at {}",
                    root.display()
                );
                discovery.legacy = Some(warning.clone());
                push_warning(&mut discovery.warnings, warning);
            }
            Some((DiscoverySource::Link, root))
        } else if let Some(board) = nearest {
            discovery.orbit_dir = Some(board.orbit().to_path_buf());
            let (root, legacy) = orbit_selection(&board);
            if legacy {
                let warning = format!(
                    "{LEGACY_LAYOUT}: using a legacy Board directly at {}",
                    root.display()
                );
                discovery.legacy = Some(warning.clone());
                push_warning(&mut discovery.warnings, warning);
            }
            warn_if_ambiguous(&mut discovery.warnings, &root, &legacy_local);
            Some((DiscoverySource::Nearest, root))
        } else if let Some(board) = main_walk {
            discovery.orbit_dir = Some(board.orbit().to_path_buf());
            let (root, legacy) = orbit_selection(&board);
            if legacy {
                let warning = format!(
                    "{LEGACY_LAYOUT}: using a legacy Board at {}",
                    root.display()
                );
                discovery.legacy = Some(warning.clone());
                push_warning(&mut discovery.warnings, warning);
            }
            warn_if_ambiguous(&mut discovery.warnings, &root, &legacy_local);
            Some((DiscoverySource::MainCheckout, root))
        } else if Board::is_board(&legacy_local) {
            let warning = format!(
                "{LEGACY_LAYOUT}: using legacy Board at {}",
                legacy_local.display()
            );
            discovery.legacy = Some(warning.clone());
            push_warning(&mut discovery.warnings, warning);
            Some((DiscoverySource::LegacyLocal, legacy_local.clone()))
        } else {
            None
        };

        if Board::is_board(&legacy_local)
            && let Some((_, root)) = &selected
            && root != &legacy_local
        {
            discovery.ambiguous = Some((root.clone(), legacy_local.clone()));
        }

        match selected {
            Some((source, root)) => {
                discovery.source = source;
                discovery.root = Some(root);
                for step in &mut discovery.steps {
                    if step.source == source {
                        step.selected = true;
                        break;
                    }
                }
            }
            None if discovery.error.is_none() => {
                discovery.error = Some(OrbitError::board_not_found());
            }
            None => {}
        }
        return;
    }

    // Outside a Git working tree there is no link pointer and no main
    // checkout: the walk up from the current directory is the whole search.
    let nearest = nearest_orbit_board(cwd);
    discovery.steps.push(DiscoveryStep::new(
        DiscoverySource::Nearest,
        nearest.as_ref().map(orbit_root),
    ));

    if let Some(board) = nearest {
        discovery.orbit_dir = Some(board.orbit().to_path_buf());
        discovery.source = DiscoverySource::Nearest;
        let (root, legacy) = orbit_selection(&board);
        if legacy || root.file_name().and_then(|name| name.to_str()) == Some(".orbit") {
            let warning = format!(
                "{LEGACY_LAYOUT}: using a legacy Board directly at {}",
                root.display()
            );
            discovery.legacy = Some(warning.clone());
            push_warning(&mut discovery.warnings, warning);
        }
        discovery.root = Some(root);
        discovery.steps[0].selected = true;
    } else {
        discovery.error = Some(OrbitError::board_not_found());
    }
}

pub(crate) fn resolve_external(dir: &Path) -> Result<PathBuf> {
    let cwd = std::env::current_dir()
        .map_err(|error| OrbitError::io("resolve current directory", error))?;
    resolve_external_at(dir, &cwd)
}

/// Resolves `dir` against `base` when relative and canonicalizes the result.
pub(crate) fn resolve_external_at(dir: &Path, base: &Path) -> Result<PathBuf> {
    let root = if dir.is_absolute() {
        dir.to_path_buf()
    } else {
        base.join(dir)
    };
    if let Ok(canonical) = dunce::canonicalize(&root) {
        return Ok(canonical);
    }

    let mut missing = Vec::new();
    let mut existing = root.as_path();
    while !existing.exists() {
        let Some(name) = existing.file_name() else {
            return Ok(root);
        };
        missing.push(name.to_os_string());
        let Some(parent) = existing.parent() else {
            return Ok(root);
        };
        existing = parent;
    }
    let Ok(mut canonical) = dunce::canonicalize(existing) else {
        return Ok(root);
    };
    for component in missing.iter().rev() {
        canonical.push(component);
    }
    Ok(canonical)
}

fn is_global_board(path: &Path) -> bool {
    let Some(home) = git::home_dir() else {
        return false;
    };
    let orbit = home.join(ORBIT_DIR);
    // The global Board folder is `~/.orbit` itself (legacy) or the Board the
    // Orbit folder resolves to — `~/.orbit/board` hidden or a visible folder.
    path == orbit || resolve_orbit_dir(&orbit).is_some_and(|board| board.root() == path)
}

/// The Board folder an Orbit folder resolves to, plus whether that resolution
/// is a pre-ADR-0019 layout `orbit migrate` must convert.
fn orbit_selection(board: &OrbitBoard) -> (PathBuf, bool) {
    (board.root().to_path_buf(), board.is_legacy())
}

/// The Board folder an `OrbitBoard` resolves to, for discovery steps.
fn orbit_root(board: &OrbitBoard) -> PathBuf {
    board.root().to_path_buf()
}

/// The nearest `.orbit` folder anchoring a Board, walking up from `start`
/// across Git boundaries all the way to the filesystem root. A Board in the
/// user's home directory is found here like any other ancestor Board.
fn nearest_orbit_board(start: &Path) -> Option<OrbitBoard> {
    for dir in git::ancestors_through(start, None) {
        if let Some(board) = resolve_orbit_dir(&dir.join(".orbit")) {
            return Some(board);
        }
    }
    None
}

/// Directory names that locate a Board relative to a Workspace or repository.
pub(crate) const ORBIT_DIR: &str = ".orbit";
pub(crate) const BOARD_DIR: &str = "board";
pub(crate) const LEGACY_BOARD_DIR: &str = ".board";
pub(crate) const CACHE_DIR: &str = "cache";

/// How an Orbit folder `.orbit` resolves to a Board folder (ADR 0019):
/// `board/` is the hidden default, a `board` pointer file names a visible
/// Board folder, and a Board directly inside `.orbit` is a legacy layout.
/// Every variant carries the `.orbit` folder and the resolved Board root.
#[derive(Debug, Clone)]
pub(crate) enum OrbitBoard {
    /// `.orbit/board/` is itself the Board folder.
    Hidden { orbit: PathBuf, root: PathBuf },
    /// `.orbit/board` is a pointer file to a visible Board folder.
    Visible { orbit: PathBuf, root: PathBuf },
    /// `.orbit` is itself a Board: a pre-ADR-0019 layout that `orbit migrate`
    /// must convert.
    Legacy { orbit: PathBuf, root: PathBuf },
}

impl OrbitBoard {
    /// The resolved Board folder.
    pub(crate) fn root(&self) -> &Path {
        match self {
            Self::Hidden { root, .. } | Self::Visible { root, .. } | Self::Legacy { root, .. } => {
                root
            }
        }
    }

    /// The `.orbit` folder the resolution went through.
    pub(crate) fn orbit(&self) -> &Path {
        match self {
            Self::Hidden { orbit, .. }
            | Self::Visible { orbit, .. }
            | Self::Legacy { orbit, .. } => orbit,
        }
    }

    /// Whether the resolution is a pre-ADR-0019 layout.
    pub(crate) fn is_legacy(&self) -> bool {
        matches!(self, Self::Legacy { .. })
    }
}

/// Resolves an Orbit folder to its Board folder, if it anchors one.
pub(crate) fn resolve_orbit_dir(orbit: &Path) -> Option<OrbitBoard> {
    let hidden = orbit.join(BOARD_DIR);
    if hidden.is_dir() && Board::is_board(&hidden) {
        return Some(OrbitBoard::Hidden {
            orbit: orbit.to_path_buf(),
            root: hidden,
        });
    }
    if hidden.is_file() {
        if let Ok(Some(target)) = read_pointer_file(&hidden)
            && Board::is_board(&target)
        {
            return Some(OrbitBoard::Visible {
                orbit: orbit.to_path_buf(),
                root: target,
            });
        }
        return None;
    }
    if Board::is_board(orbit) {
        return Some(OrbitBoard::Legacy {
            orbit: orbit.to_path_buf(),
            root: orbit.to_path_buf(),
        });
    }
    None
}

/// The `.orbit` folder anchoring `root` when the Board sits at the canonical
/// `.orbit/board` path.
fn discovery_orbit_dir(root: &Path) -> Option<PathBuf> {
    let parent = root.parent()?;
    (parent.file_name().and_then(|name| name.to_str()) == Some(ORBIT_DIR))
        .then(|| parent.to_path_buf())
}

/// Reads the `.orbit/board` pointer file naming a visible Board folder.
pub(crate) fn read_pointer_file(path: &Path) -> Result<Option<PathBuf>> {
    let content = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(OrbitError::io(format!("read {}", path.display()), error)),
    };
    let value = content.trim();
    if value.is_empty() {
        return Ok(None);
    }
    let candidate = PathBuf::from(value);
    if !candidate.is_absolute() {
        return Err(OrbitError::config(format!(
            "{} must contain an absolute path; fix it or re-run `orbit migrate`",
            path.display()
        )));
    }
    Ok(Some(candidate))
}

/// Writes the `.orbit/board` pointer file naming a visible Board folder.
pub(crate) fn write_pointer_file(orbit: &Path, board: &Path) -> Result<()> {
    let path = orbit.join(BOARD_DIR);
    crate::atomic::write_atomic(&path, format!("{}\n", board.display()).as_bytes(), true)
}

/// The Board cache directory beside the Board folder: `<orbit>/cache` when
/// the Orbit folder is known, else `<root>/../cache` for `.orbit/board`.
pub fn board_cache_dir(board: &Board) -> PathBuf {
    if let Some(orbit) = &board.orbit_dir {
        return orbit.join(CACHE_DIR);
    }
    board
        .root
        .parent()
        .filter(|parent| parent.file_name().and_then(|name| name.to_str()) == Some(ORBIT_DIR))
        .map(|parent| parent.join(CACHE_DIR))
        .unwrap_or_else(|| board.root.join(CACHE_DIR))
}

/// Every Board that sits beside or under `workspace` other than its Workspace
/// Board: the workspace-level legacy layouts plus child-repository Boards.
/// Canonical, sorted, and deduplicated.
#[cfg(test)]
pub(crate) fn workspace_local_boards(workspace: &Path) -> Result<Vec<PathBuf>> {
    let mut found: Vec<PathBuf> = [LEGACY_BOARD_DIR, BOARD_DIR, ORBIT_DIR]
        .iter()
        .map(|name| workspace.join(name))
        .filter(|candidate| Board::is_board(candidate))
        .collect();
    found.extend(workspace_child_boards(workspace)?);
    let mut found: Vec<PathBuf> = found
        .into_iter()
        .map(|path| dunce::canonicalize(&path).unwrap_or(path))
        .collect();
    found.sort();
    found.dedup();
    Ok(found)
}

/// Enumerates every Board inside Git repositories nested under `workspace`,
/// depth-first. Skips `.git`, `.orbit`, and `.board` directories and does not
/// descend into nested repositories; for each child repository it reports the
/// `.orbit` Board first, then the legacy common-dir `orbit/board`.
#[cfg(test)]
pub(crate) fn workspace_child_boards(workspace: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    if !workspace.exists() {
        return Ok(found);
    }
    let mut pending = vec![workspace.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for path in git::child_directories(&directory, false)? {
            let path = path?;
            let name = path.file_name();
            if name == Some(std::ffi::OsStr::new(ORBIT_DIR))
                || name == Some(std::ffi::OsStr::new(".git"))
                || name == Some(std::ffi::OsStr::new(LEGACY_BOARD_DIR))
            {
                continue;
            }
            if path.join(".git").exists() {
                let local = path.join(ORBIT_DIR);
                if let Some(board) = resolve_orbit_dir(&local) {
                    found.push(board.root().to_path_buf());
                }
                if let Ok(common) = git::common_dir_at(&path) {
                    let legacy = common.join("orbit").join(BOARD_DIR);
                    if Board::is_board(&legacy) && !found.contains(&legacy) {
                        found.push(legacy);
                    }
                }
                continue;
            }
            pending.push(path);
        }
    }
    Ok(found)
}

/// The `.git/info/exclude` entries needed to hide an Orbit folder — and an
/// optional visible Board folder — inside a Git working tree. Reports only;
/// use `ensure_orbit_excluded` to write them. `.gitignore` is never touched.
pub fn orbit_exclude_entries(orbit: &Path, visible_board: Option<&Path>) -> Result<Vec<String>> {
    let mut entries = Vec::new();
    if let Some((_, entry)) = worktree_exclusion(orbit)? {
        entries.push(entry);
    }
    if let Some(board) = visible_board
        && let Some((_, entry)) = worktree_exclusion(board)?
        && !entries.contains(&entry)
    {
        entries.push(entry);
    }
    Ok(entries)
}

/// Writes the `.git/info/exclude` entries hiding an Orbit folder and an
/// optional visible Board folder inside a Git working tree (ADR 0019).
pub fn ensure_orbit_excluded(orbit: &Path, visible_board: Option<&Path>) -> Result<Vec<String>> {
    let mut entries = Vec::new();
    if let Some((repo, entry)) = worktree_exclusion(orbit)? {
        git::ensure_exclude_entry(&repo, orbit)?;
        entries.push(entry);
    }
    if let Some(board) = visible_board
        && let Some((repo, entry)) = worktree_exclusion(board)?
    {
        git::ensure_exclude_entry(&repo, board)?;
        if !entries.contains(&entry) {
            entries.push(entry);
        }
    }
    Ok(entries)
}

pub(crate) fn main_checkout_for(repo_root: &Path, common: &Path) -> PathBuf {
    if common.file_name().and_then(|name| name.to_str()) == Some(".git")
        && let Some(parent) = common.parent()
    {
        return parent.to_path_buf();
    }
    repo_root.to_path_buf()
}

pub(crate) fn worktree_exclusion(root: &Path) -> Result<Option<(PathBuf, String)>> {
    let mut anchor = root;
    if let Some(repo_root) = git::toplevel_containing(root) {
        let repo_root = dunce::canonicalize(&repo_root).unwrap_or(repo_root);
        if repo_root != root {
            let entry = git::exclude_entry_for(&repo_root, root)?;
            return Ok(Some((repo_root, entry)));
        }
        if let Some(parent) = root.parent() {
            anchor = parent;
        }
    }
    let Some(repo_root) = git::toplevel_containing(anchor) else {
        return Ok(None);
    };
    let repo_root = dunce::canonicalize(&repo_root).unwrap_or(repo_root);
    let entry = git::exclude_entry_for(&repo_root, root)?;
    Ok(Some((repo_root, entry)))
}

fn legacy_local_path(common: &Path) -> PathBuf {
    common.join("orbit").join("board")
}

fn legacy_local_board_for(root: &Path) -> Option<PathBuf> {
    // A standalone Board folder is its own Git repository; when it sits inside
    // a code repository's working tree, the legacy Board belongs to that
    // enclosing repository's common dir, so look one level out as well.
    let repo = git::toplevel_containing(root)
        .filter(|toplevel| {
            dunce::canonicalize(toplevel).unwrap_or_else(|_| toplevel.clone()) != root
        })
        .or_else(|| root.parent().and_then(git::toplevel_containing));
    if let Some(repo) = repo
        && let Ok(common) = git::common_dir_at(&repo)
    {
        let legacy = legacy_local_path(&common);
        if Board::is_board(&legacy) {
            return Some(legacy);
        }
    }

    if root.file_name().and_then(|name| name.to_str()) == Some("board") {
        let orbit = root.parent()?;
        let common = orbit.parent()?;
        if orbit.file_name().and_then(|name| name.to_str()) == Some("orbit")
            && common.join("HEAD").is_file()
            && Board::is_board(root)
        {
            return Some(root.to_path_buf());
        }
    }
    None
}

fn legacy_local_lock_for(root: &Path) -> Option<PathBuf> {
    if let Some(repo) = git::toplevel_containing(root)
        && let Ok(common) = git::common_dir_at(&repo)
    {
        let legacy = legacy_local_path(&common);
        if root == legacy {
            return Some(common.join("orbit").join("lock"));
        }
    }

    if root.file_name().and_then(|name| name.to_str()) == Some("board") {
        let orbit = root.parent()?;
        let common = orbit.parent()?;
        if orbit.file_name().and_then(|name| name.to_str()) == Some("orbit")
            && common.join("HEAD").is_file()
        {
            return Some(orbit.join("lock"));
        }
    }
    None
}

pub(crate) fn classify_link_target(path: &Path) -> Result<(PathBuf, bool)> {
    Board::resolve_target(path).map_err(|_| {
        OrbitError::new(
            code::LINK_NOT_FOUND,
            format!(
                "the linked Board at {} is missing; restore it or re-add the repository with `orbit repo add`",
                path.display()
            ),
        )
    })
}

fn link_not_found(path: &Path) -> OrbitError {
    OrbitError::new(
        code::LINK_NOT_FOUND,
        format!(
            "no Orbit Board found at {}; run `orbit init {}` to create one or pass an existing Orbit folder",
            path.display(),
            path.display()
        ),
    )
}

fn warn_if_ambiguous(warnings: &mut Vec<String>, root: &Path, legacy: &Path) {
    if root != legacy && Board::is_board(root) && Board::is_board(legacy) {
        push_warning(
            warnings,
            format!(
                "{AMBIGUOUS_BOARD}: both {} and legacy Board {} exist; using {}",
                root.display(),
                legacy.display(),
                root.display()
            ),
        );
    }
}

fn push_warning(warnings: &mut Vec<String>, warning: String) {
    if !warnings.iter().any(|existing| existing == &warning) {
        warnings.push(warning);
    }
}

pub(crate) fn read_link_file(path: &Path) -> Result<Option<PathBuf>> {
    let content = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(OrbitError::io(format!("read {}", path.display()), error)),
    };
    let value = content.trim();
    if value.is_empty() {
        return Err(OrbitError::config(format!(
            "{} is empty; delete it or re-add the repository with `orbit repo add`",
            path.display()
        )));
    }
    let candidate = PathBuf::from(value);
    if !candidate.is_absolute() {
        return Err(OrbitError::config(format!(
            "{} must contain an absolute path; fix it or re-add the repository with `orbit repo add`",
            path.display()
        )));
    }
    Ok(Some(candidate))
}

pub(crate) fn already_initialized(path: &Path) -> OrbitError {
    OrbitError::new(
        code::ALREADY_INITIALIZED,
        format!("an Orbit board already exists at {}", path.display()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal Board folder: `config.toml` makes `Board::is_board` true.
    fn board_files(root: &Path) {
        std::fs::create_dir_all(root).unwrap();
        std::fs::write(root.join("config.toml"), "").unwrap();
    }

    /// A post-ADR-0019 Board: its own `.git` folder marks it standalone.
    fn standalone_board(root: &Path) {
        board_files(root);
        std::fs::create_dir_all(root.join(".git")).unwrap();
    }

    #[test]
    fn discovery_walks_up_to_the_nearest_orbit_board() {
        let dir = tempfile::tempdir().unwrap();
        let workspace = dir.path().join("acme");
        let board = workspace.join(".orbit").join("board");
        standalone_board(&board);
        let start = workspace.join("projects/api");
        std::fs::create_dir_all(&start).unwrap();

        let discovery = Board::discovery_at(&start, None);

        let board = dunce::canonicalize(&board).unwrap();
        assert_eq!(discovery.root.as_deref(), Some(board.as_path()));
        assert_eq!(discovery.source, DiscoverySource::Nearest);
        assert_eq!(
            discovery
                .steps
                .iter()
                .map(|step| step.source)
                .collect::<Vec<_>>(),
            vec![DiscoverySource::Nearest]
        );
        assert!(discovery.steps[0].selected);
        assert!(!discovery.needs_migration);
    }

    #[test]
    fn discovery_records_the_resolution_order_inside_a_repository() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        git::init_repo(&repo).unwrap();

        // The link pointer wins over the nearest `.orbit` Board.
        let linked = dir.path().join("linked-board");
        standalone_board(&linked);
        Board::write_link_at(&repo.join(".git"), &linked).unwrap();
        standalone_board(&repo.join(".orbit").join("board"));

        let discovery = Board::discovery_at(&repo, None);

        assert_eq!(
            discovery
                .steps
                .iter()
                .map(|step| step.source)
                .collect::<Vec<_>>(),
            vec![
                DiscoverySource::Link,
                DiscoverySource::Nearest,
                DiscoverySource::MainCheckout,
                DiscoverySource::LegacyLocal,
            ]
        );
        let linked = dunce::canonicalize(&linked).unwrap();
        assert_eq!(discovery.source, DiscoverySource::Link);
        assert_eq!(discovery.root.as_deref(), Some(linked.as_path()));
        assert!(discovery.steps[0].selected);
        assert!(discovery.steps[1].found);
        assert!(!discovery.needs_migration);
    }

    #[test]
    fn discovery_marks_the_legacy_local_board_as_needing_migration() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        git::init_repo(&repo).unwrap();
        board_files(&repo.join(".git/orbit/board"));

        let discovery = Board::discovery_at(&repo, None);

        assert_eq!(discovery.source, DiscoverySource::LegacyLocal);
        assert!(discovery.needs_migration);
        assert!(discovery.legacy.is_some());
    }

    #[test]
    fn discovery_marks_an_explicit_legacy_workspace_board_as_needing_migration() {
        let dir = tempfile::tempdir().unwrap();
        let workspace = dir.path().join("acme");
        board_files(&workspace.join("board"));

        let discovery = Board::discovery_at(dir.path(), Some(&workspace));

        let board = dunce::canonicalize(workspace.join("board")).unwrap();
        assert_eq!(discovery.source, DiscoverySource::Dir);
        assert_eq!(discovery.root.as_deref(), Some(board.as_path()));
        assert!(discovery.needs_migration);
        assert!(discovery.legacy.is_some());
    }

    #[test]
    fn discovery_marks_a_standalone_board_as_current() {
        let dir = tempfile::tempdir().unwrap();
        let board = dir.path().join("standalone");
        standalone_board(&board);

        let discovery = Board::discovery_at(dir.path(), Some(&board));

        assert_eq!(discovery.source, DiscoverySource::Dir);
        assert_eq!(
            discovery.root.as_deref(),
            Some(dunce::canonicalize(&board).unwrap().as_path())
        );
        assert!(!discovery.needs_migration);
    }

    #[test]
    fn discovered_board_carries_the_discovery_verdict() {
        // A linked Board nested at `<repo>/board` inside a Git working tree is
        // legacy only through discovery's flag: its shape alone (a standalone
        // `board` folder inside a repository) does not mark it. The Board must
        // still report the verdict discovery computed.
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        git::init_repo(&repo).unwrap();
        let host = dir.path().join("host");
        git::init_repo(&host).unwrap();
        standalone_board(&host.join("board"));
        Board::write_link_at(&repo.join(".git"), &host).unwrap();

        let mut discovery = Board::discovery_at(&repo, None);
        assert!(discovery.needs_migration);
        assert!(discovery.legacy.is_some());

        let board = Board::from_discovery(&mut discovery).unwrap();
        assert!(board.needs_migration());
    }

    #[test]
    fn at_root_reports_the_same_verdict_discovery_computed() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        git::init_repo(&repo).unwrap();
        board_files(&repo.join(".git/orbit/board"));

        let discovery = Board::discovery_at(&repo, None);
        assert!(discovery.needs_migration);

        let board = Board::at_root(discovery.root.clone().unwrap(), Vec::new()).unwrap();
        assert_eq!(board.needs_migration(), discovery.needs_migration);
    }

    #[test]
    fn at_root_reports_a_standalone_board_as_current() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("standalone");
        standalone_board(&root);
        let root = dunce::canonicalize(&root).unwrap();

        let discovery = Board::discovery_at(dir.path(), Some(&root));
        assert!(!discovery.needs_migration);

        let board = Board::at_root(root, Vec::new()).unwrap();
        assert!(!board.needs_migration());
    }

    #[test]
    fn workspace_local_boards_finds_legacy_and_nested_child_boards() {
        let dir = tempfile::tempdir().unwrap();
        let workspace = dir.path();
        let board = |path: PathBuf| {
            std::fs::create_dir_all(&path).unwrap();
            std::fs::write(path.join("config.toml"), "").unwrap();
        };
        board(workspace.join(LEGACY_BOARD_DIR));
        for repo in ["alpha", "group/beta"] {
            std::fs::create_dir_all(workspace.join(repo).join(".git")).unwrap();
            board(workspace.join(repo).join(ORBIT_DIR));
        }
        // The Workspace Board itself and a repository without a Board are not sources.
        board(workspace.join(ORBIT_DIR).join(BOARD_DIR));
        std::fs::create_dir_all(workspace.join("gamma/.git")).unwrap();

        let found = workspace_local_boards(workspace).unwrap();
        let root = dunce::canonicalize(workspace).unwrap();
        let mut expected = vec![
            root.join(LEGACY_BOARD_DIR),
            root.join("alpha").join(ORBIT_DIR),
            root.join("group/beta").join(ORBIT_DIR),
        ];
        expected.sort();
        assert_eq!(found, expected);
    }

    #[test]
    fn failed_commit_sets_commit_failed() {
        // A directory outside any Git repository makes `git status` fail.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("task.md"), "x").unwrap();
        let board = Board {
            root: dir.path().to_path_buf(),
            lock_path: dir.path().join(".lock"),
            config: Config::default(),
            warnings: Vec::new(),
            orbit_dir: None,
            needs_migration: false,
            commit_failed: Default::default(),
        };
        assert!(!board.commit_failed());
        assert!(matches!(
            board.commit("orbit: test", false).unwrap(),
            CommitOutcome::Failed(_)
        ));
        assert!(board.commit_failed());
    }

    #[test]
    fn config_round_trips() {
        let config = Config::default();
        let toml = config.to_toml().unwrap();
        let parsed: Config = toml::from_str(&toml).unwrap();

        assert_eq!(parsed.board.branch, "orbit");
        assert_eq!(parsed.board.lease_minutes, 30);
        assert_eq!(
            parsed.board.non_ready_labels,
            vec!["needs-triage", "needs-info", "ready-for-human"]
        );
        assert_eq!(parsed.id.length, 6);
        assert_eq!(parsed.id.prefix, "orb-");
    }

    #[test]
    fn config_rejects_invalid_values() {
        let mut config = Config::default();
        config.id.length = 3;
        assert_eq!(config.validate().unwrap_err().code, code::CONFIG_ERROR);

        let mut config = Config::default();
        config.board.default_priority = "urgent".to_string();
        assert_eq!(config.validate().unwrap_err().code, code::CONFIG_ERROR);

        let mut config = Config::default();
        config.board.priorities = vec!["high".to_string(), "high".to_string()];
        assert_eq!(config.validate().unwrap_err().code, code::CONFIG_ERROR);

        let mut config = Config::default();
        config.board.non_ready_labels = vec!["Has Space".to_string()];
        assert_eq!(config.validate().unwrap_err().code, code::CONFIG_ERROR);

        let mut config = Config::default();
        config.id.prefix = "orb.v2-".to_string();
        assert_eq!(config.validate().unwrap_err().code, code::CONFIG_ERROR);

        let mut config = Config::default();
        config.id.prefix = "Orb-".to_string();
        assert_eq!(config.validate().unwrap_err().code, code::CONFIG_ERROR);
    }

    #[test]
    fn accepted_id_prefixes_round_trip_and_validate() {
        let mut config = Config::default();
        config.id.accepted_prefixes = vec!["legacy-".to_string()];
        config.validate().unwrap();
        assert!(config.id.is_valid_task_id("legacy-a7b2c9"));

        let serialized = config.to_toml().unwrap();
        let restored: Config = toml::from_str(&serialized).unwrap();
        assert_eq!(restored.id.accepted_prefixes, vec!["legacy-"]);

        config.id.accepted_prefixes.push("legacy-".to_string());
        assert_eq!(config.validate().unwrap_err().code, code::CONFIG_ERROR);
    }

    #[test]
    fn issue_model_loads_and_validates() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("config.toml"),
            "[board]\ndefault_type = \"bug\"\n\n[[board.types]]\nname = \"epic\"\n\n[[board.types]]\nname = \"bug\"\nrequired = [\"area\"]\n\n[[board.hierarchy]]\ntypes = [\"epic\"]\n\n[[board.hierarchy]]\ntypes = [\"bug\"]\n",
        )
        .unwrap();
        let config = Config::load(dir.path()).unwrap();
        assert_eq!(config.board.default_type, "bug");
        assert_eq!(config.board.types.len(), 2);
        assert_eq!(config.board.hierarchy.len(), 2);
        assert_eq!(config.board.types[1].required, vec!["area".to_string()]);

        // Defaults apply when the sections are absent.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("config.toml"), "").unwrap();
        let config = Config::load(dir.path()).unwrap();
        assert_eq!(config.board.default_type, "task");
        assert_eq!(config.board.types.len(), 5);
        assert_eq!(config.board.hierarchy.len(), 3);
    }

    #[test]
    fn issue_model_rejects_inconsistent_config() {
        // default_type naming an unconfigured type.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("config.toml"),
            "[board]\ndefault_type = \"mystery\"\n",
        )
        .unwrap();
        let error = Config::load(dir.path()).unwrap_err();
        assert_eq!(error.code, code::CONFIG_ERROR);
        assert!(
            error.message.contains("board.default_type"),
            "{}",
            error.message
        );

        // A type placed on two levels.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("config.toml"),
            "[[board.hierarchy]]\ntypes = [\"task\"]\n\n[[board.hierarchy]]\ntypes = [\"task\", \"sub-task\"]\n\n[[board.hierarchy]]\ntypes = [\"epic\", \"story\", \"bug\"]\n",
        )
        .unwrap();
        let error = Config::load(dir.path()).unwrap_err();
        assert_eq!(error.code, code::CONFIG_ERROR);
        assert!(
            error.message.contains("more than one level"),
            "{}",
            error.message
        );

        // A level naming an unknown type.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("config.toml"),
            "[[board.hierarchy]]\ntypes = [\"mystery\"]\n",
        )
        .unwrap();
        let error = Config::load(dir.path()).unwrap_err();
        assert_eq!(error.code, code::CONFIG_ERROR);
        assert!(error.message.contains("unknown type"), "{}", error.message);
    }

    #[test]
    fn default_issue_model_is_not_serialized() {
        let config = Config::default();
        let toml = config.to_toml().unwrap();
        assert!(!toml.contains("max_subtask_depth"));
        assert!(!toml.contains("default_type"));
        assert!(!toml.contains("[[board.types]]"));
        assert!(!toml.contains("[[board.hierarchy]]"));

        let mut config = Config::default();
        config.board.default_type = "bug".to_string();
        let toml = config.to_toml().unwrap();
        assert!(toml.contains("default_type = \"bug\""));
    }
}
