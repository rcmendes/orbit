mod common;

use std::path::Path;

use common::TestRepo;
use serde_json::Value;

fn assert_orbit_command(value: &Value) {
    let command = value.as_str().expect("command is a string");
    assert!(
        Path::new(command).is_absolute(),
        "{command} is not an absolute path"
    );
    let name = Path::new(command)
        .file_name()
        .and_then(|name| name.to_str());
    assert!(
        name == Some("orbit") || name == Some("orbit.exe"),
        "unexpected command {command}"
    );
}

fn assert_hook_command(value: &Value) {
    assert_hook_command_for(value, "claude");
}

fn assert_hook_command_for(value: &Value, agent: &str) {
    let command = value.as_str().expect("command is a string");
    let suffix = format!(" prime --hook-json --by {agent}");
    let binary = command
        .strip_suffix(&suffix)
        .unwrap_or_else(|| panic!("unexpected hook command {command}"));
    assert!(
        Path::new(binary).is_absolute(),
        "{binary} is not an absolute path"
    );
    assert!(
        Path::new(binary)
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name == "orbit" || name == "orbit.exe")
    );
}

fn assert_orbit_toml_command(value: &toml::Value) {
    assert_orbit_command(&Value::String(
        value.as_str().expect("command is a string").to_string(),
    ));
}

#[test]
fn setup_claude_preserves_settings_and_is_idempotent() {
    let repo = TestRepo::new();
    std::fs::create_dir_all(repo.path().join(".claude")).unwrap();
    std::fs::write(
        repo.path().join(".claude/settings.json"),
        "{\n  \"permissions\": {\n    \"allow\": [\"Bash(git status)\"]\n  }\n}\n",
    )
    .unwrap();

    repo.ok_json(&["setup", "claude", "--hooks", "--json"]);

    let instructions = repo.read("CLAUDE.md");
    assert!(instructions.contains("BEGIN ORBIT INTEGRATION"));
    assert!(instructions.contains("orbit ready --claim --by <agent>"));
    assert!(instructions.contains("never edit task files"));

    let settings = repo.read_json(".claude/settings.json");
    assert_eq!(settings["permissions"]["allow"][0], "Bash(git status)");
    assert_hook_command(&settings["hooks"]["SessionStart"][0]["hooks"][0]["command"]);

    repo.ok_json(&["setup", "claude", "--hooks", "--json"]);
    let instructions = repo.read("CLAUDE.md");
    assert_eq!(instructions.matches("BEGIN ORBIT INTEGRATION").count(), 1);
    let settings = repo.read_json(".claude/settings.json");
    assert_eq!(
        settings["hooks"]["SessionStart"].as_array().unwrap().len(),
        1
    );

    repo.ok_json(&["setup", "claude", "--remove", "--json"]);
    assert!(!repo.exists("CLAUDE.md"));
    let settings = repo.read_json(".claude/settings.json");
    assert_eq!(settings["permissions"]["allow"][0], "Bash(git status)");
    assert!(settings.get("hooks").is_none());
}

#[test]
fn setup_devin_writes_rule_skill_mcp_and_hook() {
    let repo = TestRepo::new();
    std::fs::create_dir_all(repo.path().join(".devin")).unwrap();
    std::fs::write(
        repo.path().join(".devin/hooks.v1.json"),
        "{\n  \"PreToolUse\": [\n    {\n      \"matcher\": \"exec\",\n      \"hooks\": [\n        { \"type\": \"command\", \"command\": \"./scripts/check.sh\" }\n      ]\n    }\n  ]\n}\n",
    )
    .unwrap();
    std::fs::write(
        repo.path().join(".devin/mcp_config.json"),
        "{\n  \"mcpServers\": {\n    \"other\": {\n      \"command\": \"other-server\"\n    }\n  }\n}\n",
    )
    .unwrap();

    repo.ok_json(&["setup", "devin", "--hooks", "--json"]);

    let rule = repo.read(".devin/rules/orbit.md");
    assert!(rule.starts_with("---\n"));
    assert!(rule.contains("trigger: always_on"));
    assert!(rule.contains("BEGIN ORBIT INTEGRATION"));
    assert!(rule.contains("orbit ready --claim"));

    let skill = repo.read(".devin/skills/orbit/SKILL.md");
    assert!(skill.starts_with("---\nname: orbit\n"));
    assert!(skill.contains("BEGIN ORBIT INTEGRATION"));

    let mcp = repo.read_json(".devin/mcp_config.json");
    assert_orbit_command(&mcp["mcpServers"]["orbit"]["command"]);
    assert_eq!(mcp["mcpServers"]["orbit"]["args"][0], "mcp");
    assert_eq!(mcp["mcpServers"]["other"]["command"], "other-server");

    let hooks = repo.read_json(".devin/hooks.v1.json");
    assert_hook_command_for(&hooks["SessionStart"][0]["hooks"][0]["command"], "devin");
    assert_eq!(
        hooks["PreToolUse"][0]["hooks"][0]["command"],
        "./scripts/check.sh"
    );

    repo.ok_json(&["setup", "devin", "--hooks", "--json"]);
    let hooks = repo.read_json(".devin/hooks.v1.json");
    assert_eq!(hooks["SessionStart"].as_array().unwrap().len(), 1);

    let (status, value) = repo.json(&["setup", "devin", "--hooks", "--check", "--json"]);
    assert_eq!(status, 0, "{value}");
    assert_eq!(value["data"]["status"], "installed");

    repo.ok_json(&["setup", "devin", "--remove", "--json"]);
    assert!(!repo.exists(".devin/rules/orbit.md"));
    assert!(!repo.exists(".devin/skills/orbit/SKILL.md"));
    let mcp = repo.read_json(".devin/mcp_config.json");
    assert!(mcp["mcpServers"].get("orbit").is_none());
    assert_eq!(mcp["mcpServers"]["other"]["command"], "other-server");
    let hooks = repo.read_json(".devin/hooks.v1.json");
    assert!(hooks.get("SessionStart").is_none());
    assert_eq!(
        hooks["PreToolUse"][0]["hooks"][0]["command"],
        "./scripts/check.sh"
    );
}

#[test]
fn setup_devin_user_scope_writes_the_nested_config_hook() {
    let repo = TestRepo::new();
    let home = repo.home();
    std::fs::create_dir_all(home.join(".config/devin")).unwrap();
    std::fs::write(
        home.join(".config/devin/config.json"),
        "{\n  \"permissions\": {\n    \"allow\": [\"Exec(git status)\"]\n  }\n}\n",
    )
    .unwrap();

    repo.ok_json(&["setup", "devin", "--scope", "user", "--hooks", "--json"]);

    assert!(home.join(".devin/rules/orbit.md").is_file());
    assert!(home.join(".config/devin/skills/orbit/SKILL.md").is_file());
    let mcp = std::fs::read_to_string(home.join(".config/devin/mcp_config.json")).unwrap();
    let mcp: Value = serde_json::from_str(&mcp).unwrap();
    assert_orbit_command(&mcp["mcpServers"]["orbit"]["command"]);

    let config = std::fs::read_to_string(home.join(".config/devin/config.json")).unwrap();
    let config: Value = serde_json::from_str(&config).unwrap();
    assert_eq!(config["permissions"]["allow"][0], "Exec(git status)");
    assert_hook_command_for(
        &config["hooks"]["SessionStart"][0]["hooks"][0]["command"],
        "devin",
    );

    repo.ok_json(&["setup", "devin", "--scope", "user", "--remove", "--json"]);
    assert!(!home.join(".devin/rules/orbit.md").exists());
    let config = std::fs::read_to_string(home.join(".config/devin/config.json")).unwrap();
    let config: Value = serde_json::from_str(&config).unwrap();
    assert_eq!(config["permissions"]["allow"][0], "Exec(git status)");
    assert!(config.get("hooks").is_none());
}

#[test]
fn setup_cursor_writes_and_removes_rule_and_skill() {
    let repo = TestRepo::new();
    repo.ok_json(&["setup", "cursor", "--json"]);

    let rule = repo.read(".cursor/rules/orbit.mdc");
    assert!(rule.starts_with("---\n"));
    assert!(rule.contains("alwaysApply: true"));
    assert!(rule.contains("BEGIN ORBIT INTEGRATION"));
    assert!(rule.contains("orbit ready --claim"));

    let skill = repo.read(".agents/skills/orbit/SKILL.md");
    assert!(skill.starts_with("---\nname: orbit\n"));
    assert!(skill.contains("BEGIN ORBIT INTEGRATION"));

    repo.ok_json(&["setup", "cursor", "--remove", "--json"]);
    assert!(!repo.exists(".cursor/rules/orbit.mdc"));
    assert!(!repo.exists(".agents/skills/orbit/SKILL.md"));
}

#[test]
fn setup_codex_and_opencode_share_agents_md() {
    let repo = TestRepo::new();
    std::fs::write(repo.path().join("AGENTS.md"), "# Project\n\nKeep this.\n").unwrap();

    repo.ok_json(&["setup", "codex", "--json"]);
    assert!(repo.exists(".agents/skills/orbit/SKILL.md"));
    let agents = repo.read("AGENTS.md");
    assert!(agents.contains("Keep this."));
    assert!(agents.contains("BEGIN ORBIT INTEGRATION"));

    repo.ok_json(&["setup", "opencode", "--json"]);
    let agents = repo.read("AGENTS.md");
    assert_eq!(agents.matches("BEGIN ORBIT INTEGRATION").count(), 1);
    assert!(agents.contains(
        r#"`orbit done <id> --by <agent> --comment "..."` completes it and records the note with the status change; `orbit cancel <id> --by <agent>` abandons it."#
    ));

    repo.ok_json(&["setup", "opencode", "--json"]);
    assert_eq!(repo.read("AGENTS.md"), agents);

    let (status, value) = repo.json(&["setup", "opencode", "--no-mcp", "--check", "--json"]);
    assert_eq!(status, 0, "{value}");
    assert_eq!(value["data"]["status"], "installed");

    repo.ok_json(&["setup", "codex", "--remove", "--json"]);
    repo.ok_json(&["setup", "opencode", "--remove", "--json"]);
    let agents = repo.read("AGENTS.md");
    assert!(agents.contains("Keep this."));
    assert!(!agents.contains("BEGIN ORBIT INTEGRATION"));
    assert!(!repo.exists(".agents/skills/orbit/SKILL.md"));
}

#[test]
fn setup_mattpocock_writes_the_issue_tracker_bridge() {
    let repo = TestRepo::new();
    repo.ok_json(&["setup", "mattpocock", "--json"]);

    let tracker = repo.read("docs/agents/issue-tracker.md");
    assert!(tracker.contains("We use Orbit"));
    assert!(tracker.contains("orbit ready --json"));
    assert!(tracker.contains("Never edit task frontmatter directly"));
    assert!(tracker.contains(
        r#"`orbit done <ID> --by <agent> --comment "..."` or `orbit cancel <ID> --by <agent>`; the note is recorded with the status change."#
    ));
    let labels = repo.read("docs/agents/triage-labels.md");
    assert!(labels.contains("BEGIN ORBIT INTEGRATION"));
    assert!(labels.contains("`needs-triage`"));

    repo.ok_json(&["setup", "mattpocock", "--json"]);
    let tracker = repo.read("docs/agents/issue-tracker.md");
    assert_eq!(tracker.matches("BEGIN ORBIT INTEGRATION").count(), 1);

    repo.ok_json(&["setup", "mattpocock", "--remove", "--json"]);
    assert!(!repo.exists("docs/agents/issue-tracker.md"));
    assert!(!repo.exists("docs/agents/triage-labels.md"));
    assert!(!repo.exists("AGENTS.md"));
    assert!(!repo.exists("CLAUDE.md"));
}

/// `orbit setup mattpocock` manages its own block in AGENTS.md and
/// CLAUDE.md — under its own markers, so it coexists with a harness's
/// ORBIT INTEGRATION block and any user text.
#[test]
fn setup_mattpocock_manages_a_guidance_block_in_agents_and_claude() {
    let repo = TestRepo::new();
    let user_text = "# Project\n\nKeep this.\n";
    std::fs::write(repo.path().join("AGENTS.md"), user_text).unwrap();
    repo.ok_json(&["setup", "opencode", "--no-mcp", "--json"]);

    let (status, value) = repo.json(&["setup", "mattpocock", "--check", "--json"]);
    assert_eq!(status, 1, "{value}");
    // AGENTS.md already holds the harness block, so the run reports stale
    // rather than missing; both mean the guidance block is absent.
    assert!(
        matches!(value["data"]["status"].as_str(), Some("missing" | "stale")),
        "{value}"
    );

    repo.ok_json(&["setup", "mattpocock", "--json"]);
    for path in ["AGENTS.md", "CLAUDE.md"] {
        let content = repo.read(path);
        assert_eq!(
            content.matches("BEGIN ORBIT MATTPOCOCK").count(),
            1,
            "{path}:\n{content}"
        );
        assert_eq!(
            content.matches("END ORBIT MATTPOCOCK").count(),
            1,
            "{path}:\n{content}"
        );
        assert!(
            content.contains("## Creating Orbit tickets"),
            "{path}:\n{content}"
        );
    }
    // User text and the harness block survive.
    let agents = repo.read("AGENTS.md");
    assert!(agents.contains("Keep this."), "{agents}");
    assert_eq!(
        agents.matches("BEGIN ORBIT INTEGRATION").count(),
        1,
        "{agents}"
    );

    // A re-run is unchanged and still has exactly one block.
    let value = repo.ok_json(&["setup", "mattpocock", "--json"]);
    let files = value["data"]["files"].as_array().unwrap();
    for path in ["AGENTS.md", "CLAUDE.md"] {
        assert!(
            files
                .iter()
                .any(|file| file["path"] == path && file["action"] == "unchanged"),
            "{path} not reported unchanged: {files:?}"
        );
        assert_eq!(repo.read(path).matches("BEGIN ORBIT MATTPOCOCK").count(), 1);
    }
    let (status, value) = repo.json(&["setup", "mattpocock", "--check", "--json"]);
    assert_eq!(status, 0, "{value}");
    assert_eq!(value["data"]["status"], "installed");

    // Editing the block makes --check stale; setup repairs it.
    let edited = repo.read("CLAUDE.md").replace(
        "## Creating Orbit tickets",
        "## Creating Orbit tickets, maybe",
    );
    std::fs::write(repo.path().join("CLAUDE.md"), edited).unwrap();
    let (status, value) = repo.json(&["setup", "mattpocock", "--check", "--json"]);
    assert_eq!(status, 1, "{value}");
    assert_eq!(value["data"]["status"], "stale");
    repo.ok_json(&["setup", "mattpocock", "--json"]);

    // --remove drops only the mattpocock block: the ORBIT INTEGRATION block
    // and user text stay; a file that held only the block is deleted.
    repo.ok_json(&["setup", "mattpocock", "--remove", "--json"]);
    assert!(!repo.exists("CLAUDE.md"));
    let agents = repo.read("AGENTS.md");
    assert!(agents.contains("Keep this."), "{agents}");
    assert_eq!(
        agents.matches("BEGIN ORBIT INTEGRATION").count(),
        1,
        "{agents}"
    );
    assert!(!agents.contains("BEGIN ORBIT MATTPOCOCK"), "{agents}");
}

/// User scope keeps the guidance block out of the repository — and writes
/// no new guidance file in the home either.
#[test]
fn setup_mattpocock_user_scope_writes_no_guidance_block() {
    let repo = TestRepo::new();
    repo.ok_json(&["setup", "mattpocock", "--scope", "user", "--json"]);
    let home = repo.home();
    assert!(home.join(".agents/issue-tracker.md").is_file());
    assert!(!repo.exists("AGENTS.md"));
    assert!(!repo.exists("CLAUDE.md"));
    assert!(!home.join("AGENTS.md").exists());
    assert!(!home.join("CLAUDE.md").exists());
}

/// The upstream skills look up tracker sections by heading, so every heading
/// they rely on must be generated: a rename upstream should break this test,
/// not silently break the skills.
#[test]
fn setup_mattpocock_exposes_overlays_to_claude_and_skips_commit_hint_outside_git() {
    let repo = TestRepo::new();
    let outside = tempfile::tempdir().unwrap();
    let anchor = outside.path().join("anchor");
    std::fs::create_dir_all(&anchor).unwrap();
    repo.init_at(&anchor);
    let run = |args: &[&str]| {
        let out = repo.orbit_in(&anchor, args);
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).to_string()
    };

    let first = run(&["setup", "mattpocock"]);
    assert!(first.contains("created .claude/skills/orbit-triage"));
    assert!(!first.contains("commit the generated files"));
    let skill = anchor.join(".claude/skills/orbit-triage/SKILL.md");
    assert!(
        std::fs::read_to_string(skill)
            .unwrap()
            .contains("orbit-triage")
    );

    // A hand-made directory is left alone; the rest report unchanged.
    let generated = anchor.join(".claude/skills/orbit-triage");
    if std::fs::symlink_metadata(&generated)
        .unwrap()
        .file_type()
        .is_symlink()
    {
        std::fs::remove_file(generated).unwrap();
    } else {
        std::fs::remove_dir_all(generated).unwrap();
    }
    std::fs::create_dir(anchor.join(".claude/skills/orbit-triage")).unwrap();
    let second = run(&["setup", "mattpocock"]);
    assert!(second.contains("unchanged .claude/skills/orbit-to-tickets"));
    assert!(second.contains("skipped .claude/skills/orbit-triage"));
    assert!(anchor.join(".claude/skills/orbit-triage").is_dir());
    assert!(!anchor.join(".claude/skills/orbit-triage/SKILL.md").exists());
}

#[test]
fn setup_mattpocock_shows_commit_hint_inside_git() {
    let repo = TestRepo::new();
    let out = repo.orbit(&["setup", "mattpocock"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("commit the generated files"));
}

#[test]
fn setup_mattpocock_writes_every_upstream_tracker_heading() {
    let repo = TestRepo::new();
    repo.init();
    repo.ok_json(&["setup", "mattpocock", "--json"]);

    let tracker = repo.read("docs/agents/issue-tracker.md");
    for heading in [
        "## Conventions",
        "## When a skill says \"publish to the issue tracker\"",
        "## When a skill says \"fetch the relevant ticket\"",
        "## Wayfinding operations",
    ] {
        assert!(
            tracker.contains(heading),
            "missing `{heading}` in:\n{tracker}"
        );
    }
    // Wayfinding covers the map/child/blocking/frontier/claim/resolve set.
    for term in [
        "Map",
        "Child",
        "Blocking",
        "orbit ready --parent",
        "Claim",
        "Resolve",
    ] {
        assert!(
            tracker.contains(term),
            "missing Wayfinding term `{term}` in:\n{tracker}"
        );
    }
    // The skills must learn that work closes through `orbit done`, not PRs.
    assert!(
        tracker.contains("orbit done") && tracker.contains("not through PRs"),
        "tracker does not name `orbit done` as the close path:\n{tracker}"
    );

    let labels = repo.read("docs/agents/triage-labels.md");
    for heading in ["Label in mattpocock/skills", "Label in our tracker"] {
        assert!(
            labels.contains(heading),
            "missing `{heading}` in:\n{labels}"
        );
    }
}

/// On a Board whose workflow belongs to a different profile,
/// `orbit setup mattpocock` fails naming that profile — it must not write
/// docs that describe a workflow the Board does not run.
#[test]
fn setup_mattpocock_refuses_a_foreign_workflow_profile() {
    let repo = TestRepo::new();
    repo.init();
    let profiles = repo.home().join(".config").join("orbit").join("profiles");
    std::fs::create_dir_all(&profiles).unwrap();
    std::fs::write(
        profiles.join("kinetic.toml"),
        "name = \"kinetic\"\n[workflow]\ntemplate = \"minimal\"\n",
    )
    .unwrap();
    repo.ok_json(&["setup", "kinetic", "--json"]);

    let (status, value) = repo.json(&["setup", "mattpocock", "--json"]);
    assert_ne!(status, 0, "{value}");
    assert_eq!(value["error"]["code"], "PROFILE_CONFLICT", "{value}");
    let message = value["error"]["message"].as_str().unwrap();
    assert!(message.contains("kinetic"), "{message}");
    assert!(message.contains("Next:"), "{message}");
    // Nothing was written.
    assert!(!repo.exists("docs/agents/issue-tracker.md"));
    assert!(!repo.exists("docs/agents/triage-labels.md"));

    // The same-name profile stays applicable after a conflict elsewhere.
    let (status, value) = repo.json(&["setup", "kinetic", "--json"]);
    assert_eq!(status, 0, "{value}");
}

/// A pure profile target hits the same guard: applying a workflow-bearing
/// profile over another profile's workflow conflicts.
#[test]
fn setup_profile_refuses_a_foreign_workflow_profile() {
    let repo = TestRepo::new();
    repo.init();
    repo.ok_json(&["setup", "mattpocock", "--json"]);

    let profiles = repo.home().join(".config").join("orbit").join("profiles");
    std::fs::create_dir_all(&profiles).unwrap();
    std::fs::write(
        profiles.join("kinetic.toml"),
        "name = \"kinetic\"\n[workflow]\ntemplate = \"minimal\"\n",
    )
    .unwrap();

    let (status, value) = repo.json(&["setup", "kinetic", "--json"]);
    assert_ne!(status, 0, "{value}");
    assert_eq!(value["error"]["code"], "PROFILE_CONFLICT", "{value}");
    let message = value["error"]["message"].as_str().unwrap();
    assert!(message.contains("mattpocock"), "{message}");

    // The Board's workflow is untouched.
    let config = std::fs::read_to_string(repo.board_path().join("config.toml")).unwrap();
    assert!(config.contains("initial = \"Triage\""), "{config}");
    assert!(!config.contains("kinetic"), "{config}");
}

/// A non-workflow profile composes with an applied profile: only workflow
/// ownership conflicts.
#[test]
fn setup_profile_without_workflow_composes_with_an_applied_profile() {
    let repo = TestRepo::new();
    repo.init();
    repo.ok_json(&["setup", "mattpocock", "--json"]);

    let profiles = repo.home().join(".config").join("orbit").join("profiles");
    std::fs::create_dir_all(&profiles).unwrap();
    std::fs::write(profiles.join("extras.toml"), "name = \"extras\"\n").unwrap();
    repo.ok_json(&["setup", "extras", "--json"]);
}

#[test]
fn setup_mattpocock_updates_and_removes_a_managed_tracker_doc() {
    let repo = TestRepo::new();
    let (status, value) = repo.json(&["setup", "mattpocock", "--check", "--json"]);
    assert_eq!(status, 1);
    assert_eq!(value["data"]["status"], "missing");

    repo.ok_json(&["setup", "mattpocock", "--json"]);
    let tracker = repo.read("docs/agents/issue-tracker.md");
    let edited = tracker.replace("We use Orbit", "We use Orbit daily");
    std::fs::write(repo.path().join("docs/agents/issue-tracker.md"), &edited).unwrap();

    let (status, value) = repo.json(&["setup", "mattpocock", "--check", "--json"]);
    assert_eq!(status, 1);
    assert_eq!(value["data"]["status"], "stale");

    let value = repo.ok_json(&["setup", "mattpocock", "--json"]);
    let files = value["data"]["files"].as_array().unwrap();
    assert!(files.iter().any(|file| {
        file["path"] == "docs/agents/issue-tracker.md" && file["action"] == "updated"
    }));
    let tracker = repo.read("docs/agents/issue-tracker.md");
    assert!(tracker.contains("We use Orbit"));
    assert!(!tracker.contains("We use Orbit daily"));

    repo.ok_json(&["setup", "mattpocock", "--remove", "--json"]);
    assert!(!repo.exists("docs/agents/issue-tracker.md"));
}

#[test]
fn setup_mattpocock_leaves_a_custom_tracker_doc_alone() {
    let repo = TestRepo::new();
    let custom = "# Issue tracker: Orbit\n\nHand-written guidance.\n";
    std::fs::create_dir_all(repo.path().join("docs/agents")).unwrap();
    std::fs::write(repo.path().join("docs/agents/issue-tracker.md"), custom).unwrap();

    let value = repo.ok_json(&["setup", "mattpocock", "--json"]);
    assert_eq!(repo.read("docs/agents/issue-tracker.md"), custom);
    let files = value["data"]["files"].as_array().unwrap();
    assert!(files.iter().any(|file| {
        file["path"] == "docs/agents/issue-tracker.md" && file["action"] == "skipped"
    }));
    assert!(
        value["meta"]["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|warning| {
                let warning = warning.as_str().unwrap();
                // The warning names the headings the skills will not find.
                warning.contains("not managed") && warning.contains("Wayfinding operations")
            })
    );

    let (status, value) = repo.json(&["setup", "mattpocock", "--check", "--json"]);
    assert_eq!(status, 0, "{value}");
    assert_eq!(value["data"]["status"], "installed");

    repo.ok_json(&["setup", "mattpocock", "--remove", "--json"]);
    assert_eq!(repo.read("docs/agents/issue-tracker.md"), custom);
}

#[test]
fn setup_mattpocock_skip_warning_names_only_missing_headings() {
    let repo = TestRepo::new();
    let custom = "# Issue tracker: Orbit\n\n## Conventions\n\nHand-written.\n";
    std::fs::create_dir_all(repo.path().join("docs/agents")).unwrap();
    std::fs::write(repo.path().join("docs/agents/issue-tracker.md"), custom).unwrap();

    let value = repo.ok_json(&["setup", "mattpocock", "--json"]);
    let warnings: Vec<&str> = value["meta"]["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|warning| warning.as_str().unwrap())
        .collect();
    let warning = warnings
        .iter()
        .find(|warning| warning.contains("not managed"))
        .expect("skip warning");
    assert!(warning.contains("Wayfinding operations"), "{warning}");
    assert!(warning.contains("fetch the relevant ticket"), "{warning}");
    assert!(
        !warning.contains("## Conventions"),
        "present heading must not be reported missing: {warning}"
    );
}

#[test]
fn setup_all_writes_every_integration_and_removes_it() {
    let repo = TestRepo::new();
    repo.ok_json(&["setup", "all", "--hooks", "--json"]);

    for path in [
        "CLAUDE.md",
        "AGENTS.md",
        ".claude/settings.json",
        ".cursor/rules/orbit.mdc",
        ".agents/skills/orbit/SKILL.md",
        ".mcp.json",
        ".cursor/mcp.json",
        ".codex/config.toml",
        "opencode.json",
        ".devin/rules/orbit.md",
        ".devin/skills/orbit/SKILL.md",
        ".devin/mcp_config.json",
        ".devin/hooks.v1.json",
    ] {
        assert!(repo.exists(path), "{path} was not written");
    }

    let agents = repo.read("AGENTS.md");
    assert_eq!(agents.matches("BEGIN ORBIT INTEGRATION").count(), 1);

    repo.ok_json(&["setup", "all", "--remove", "--json"]);

    for path in [
        "CLAUDE.md",
        "AGENTS.md",
        ".cursor/rules/orbit.mdc",
        ".agents/skills/orbit/SKILL.md",
        ".mcp.json",
        ".cursor/mcp.json",
        ".codex/config.toml",
        "opencode.json",
        ".devin/rules/orbit.md",
        ".devin/skills/orbit/SKILL.md",
        ".devin/mcp_config.json",
        ".devin/hooks.v1.json",
    ] {
        assert!(!repo.exists(path), "{path} was not removed");
    }
    assert!(!repo.exists(".claude/settings.json"));
}

#[test]
fn setup_print_does_not_write() {
    let repo = TestRepo::new();
    let value = repo.ok_json(&["setup", "claude", "--hooks", "--print", "--json"]);

    assert_eq!(value["data"]["preview"], true);
    let files = value["data"]["files"].as_array().unwrap();
    assert!(files.iter().any(|file| {
        file["path"] == "CLAUDE.md" && file["content"].as_str().unwrap().contains("Orbit")
    }));
    assert!(!repo.exists("CLAUDE.md"));
    assert!(!repo.exists(".claude/settings.json"));

    let output = repo.orbit(&["setup", "claude", "--print"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("setup preview"));
    assert!(stdout.contains("BEGIN ORBIT INTEGRATION"));
    assert!(!repo.exists("CLAUDE.md"));
}

#[test]
fn setup_mcp_configs_are_merged_and_removed() {
    let repo = TestRepo::new();
    std::fs::write(
        repo.path().join(".mcp.json"),
        "{\n  \"mcpServers\": {\n    \"other\": {\n      \"command\": \"other-server\"\n    }\n  }\n}\n",
    )
    .unwrap();

    repo.ok_json(&["setup", "claude", "--mcp", "--json"]);
    let config = repo.read_json(".mcp.json");
    assert_orbit_command(&config["mcpServers"]["orbit"]["command"]);
    assert_eq!(config["mcpServers"]["orbit"]["args"][0], "mcp");
    assert_eq!(config["mcpServers"]["other"]["command"], "other-server");

    repo.ok_json(&["setup", "claude", "--remove", "--json"]);
    let config = repo.read_json(".mcp.json");
    assert!(config["mcpServers"].get("orbit").is_none());
    assert_eq!(config["mcpServers"]["other"]["command"], "other-server");
}

#[test]
fn setup_all_writes_mcp_configs_for_every_client() {
    let repo = TestRepo::new();
    repo.ok_json(&["setup", "all", "--json"]);

    let claude = repo.read_json(".mcp.json");
    assert_orbit_command(&claude["mcpServers"]["orbit"]["command"]);
    assert_eq!(claude["mcpServers"]["orbit"]["args"][0], "mcp");

    let cursor = repo.read_json(".cursor/mcp.json");
    assert_orbit_command(&cursor["mcpServers"]["orbit"]["command"]);
    assert_eq!(cursor["mcpServers"]["orbit"]["args"][0], "mcp");

    let codex: toml::Value = toml::from_str(&repo.read(".codex/config.toml")).unwrap();
    assert_orbit_toml_command(&codex["mcp_servers"]["orbit"]["command"]);
    assert_eq!(
        codex["mcp_servers"]["orbit"]["args"][0].as_str(),
        Some("mcp")
    );

    let opencode = repo.read_json("opencode.json");
    let orbit = &opencode["mcp"]["servers"]["orbit"];
    assert_eq!(orbit["type"], "local");
    assert_orbit_command(&orbit["command"][0]);
    assert_eq!(orbit["command"][1], "mcp");
    assert!(orbit.get("enabled").is_none());

    let devin = repo.read_json(".devin/mcp_config.json");
    assert_orbit_command(&devin["mcpServers"]["orbit"]["command"]);
    assert_eq!(devin["mcpServers"]["orbit"]["args"][0], "mcp");

    repo.ok_json(&["setup", "all", "--remove", "--json"]);
    assert!(!repo.exists(".mcp.json"));
    assert!(!repo.exists(".cursor/mcp.json"));
    assert!(!repo.exists(".codex/config.toml"));
    assert!(!repo.exists(".claude/settings.json"));
    assert!(!repo.exists("opencode.json"));
    assert!(!repo.exists(".devin/mcp_config.json"));
}

#[test]
fn setup_opencode_installs_mcp_by_default() {
    let repo = TestRepo::new();
    repo.ok_json(&["setup", "opencode", "--json"]);

    assert!(repo.exists("AGENTS.md"));
    let opencode = repo.read_json("opencode.json");
    let orbit = &opencode["mcp"]["servers"]["orbit"];
    assert_eq!(orbit["type"], "local");
    assert_orbit_command(&orbit["command"][0]);
    assert_eq!(orbit["command"][1], "mcp");
    assert!(orbit.get("enabled").is_none());
    assert!(opencode["mcp"].get("orbit").is_none());
}

#[test]
fn setup_no_mcp_writes_instructions_only() {
    let repo = TestRepo::new();
    repo.ok_json(&["setup", "opencode", "--no-mcp", "--json"]);

    assert!(repo.exists("AGENTS.md"));
    assert!(!repo.exists("opencode.json"));
}

#[test]
fn setup_migrates_a_bare_orbit_mcp_entry() {
    let repo = TestRepo::new();
    std::fs::write(
        repo.path().join(".mcp.json"),
        "{\n  \"mcpServers\": {\n    \"orbit\": {\n      \"command\": \"orbit\",\n      \"args\": [\"mcp\"]\n    }\n  }\n}\n",
    )
    .unwrap();

    repo.ok_json(&["setup", "claude", "--json"]);
    let config = repo.read_json(".mcp.json");
    assert_orbit_command(&config["mcpServers"]["orbit"]["command"]);
}

#[test]
fn setup_opencode_merges_an_existing_v2_config() {
    let repo = TestRepo::new();
    std::fs::write(
        repo.path().join("opencode.json"),
        "{\n  \"$schema\": \"https://opencode.ai/config.json\",\n  \"theme\": \"dark\",\n  \"mcp\": {\n    \"servers\": {\n      \"other\": {\n        \"type\": \"local\",\n        \"command\": [\"other\", \"mcp\"]\n      }\n    }\n  }\n}\n",
    )
    .unwrap();

    let value = repo.ok_json(&["setup", "opencode", "--json"]);
    let files = value["data"]["files"].as_array().unwrap();
    assert!(
        files
            .iter()
            .any(|file| { file["path"] == "opencode.json" && file["action"] == "updated" })
    );

    let config = repo.read_json("opencode.json");
    let orbit = &config["mcp"]["servers"]["orbit"];
    assert_eq!(orbit["type"], "local");
    assert_orbit_command(&orbit["command"][0]);
    assert!(orbit.get("enabled").is_none());
    assert_eq!(config["mcp"]["servers"]["other"]["command"][0], "other");
    assert_eq!(config["theme"], "dark");
    let before = repo.read("opencode.json");

    repo.ok_json(&["setup", "opencode", "--json"]);
    assert_eq!(repo.read("opencode.json"), before);
}

#[test]
fn setup_migrates_a_legacy_opencode_mcp_entry() {
    let repo = TestRepo::new();
    std::fs::write(
        repo.path().join("opencode.json"),
        "{\n  \"$schema\": \"https://opencode.ai/config.json\",\n  \"mcp\": {\n    \"orbit\": {\n      \"type\": \"local\",\n      \"command\": [\"orbit\", \"mcp\"],\n      \"enabled\": true\n    },\n    \"other\": {\n      \"type\": \"local\",\n      \"command\": [\"other\", \"mcp\"]\n    }\n  }\n}\n",
    )
    .unwrap();

    repo.ok_json(&["setup", "opencode", "--json"]);
    let config = repo.read_json("opencode.json");
    let orbit = &config["mcp"]["servers"]["orbit"];
    assert_eq!(orbit["type"], "local");
    assert_orbit_command(&orbit["command"][0]);
    assert_eq!(orbit["command"][1], "mcp");
    assert!(orbit.get("enabled").is_none());
    assert!(config["mcp"].get("orbit").is_none());
    assert_eq!(config["mcp"]["other"]["command"][0], "other");
    assert_eq!(config["$schema"], "https://opencode.ai/config.json");
}

#[test]
fn setup_opencode_remove_preserves_unrelated_servers() {
    let repo = TestRepo::new();
    std::fs::write(
        repo.path().join("opencode.json"),
        "{\n  \"$schema\": \"https://opencode.ai/config.json\",\n  \"theme\": \"dark\",\n  \"mcp\": {\n    \"orbit\": {\n      \"type\": \"local\",\n      \"command\": [\"orbit\", \"mcp\"],\n      \"enabled\": true\n    },\n    \"legacy-other\": {\n      \"type\": \"local\",\n      \"command\": [\"legacy-other\", \"mcp\"]\n    },\n    \"servers\": {\n      \"orbit\": {\n        \"type\": \"local\",\n        \"command\": [\"orbit\", \"mcp\"]\n      },\n      \"other\": {\n        \"type\": \"local\",\n        \"command\": [\"other\", \"mcp\"]\n      }\n    }\n  }\n}\n",
    )
    .unwrap();

    repo.ok_json(&["setup", "opencode", "--remove", "--json"]);
    let config = repo.read_json("opencode.json");
    assert!(config["mcp"].get("orbit").is_none());
    assert!(config["mcp"]["servers"].get("orbit").is_none());
    assert_eq!(config["mcp"]["servers"]["other"]["command"][0], "other");
    assert_eq!(config["mcp"]["legacy-other"]["command"][0], "legacy-other");
    assert_eq!(config["theme"], "dark");
    assert_eq!(config["$schema"], "https://opencode.ai/config.json");
}

#[test]
fn setup_opencode_remove_deletes_a_legacy_only_config() {
    let repo = TestRepo::new();
    std::fs::write(
        repo.path().join("opencode.json"),
        "{\n  \"$schema\": \"https://opencode.ai/config.json\",\n  \"mcp\": {\n    \"orbit\": {\n      \"type\": \"local\",\n      \"command\": [\"orbit\", \"mcp\"],\n      \"enabled\": true\n    }\n  }\n}\n",
    )
    .unwrap();

    repo.ok_json(&["setup", "opencode", "--remove", "--json"]);
    assert!(!repo.exists("opencode.json"));
}

#[test]
fn setup_opencode_refuses_a_foreign_legacy_orbit_entry() {
    let repo = TestRepo::new();
    let content = "{\n  \"mcp\": {\n    \"orbit\": {\n      \"type\": \"local\",\n      \"command\": [\"some-other-orbit\", \"mcp\"]\n    }\n  }\n}\n";
    std::fs::write(repo.path().join("opencode.json"), content).unwrap();

    let (_, error) = repo.err_json(&["setup", "opencode", "--json"]);
    assert_eq!(error["error"]["code"], "CONFIG_ERROR");
    assert_eq!(repo.read("opencode.json"), content);
}

#[test]
fn setup_mcp_bin_can_write_a_portable_command() {
    let repo = TestRepo::new();
    let value = repo.ok_json(&["setup", "opencode", "--mcp-bin", "orbit", "--json"]);

    let opencode = repo.read_json("opencode.json");
    assert_eq!(opencode["mcp"]["servers"]["orbit"]["command"][0], "orbit");
    assert!(
        value["meta"]["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|warning| warning.as_str().unwrap().contains("PATH"))
    );
}

#[test]
fn setup_portable_mcp_writes_bare_commands_and_is_idempotent() {
    let repo = TestRepo::new();
    std::fs::write(
        repo.path().join(".mcp.json"),
        "{\n  \"mcpServers\": {\n    \"other\": {\n      \"command\": \"other-server\"\n    }\n  }\n}\n",
    )
    .unwrap();

    repo.ok_json(&["setup", "all", "--portable-mcp", "--json"]);

    let claude = repo.read_json(".mcp.json");
    assert_eq!(claude["mcpServers"]["orbit"]["command"], "orbit");
    assert_eq!(claude["mcpServers"]["other"]["command"], "other-server");

    let cursor = repo.read_json(".cursor/mcp.json");
    assert_eq!(cursor["mcpServers"]["orbit"]["command"], "orbit");

    let codex: toml::Value = toml::from_str(&repo.read(".codex/config.toml")).unwrap();
    assert_eq!(
        codex["mcp_servers"]["orbit"]["command"].as_str(),
        Some("orbit")
    );

    let opencode = repo.read_json("opencode.json");
    assert_eq!(opencode["mcp"]["servers"]["orbit"]["command"][0], "orbit");

    let devin = repo.read_json(".devin/mcp_config.json");
    assert_eq!(devin["mcpServers"]["orbit"]["command"], "orbit");

    let claude_before = repo.read(".mcp.json");
    let cursor_before = repo.read(".cursor/mcp.json");
    let codex_before = repo.read(".codex/config.toml");
    let opencode_before = repo.read("opencode.json");
    let devin_before = repo.read(".devin/mcp_config.json");
    let second = repo.ok_json(&["setup", "all", "--portable-mcp", "--json"]);
    assert_eq!(repo.read(".mcp.json"), claude_before);
    assert_eq!(repo.read(".cursor/mcp.json"), cursor_before);
    assert_eq!(repo.read(".codex/config.toml"), codex_before);
    assert_eq!(repo.read("opencode.json"), opencode_before);
    assert_eq!(repo.read(".devin/mcp_config.json"), devin_before);
    assert!(
        second["data"]["files"]
            .as_array()
            .unwrap()
            .iter()
            .all(|file| { file["action"] == "unchanged" })
    );
}

#[test]
fn setup_portable_mcp_keeps_the_claude_hook_absolute() {
    let repo = TestRepo::new();
    repo.ok_json(&["setup", "claude", "--hooks", "--portable-mcp", "--json"]);

    let mcp = repo.read_json(".mcp.json");
    assert_eq!(mcp["mcpServers"]["orbit"]["command"], "orbit");
    let settings = repo.read_json(".claude/settings.json");
    assert_hook_command(&settings["hooks"]["SessionStart"][0]["hooks"][0]["command"]);
}

#[test]
fn setup_mcp_bin_orbit_keeps_the_claude_hook_absolute() {
    let repo = TestRepo::new();
    repo.ok_json(&["setup", "claude", "--hooks", "--mcp-bin", "orbit", "--json"]);

    let mcp = repo.read_json(".mcp.json");
    assert_eq!(mcp["mcpServers"]["orbit"]["command"], "orbit");
    let settings = repo.read_json(".claude/settings.json");
    assert_hook_command(&settings["hooks"]["SessionStart"][0]["hooks"][0]["command"]);
}

#[test]
fn setup_repair_without_the_flag_restores_the_absolute_default() {
    let repo = TestRepo::new();
    repo.ok_json(&["setup", "opencode", "--portable-mcp", "--json"]);

    repo.ok_json(&["setup", "opencode", "--json"]);
    let opencode = repo.read_json("opencode.json");
    let command = opencode["mcp"]["servers"]["orbit"]["command"][0]
        .as_str()
        .expect("command is a string");
    assert!(Path::new(command).is_absolute(), "{command}");

    let (status, value) = repo.json(&["setup", "opencode", "--check", "--json"]);
    assert_eq!(status, 0, "{value}");
    assert_eq!(value["data"]["status"], "installed");
}

#[test]
fn setup_warns_when_an_mcp_config_is_tracked() {
    let repo = TestRepo::new();
    std::fs::write(repo.path().join("opencode.json"), "{}\n").unwrap();
    repo.git(&["add", "opencode.json"]);

    let value = repo.ok_json(&["setup", "opencode", "--json"]);
    assert!(
        value["meta"]["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|warning| warning.as_str().unwrap().contains("tracked by git"))
    );
}

#[test]
fn setup_mcp_refuses_to_overwrite_a_foreign_orbit_server() {
    let repo = TestRepo::new();
    std::fs::write(
        repo.path().join(".mcp.json"),
        "{\n  \"mcpServers\": {\n    \"orbit\": {\n      \"command\": \"some-other-orbit\"\n    }\n  }\n}\n",
    )
    .unwrap();

    let (_, error) = repo.err_json(&["setup", "claude", "--mcp", "--json"]);
    assert_eq!(error["error"]["code"], "CONFIG_ERROR");
    let config = repo.read_json(".mcp.json");
    assert_eq!(config["mcpServers"]["orbit"]["command"], "some-other-orbit");
}

#[test]
fn setup_mcp_never_records_the_board_dir() {
    let repo = TestRepo::new();
    let external = tempfile::tempdir().unwrap();
    let board = external.path().join("board");
    let board_arg = board.to_str().unwrap();

    let output = repo.orbit(&["--dir", board_arg, "init", "--agents", "none", "--json"]);
    assert!(output.status.success());

    let output = repo.orbit(&["--dir", board_arg, "setup", "claude", "--json"]);
    assert!(output.status.success());

    let config = repo.read_json(".mcp.json");
    assert_eq!(
        config["mcpServers"]["orbit"]["args"],
        serde_json::json!(["mcp"])
    );
    let command = config["mcpServers"]["orbit"]["command"]
        .as_str()
        .expect("command is a string");
    assert!(!command.contains(board_arg), "{command}");
    assert!(
        !config["mcpServers"]["orbit"]["args"]
            .as_array()
            .unwrap()
            .iter()
            .any(|arg| arg == "--dir"),
        "{config}"
    );
}

#[test]
fn setup_user_scope_writes_user_files_and_honors_check_and_remove() {
    let repo = TestRepo::new();
    repo.ok_json(&["setup", "opencode", "--no-mcp", "--json"]);
    let project_agents = repo.read("AGENTS.md");

    let value = repo.ok_json(&["setup", "all", "--scope", "user", "--hooks", "--json"]);
    assert_eq!(value["data"]["scope"], "user");
    let expected_root = dunce::canonicalize(repo.home()).unwrap();
    assert_eq!(
        value["data"]["root"],
        expected_root.to_string_lossy().as_ref()
    );

    let home = repo.home();
    for path in [
        ".claude/CLAUDE.md",
        ".claude/settings.json",
        ".claude.json",
        ".cursor/rules/orbit.mdc",
        ".agents/skills/orbit/SKILL.md",
        ".cursor/mcp.json",
        ".codex/AGENTS.md",
        ".codex/config.toml",
        ".config/opencode/AGENTS.md",
        ".config/opencode/opencode.json",
        ".devin/rules/orbit.md",
        ".config/devin/skills/orbit/SKILL.md",
        ".config/devin/mcp_config.json",
        ".config/devin/config.json",
    ] {
        assert!(home.join(path).is_file(), "{path} was not written");
    }
    for path in [
        "CLAUDE.md",
        ".mcp.json",
        ".codex/config.toml",
        "opencode.json",
        ".devin/mcp_config.json",
    ] {
        assert!(!repo.exists(path), "{path} leaked into project scope");
    }

    let claude = std::fs::read_to_string(home.join(".claude.json")).unwrap();
    let claude: Value = serde_json::from_str(&claude).unwrap();
    assert_eq!(
        claude["mcpServers"]["orbit"]["args"],
        serde_json::json!(["mcp"])
    );

    let edited = std::fs::read_to_string(home.join(".claude/CLAUDE.md"))
        .unwrap()
        .replace("never edit task files", "sometimes edit task files");
    std::fs::write(home.join(".claude/CLAUDE.md"), edited).unwrap();
    let (status, value) = repo.json(&[
        "setup", "all", "--scope", "user", "--hooks", "--check", "--json",
    ]);
    assert_eq!(status, 1, "{value}");
    assert_eq!(value["data"]["status"], "stale");

    repo.ok_json(&["setup", "all", "--scope", "user", "--hooks", "--json"]);
    let (status, value) = repo.json(&[
        "setup", "all", "--scope", "user", "--hooks", "--check", "--json",
    ]);
    assert_eq!(status, 0, "{value}");
    assert_eq!(value["data"]["status"], "installed");

    let (status, value) = repo.json(&["setup", "all", "--check", "--json"]);
    assert_eq!(status, 1, "{value}");
    assert_eq!(value["data"]["status"], "missing");

    repo.ok_json(&["setup", "all", "--scope", "user", "--remove", "--json"]);
    for path in [
        ".claude/CLAUDE.md",
        ".claude.json",
        ".cursor/rules/orbit.mdc",
        ".cursor/mcp.json",
        ".codex/AGENTS.md",
        ".codex/config.toml",
        ".config/opencode/AGENTS.md",
        ".config/opencode/opencode.json",
        ".devin/rules/orbit.md",
        ".config/devin/skills/orbit/SKILL.md",
        ".config/devin/mcp_config.json",
        ".config/devin/config.json",
    ] {
        assert!(!home.join(path).exists(), "{path} was not removed");
    }
    assert_eq!(repo.read("AGENTS.md"), project_agents);
}

#[test]
fn setup_print_user_scope_names_exact_files_and_writes_nothing() {
    let repo = TestRepo::new();
    let output = repo.orbit(&["setup", "claude", "--scope", "user", "--print"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("setup preview"), "{stdout}");
    let normalized = stdout.replace('\\', "/");
    assert!(normalized.contains(".claude/CLAUDE.md"), "{stdout}");
    assert!(normalized.contains(".claude.json"), "{stdout}");
    assert!(!repo.home().join(".claude/CLAUDE.md").exists());
    assert!(!repo.home().join(".claude.json").exists());
    assert!(!repo.exists("CLAUDE.md"));
}

#[test]
fn setup_user_scope_ignores_the_project_directory() {
    let repo = TestRepo::new();
    let value = repo.ok_json(&["setup", "claude", "--scope", "user", "--no-mcp", "--json"]);
    assert_eq!(value["data"]["scope"], "user");
    assert!(repo.home().join(".claude/CLAUDE.md").is_file());
    assert!(!repo.exists("CLAUDE.md"));
    assert!(!repo.home().join(".mcp.json").exists());
}

#[test]
fn setup_mattpocock_ignores_mcp_with_a_warning() {
    let repo = TestRepo::new();
    let value = repo.ok_json(&["setup", "mattpocock", "--mcp", "--json"]);
    assert!(
        value["meta"]["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|warning| warning.as_str().unwrap().contains("not an MCP client"))
    );
    assert!(repo.exists("docs/agents/issue-tracker.md"));
    assert!(!repo.exists(".mcp.json"));
}

#[test]
fn setup_refuses_to_overwrite_unmanaged_files() {
    let repo = TestRepo::new();
    std::fs::create_dir_all(repo.path().join(".cursor/rules")).unwrap();
    std::fs::write(repo.path().join(".cursor/rules/orbit.mdc"), "my own rule\n").unwrap();

    let (_, error) = repo.err_json(&["setup", "cursor", "--json"]);
    assert_eq!(error["error"]["code"], "CONFIG_ERROR");
    assert_eq!(repo.read(".cursor/rules/orbit.mdc"), "my own rule\n");
    assert!(!repo.exists(".agents/skills/orbit/SKILL.md"));

    let value = repo.ok_json(&["setup", "cursor", "--remove", "--json"]);
    assert_eq!(repo.read(".cursor/rules/orbit.mdc"), "my own rule\n");
    assert!(
        value["meta"]["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|warning| warning.as_str().unwrap().contains("not managed"))
    );
}

#[test]
fn setup_hooks_are_claude_only() {
    let repo = TestRepo::new();
    let value = repo.ok_json(&["setup", "cursor", "--hooks", "--json"]);
    assert!(
        value["meta"]["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|warning| warning
                .as_str()
                .unwrap()
                .contains("only supported for Claude"))
    );
    assert!(repo.exists(".cursor/rules/orbit.mdc"));
    assert!(!repo.exists(".claude/settings.json"));
}

#[test]
fn prime_hook_json_emits_the_session_start_envelope() {
    let repo = TestRepo::new();
    repo.init();
    repo.add("Ready task", &["-p", "highest"]);

    let output = repo.orbit(&["prime", "--hook-json", "--by", "claude"]);
    assert!(output.status.success());
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["hookSpecificOutput"]["hookEventName"], "SessionStart");
    let context = value["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(context.contains("agent: claude"));
    assert!(context.contains("Ready task"));

    let value = repo.ok_json(&["prime", "--json", "--by", "claude"]);
    assert_eq!(value["data"]["agent"], "claude");
    assert_eq!(value["data"]["ready"].as_array().unwrap().len(), 1);
    let instructions = value["data"]["instructions"].as_str().unwrap();
    assert!(instructions.contains(
        r#"`orbit done <id> --by <agent> --comment "..."` completes it and records the note with the status change; `orbit cancel <id> --by <agent>` abandons it."#
    ));

    let (_, error) = repo.err_json(&["--json", "prime", "--hook-json", "--by", "claude"]);
    assert_eq!(error["error"]["code"], "INVALID_ARGUMENT");
}

#[test]
fn setup_omits_remote_guidance_without_remote_material() {
    // No Board at all: setup still writes local-only guidance.
    let repo = TestRepo::new();
    repo.ok_json(&["setup", "codex", "--json"]);
    let agents = repo.read("AGENTS.md");
    assert!(agents.contains("BEGIN ORBIT INTEGRATION"));
    assert!(!agents.contains("`ISSUE` column"), "{agents}");
    assert!(!agents.contains("--linked"), "{agents}");

    repo.ok_json(&["setup", "mattpocock", "--json"]);
    let tracker = repo.read("docs/agents/issue-tracker.md");
    assert!(!tracker.contains("`ISSUE` column"), "{tracker}");
    assert!(!tracker.contains("--linked"), "{tracker}");
}

#[test]
fn setup_includes_remote_guidance_when_remote_material_exists() {
    for mode in ["config", "link"] {
        let repo = TestRepo::new();
        repo.init();
        if mode == "config" {
            let path = repo.board_path().join("config.toml");
            let config = std::fs::read_to_string(&path).unwrap();
            std::fs::write(
                &path,
                format!(
                    "{config}\n[[remote.projects]]\ntracker = \"github\"\nproject = \"acme/widget\"\n"
                ),
            )
            .unwrap();
        } else {
            let id = repo.add("Linked task", &[]);
            let content = repo.read_task(&id);
            let linked = content.replacen(
                "---\n",
                "---\nremote:\n  tracker: github\n  project: acme/widget\n  id: \"42\"\n",
                1,
            );
            assert_ne!(linked, content);
            repo.write_task(&id, &linked);
        }

        repo.ok_json(&["setup", "codex", "--json"]);
        let agents = repo.read("AGENTS.md");
        assert!(agents.contains("`ISSUE` column"), "{mode}: {agents}");
        assert!(agents.contains("--linked"), "{mode}: {agents}");

        repo.ok_json(&["setup", "mattpocock", "--json"]);
        let tracker = repo.read("docs/agents/issue-tracker.md");
        assert!(tracker.contains("`ISSUE` column"), "{mode}: {tracker}");
    }
}

#[test]
fn setup_reminds_to_commit_generated_files() {
    let repo = TestRepo::new();
    let output = repo.orbit(&["setup", "opencode", "--no-mcp"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("commit the generated files"), "{stdout}");

    let preview = repo.orbit(&["setup", "opencode", "--no-mcp", "--print"]);
    assert!(preview.status.success());
    let stdout = String::from_utf8_lossy(&preview.stdout);
    assert!(!stdout.contains("commit the generated files"), "{stdout}");
}

#[test]
fn setup_mattpocock_installs_overlays_idempotently() {
    let repo = TestRepo::new();
    let path = ".agents/skills/orbit-implement-spec/SKILL.md";
    repo.ok_json(&["setup", "mattpocock", "--json"]);
    let body = repo.read(path);
    assert!(body.contains("orbit-implement-spec"));
    for needle in [
        "orbit submit",
        "orbit review",
        "--verdict request-changes",
        "max_attempts",
    ] {
        assert!(body.contains(needle), "overlay missing {needle}");
    }

    let value = repo.ok_json(&["setup", "mattpocock", "--json"]);
    let files = value["data"]["files"].as_array().unwrap();
    assert!(
        files
            .iter()
            .any(|f| f["path"] == path && f["action"] == "unchanged")
    );
    let (status, _) = repo.json(&["setup", "mattpocock", "--check", "--json"]);
    assert_eq!(status, 0);

    std::fs::write(
        repo.path().join(path),
        "<!-- BEGIN ORBIT INTEGRATION (managed by orbit setup) -->\nold\n",
    )
    .unwrap();
    let (status, value) = repo.json(&["setup", "mattpocock", "--check", "--json"]);
    assert_eq!(status, 1);
    assert_eq!(value["data"]["status"], "stale");

    repo.ok_json(&["setup", "mattpocock", "--remove", "--json"]);
    assert!(!repo.exists(path));
}
