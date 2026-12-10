mod common;

use common::TestRepo;

fn write_legacy_board(repo: &TestRepo) {
    let board = repo.path().join(".git/orbit/board");
    std::fs::create_dir_all(board.join("tasks")).unwrap();
    std::fs::create_dir_all(board.join("comments")).unwrap();
    std::fs::write(
        board.join("config.toml"),
        "[board]\nbranch = \"orbit\"\n\n[id]\nprefix = \"orb-\"\n",
    )
    .unwrap();
}

fn init_child_repo(repo: &TestRepo, path: &std::path::Path) {
    std::fs::create_dir_all(path).unwrap();
    for args in [
        &["init", "-q"][..],
        &["config", "user.name", "Test"][..],
        &["config", "user.email", "test@example.com"][..],
        &["commit", "--allow-empty", "-q", "-m", "init"][..],
    ] {
        let output = repo.git_in(path, args);
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn assert_warning(value: &serde_json::Value, code: &str) {
    assert!(
        value["meta"]["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|warning| warning.as_str().unwrap().contains(code)),
        "missing {code} warning in {value}"
    );
}

#[test]
fn init_creates_the_orbit_folder_board_and_excludes_it() {
    let repo = TestRepo::new();

    let value = repo.ok_json(&["init", "--agents", "none", "--slug", "orb", "--json"]);

    let orbit = repo.path().join(".orbit");
    let dir = orbit.join("board");
    assert_eq!(value["data"]["storage"], "repository");
    assert!(dir.join("config.toml").is_file());
    assert!(!repo.path().join(".git/orbit/board").exists());
    // The Board folder is a standalone repository on branch `orbit`.
    assert!(dir.join(".git").exists());
    let branch = repo.git_in(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]);
    assert_eq!(String::from_utf8_lossy(&branch.stdout).trim(), "orbit");

    let config = std::fs::read_to_string(dir.join("config.toml")).unwrap();
    assert!(!config.contains("storage"), "{config}");

    let exclude = std::fs::read_to_string(repo.path().join(".git/info/exclude")).unwrap();
    assert!(exclude.lines().any(|line| line == "/.orbit/"), "{exclude}");

    let status = repo.git(&["status", "--porcelain", "--", ".orbit"]);
    assert!(
        String::from_utf8_lossy(&status.stdout).trim().is_empty(),
        "{}",
        String::from_utf8_lossy(&status.stdout)
    );
}

#[test]
fn commands_from_a_nested_directory_find_the_project_orbit_folder() {
    let repo = TestRepo::new();
    repo.init();
    let id = repo.add("Nested discovery", &[]);
    let nested = repo.path().join("src/deep");
    std::fs::create_dir_all(&nested).unwrap();

    let listed = repo.ok_json_in(&nested, &["list", "--all", "--json"]);

    assert_eq!(listed["data"]["issues"][0]["id"], id);
}

#[test]
fn a_secondary_worktree_resolves_the_main_orbit_folder() {
    let repo = TestRepo::new();
    repo.init();
    let id = repo.add("Shared with worktrees", &[]);
    let worktree_dir = tempfile::tempdir().unwrap();
    let worktree = worktree_dir.path().join("wt");
    repo.add_worktree(&worktree, "feature");

    let listed = repo.ok_json_in(&worktree, &["list", "--all", "--json"]);

    assert_eq!(listed["data"]["issues"][0]["id"], id);
}

#[test]
fn explicit_dir_and_orbit_dir_name_the_orbit_folder_directly() {
    let first = TestRepo::new();
    first.init();
    let first_id = first.add("First board", &[]);

    let second = TestRepo::new();
    second.init();
    let second_id = second.add("Second board", &[]);

    let first_dir = first.path().join(".orbit");
    let second_dir = second.path().join(".orbit");

    let listed = second.ok_json(&[
        "--dir",
        first_dir.to_str().unwrap(),
        "list",
        "--all",
        "--json",
    ]);
    assert_eq!(listed["data"]["issues"][0]["id"], first_id);

    let (status, value) = second.json_with_env(
        &["list", "--all", "--json"],
        &[("ORBIT_DIR", second_dir.to_str().unwrap())],
    );
    assert_eq!(status, 0, "{value}");
    assert_eq!(value["data"]["issues"][0]["id"], second_id);
}

#[test]
fn the_data_lock_lives_inside_the_orbit_folder() {
    let repo = TestRepo::new();
    repo.init();

    repo.ok_json(&["list", "--json"]);

    assert!(repo.path().join(".orbit/board/.lock").is_file());
    assert!(!repo.path().join(".git/orbit/lock").exists());
}

#[test]
fn a_legacy_local_board_is_gated_until_migrate() {
    let repo = TestRepo::new();
    write_legacy_board(&repo);

    let (status, value) = repo.json(&["list", "--json"]);

    assert_eq!(status, 1);
    assert_eq!(value["error"]["code"], "BOARD_NOT_MIGRATED");
}

#[test]
fn an_explicit_legacy_local_board_is_gated_until_migrate() {
    let repo = TestRepo::new();
    write_legacy_board(&repo);
    let board = repo.legacy_board_path();

    let (status, value) = repo.json(&["--dir", board.to_str().unwrap(), "list", "--json"]);

    assert_eq!(status, 1);
    assert_eq!(value["error"]["code"], "BOARD_NOT_MIGRATED");
}

#[test]
fn a_new_orbit_folder_and_a_legacy_board_emit_an_ambiguous_warning() {
    let repo = TestRepo::new();
    repo.init();
    write_legacy_board(&repo);

    let value = repo.ok_json(&["list", "--json"]);

    assert_warning(&value, "AMBIGUOUS_BOARD");
}

#[test]
fn init_reports_an_ambiguous_layout_when_reusing_the_new_board() {
    let repo = TestRepo::new();
    repo.init();
    write_legacy_board(&repo);

    let value = repo.ok_json(&["init", "--agents", "none", "--json"]);

    assert_warning(&value, "AMBIGUOUS_BOARD");
}

#[test]
fn init_refuses_a_second_repository_board() {
    let repo = TestRepo::new();
    repo.init();
    let other = repo.path().join("other/.orbit");

    let (status, value) = repo.json(&[
        "init",
        other.to_str().unwrap(),
        "--agents",
        "none",
        "--json",
    ]);

    assert_eq!(status, 1);
    assert_eq!(value["error"]["code"], "ALREADY_INITIALIZED");
}

#[test]
fn init_refuses_when_only_a_legacy_board_exists() {
    let repo = TestRepo::new();
    write_legacy_board(&repo);

    let (status, value) = repo.json(&["init", "--agents", "none", "--json"]);

    assert_eq!(status, 1);
    assert_eq!(value["error"]["code"], "ALREADY_INITIALIZED");
    assert!(!repo.path().join(".orbit").exists());
}

#[test]
fn a_repository_mode_board_records_its_storage() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let board = parent.path().join("shared");
    let internal = board.join(".orbit/board");

    let value = repo.ok_json(&[
        "init",
        board.to_str().unwrap(),
        "--agents",
        "none",
        "--json",
    ]);

    assert_eq!(value["data"]["storage"], "repository");
    let config = std::fs::read_to_string(internal.join("config.toml")).unwrap();
    assert!(!config.contains("storage"), "{config}");
}

#[test]
fn init_recreates_a_deleted_board_folder() {
    let repo = TestRepo::new();
    repo.init();
    repo.add("Does not survive deletion", &[]);
    let dir = repo.path().join(".orbit");

    // A standalone Board folder has no worktree branch to re-attach; deleting
    // it deletes the Board, and `init` starts a fresh one.
    std::fs::remove_dir_all(&dir).unwrap();
    repo.ok_json(&["init", "--agents", "none", "--json"]);

    assert!(dir.join("board/config.toml").is_file());
    let listed = repo.ok_json(&["list", "--all", "--json"]);
    assert_eq!(listed["data"]["count"], 0);
}

#[test]
fn a_board_in_the_home_directory_resolves_from_its_subdirectories() {
    let repo = TestRepo::new();
    let home = tempfile::tempdir().unwrap();
    let home_str = home.path().to_str().unwrap();
    let env = [("HOME", home_str), ("USERPROFILE", home_str)];

    // `init` outside Git anchors a Board at <dir>/.orbit/board; running it
    // with the home directory as the working directory places an ordinary
    // Board in ~ — there is no distinct global layout.
    let (status, init) =
        repo.json_in_with_env(home.path(), &["init", "--agents", "none", "--json"], &env);
    assert_eq!(status, 0, "{init}");
    assert_eq!(init["data"]["prefix"], "orb-");
    assert_eq!(init["data"]["storage"], "repository");
    assert!(home.path().join(".orbit/board/config.toml").is_file());

    let nested = home.path().join("projects/api");
    std::fs::create_dir_all(&nested).unwrap();
    let (status, value) = repo.json_in_with_env(&nested, &["list", "--json"], &env);

    assert_eq!(status, 0, "{value}");
    assert_eq!(value["data"]["count"], 0);
}

#[test]
fn an_explicit_legacy_board_root_is_still_rejected_when_it_has_no_board() {
    let repo = TestRepo::new();
    let empty = tempfile::tempdir().unwrap();

    let (status, value) = repo.json(&["--dir", empty.path().to_str().unwrap(), "list", "--json"]);

    assert_eq!(status, 1);
    assert_eq!(value["error"]["code"], "BOARD_NOT_FOUND");
}

#[test]
fn repo_add_links_another_repository_to_the_board() {
    let first = TestRepo::new();
    first.init();
    let id = first.add("Shared from .orbit", &[]);
    let dir = first.path().join(".orbit");

    let second = TestRepo::new();
    // `orbit repo add` records the member Repository and writes the link
    // pointer that makes discovery inside it resolve this Board.
    let added = first.ok_json(&[
        "--dir",
        dir.to_str().unwrap(),
        "repo",
        "add",
        second.path().to_str().unwrap(),
        "--name",
        "second",
        "--json",
    ]);
    assert_eq!(added["data"]["repository"]["name"], "second");
    assert!(second.path().join(".git/orbit/link").is_file());

    let listed = second.ok_json(&["list", "--all", "--json"]);
    assert_eq!(listed["data"]["issues"][0]["id"], id);
}

#[test]
fn a_link_naming_an_orbit_pointer_file_resolves_the_board() {
    let host = TestRepo::new();
    host.init();
    let id = host.add("Shared through a pointer link", &[]);
    let host_board = host.path().join(".orbit/board");

    // A workspace whose `.orbit/board` is a pointer file naming the visible
    // Board folder.
    let parent = tempfile::tempdir().unwrap();
    let workspace = parent.path().join("acme");
    std::fs::create_dir_all(workspace.join(".orbit")).unwrap();
    std::fs::write(
        workspace.join(".orbit/board"),
        format!("{}\n", host_board.display()),
    )
    .unwrap();

    // The member Repository's link names the pointer file itself, the shape
    // older `repo add` runs left behind.
    let member = TestRepo::new();
    let link = member.path().join(".git/orbit/link");
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::fs::write(
        &link,
        format!("{}\n", workspace.join(".orbit/board").display()),
    )
    .unwrap();

    let listed = member.ok_json(&["list", "--all", "--json"]);

    assert_eq!(listed["data"]["issues"][0]["id"], id);
}

#[test]
fn a_linked_legacy_workspace_board_is_gated_until_migrate() {
    let parent = tempfile::tempdir().unwrap();
    let workspace = parent.path().join("acme");
    // A pre-ADR-0019 Workspace Board: `board/` directly under the Workspace
    // root with no `.orbit` Orbit folder.
    let nested = workspace.join("board");
    std::fs::create_dir_all(nested.join("tasks")).unwrap();
    std::fs::create_dir_all(nested.join("comments")).unwrap();
    std::fs::write(
        nested.join("config.toml"),
        "[board]\nbranch = \"orbit\"\n\n[id]\nprefix = \"orb-\"\n",
    )
    .unwrap();

    // The link pointer still resolves the nested legacy Board; commands are
    // gated until `orbit migrate` converts it.
    let joiner = TestRepo::new();
    let link = joiner.path().join(".git/orbit/link");
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::fs::write(&link, format!("{}\n", workspace.display())).unwrap();

    let (status, listed) = joiner.json(&["list", "--json"]);
    assert_eq!(status, 1);
    assert_eq!(listed["error"]["code"], "BOARD_NOT_MIGRATED");
}

#[test]
fn a_new_board_whose_path_ends_in_orbit_board_uses_its_own_lock() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let board = parent.path().join("orbit/board");

    repo.ok_json(&[
        "init",
        board.to_str().unwrap(),
        "--agents",
        "none",
        "--json",
    ]);
    repo.ok_json(&["--dir", board.to_str().unwrap(), "list", "--json"]);

    assert!(board.join(".lock").is_file());
    assert!(!parent.path().join("orbit/lock").exists());
}

#[test]
fn a_legacy_config_without_storage_is_gated_until_migrate() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let board = parent.path().join("old-board");
    std::fs::create_dir_all(board.join("tasks")).unwrap();
    std::fs::create_dir_all(board.join("comments")).unwrap();
    std::fs::write(
        board.join("config.toml"),
        "contract = \"1.0.0\"\n[board]\nbranch = \"orbit\"\n\n[id]\nprefix = \"orb-\"\n",
    )
    .unwrap();

    // A Board folder without its own `.git` predates ADR 0019 and refuses
    // commands until `orbit migrate` makes it a standalone repository.
    let (status, value) = repo.json(&["--dir", board.to_str().unwrap(), "list", "--json"]);
    assert_eq!(status, 1);
    assert_eq!(value["error"]["code"], "BOARD_NOT_MIGRATED");

    let migrated = repo.ok_json(&[
        "--dir",
        board.to_str().unwrap(),
        "migrate",
        "--apply",
        "--json",
    ]);
    assert_eq!(migrated["data"]["applied"], true);
    assert!(board.join(".git").exists());

    let value = repo.ok_json(&["--dir", board.to_str().unwrap(), "list", "--json"]);
    assert_eq!(value["data"]["count"], 0);
    assert!(value["meta"].get("warnings").is_none(), "{value}");
}

#[test]
fn init_creates_a_workspace_board_inside_a_non_git_root() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let workspace = parent.path().join("acme");
    std::fs::create_dir(&workspace).unwrap();
    let cache = workspace.join(".orbit/cache");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join("keep.json"), "cached snapshot").unwrap();

    let value = repo.ok_json_in(
        parent.path(),
        &[
            "init",
            workspace.to_str().unwrap(),
            "--agents",
            "none",
            "--json",
        ],
    );

    let internal = workspace.join(".orbit");
    assert_eq!(
        value["data"]["board"],
        dunce::canonicalize(internal.join("board"))
            .unwrap()
            .to_str()
            .unwrap()
    );
    assert!(internal.join("board/config.toml").is_file());
    assert!(internal.join("cache").is_dir());
    assert_eq!(
        std::fs::read_to_string(cache.join("keep.json")).unwrap(),
        "cached snapshot"
    );
    assert!(!workspace.join("config.toml").exists());
}

#[test]
fn workspace_board_resolves_from_root_and_every_nested_repository_level() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let workspace = parent.path().join("acme");
    std::fs::create_dir(&workspace).unwrap();
    repo.ok_json_in(
        parent.path(),
        &[
            "init",
            workspace.to_str().unwrap(),
            "--agents",
            "none",
            "--json",
        ],
    );
    let child = workspace.join("api");
    init_child_repo(&repo, &child);
    let nested = child.join("src/deep");
    std::fs::create_dir_all(&nested).unwrap();

    let initialized = repo.ok_json_in(&child, &["init", "--agents", "none", "--json"]);
    assert_eq!(initialized["data"]["created"], false);
    assert_eq!(
        initialized["data"]["board"],
        dunce::canonicalize(workspace.join(".orbit/board"))
            .unwrap()
            .to_str()
            .unwrap()
    );
    assert!(!child.join(".orbit").exists());

    let added = repo.ok_json_in(&workspace, &["add", "Workspace task", "--json"]);
    let id = added["data"]["id"].as_str().unwrap();
    for cwd in [&workspace, &child, &nested] {
        let listed = repo.ok_json_in(cwd, &["list", "--all", "--json"]);
        assert_eq!(
            listed["data"]["issues"][0]["id"],
            id,
            "from {}",
            cwd.display()
        );
    }
    assert!(!child.join(".git/orbit/link").exists());
}

#[test]
fn dir_and_orbit_dir_accept_a_workspace_root() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let workspace = parent.path().join("acme");
    std::fs::create_dir(&workspace).unwrap();
    repo.ok_json_in(
        parent.path(),
        &[
            "init",
            workspace.to_str().unwrap(),
            "--agents",
            "none",
            "--json",
        ],
    );
    let added = repo.ok_json_in(&workspace, &["add", "Workspace override", "--json"]);
    let id = added["data"]["id"].as_str().unwrap();

    let listed = repo.ok_json(&[
        "--dir",
        workspace.to_str().unwrap(),
        "list",
        "--all",
        "--json",
    ]);
    assert_eq!(listed["data"]["issues"][0]["id"], id);

    let (status, listed) = repo.json_with_env(
        &["list", "--all", "--json"],
        &[("ORBIT_DIR", workspace.to_str().unwrap())],
    );
    assert_eq!(status, 0, "{listed}");
    assert_eq!(listed["data"]["issues"][0]["id"], id);
}

#[test]
fn an_outside_repository_can_join_the_workspace_board_as_a_member() {
    let creator = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let workspace = parent.path().join("acme");
    std::fs::create_dir(&workspace).unwrap();
    creator.ok_json_in(
        parent.path(),
        &[
            "init",
            workspace.to_str().unwrap(),
            "--agents",
            "none",
            "--json",
        ],
    );
    let added = creator.ok_json_in(&workspace, &["add", "Member task", "--json"]);
    let id = added["data"]["id"].as_str().unwrap();

    let outside = TestRepo::new();
    creator.ok_json_in(
        &workspace,
        &[
            "repo",
            "add",
            outside.path().to_str().unwrap(),
            "--name",
            "outside",
            "--json",
        ],
    );
    let listed = outside.ok_json(&["list", "--all", "--json"]);

    assert_eq!(listed["data"]["issues"][0]["id"], id);
}

#[test]
fn workspace_init_merges_a_child_repository_board() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let workspace = parent.path().join("acme");
    std::fs::create_dir(&workspace).unwrap();
    let child = workspace.join("api");
    init_child_repo(&repo, &child);
    repo.ok_json_in(&child, &["init", "--agents", "none", "--json"]);
    let child_task = repo.ok_json_in(&child, &["add", "Child task", "--json"])["data"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    // `init` on the anchor detects the child Board, merges its Tasks into the
    // new Board, and keeps the child Board as a backup.
    let value = repo.ok_json_in(
        parent.path(),
        &[
            "init",
            workspace.to_str().unwrap(),
            "--agents",
            "none",
            "--json",
        ],
    );

    let board = workspace.join(".orbit/board");
    assert_eq!(value["data"]["created"], true);
    assert!(board.join("config.toml").is_file());
    assert!(
        workspace.join(".orbit/backups/api/config.toml").is_file(),
        "child Board should be relocated under .orbit/backups"
    );
    assert!(!child.join(".orbit/board").exists());
    assert_warning(&value, "merged");

    // The merged Task keeps its ID and records its Repository.
    let listed = repo.ok_json_in(&workspace, &["list", "--all", "--json"]);
    let tasks = listed["data"]["issues"].as_array().unwrap();
    assert_eq!(tasks.len(), 1, "{listed}");
    assert_eq!(tasks[0]["id"], child_task);
    let content =
        std::fs::read_to_string(board.join("tasks").join(format!("{child_task}.md"))).unwrap();
    assert!(content.contains("repository: api"), "{content}");

    // The child repository now discovers the merged Board and is a member.
    let members = repo.ok_json_in(&workspace, &["repo", "list", "--json"]);
    let repositories = members["data"]["repositories"].as_array().unwrap();
    assert!(
        repositories
            .iter()
            .any(|entry| entry["name"] == "api" && entry["kind"] == "child"),
        "{members}"
    );
    let from_child = repo.ok_json_in(&child, &["list", "--all", "--json"]);
    assert_eq!(from_child["data"]["issues"][0]["id"], child_task);
}

#[test]
fn child_board_collision_does_not_publish_earlier_imports() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let anchor = parent.path().join("acme");
    let first = anchor.join("a");
    let second = anchor.join("b");
    init_child_repo(&repo, &first);
    init_child_repo(&repo, &second);
    repo.ok_json_in(&first, &["init", "--agents", "none", "--json"]);
    let source = first.join(".orbit/board");
    let added = repo.ok_json_in(
        parent.path(),
        &[
            "--dir",
            source.to_str().unwrap(),
            "add",
            "Original",
            "--json",
        ],
    );
    let id = added["data"]["id"].as_str().unwrap();
    repo.ok_json_in(
        parent.path(),
        &[
            "--dir",
            source.to_str().unwrap(),
            "comment",
            "add",
            id,
            "--by",
            "test",
            "--body",
            "Keep this comment",
            "--json",
        ],
    );
    std::fs::create_dir_all(second.join(".orbit")).unwrap();
    let cloned = repo.git_in(
        parent.path(),
        &[
            "clone",
            source.to_str().unwrap(),
            second.join(".orbit/board").to_str().unwrap(),
        ],
    );
    assert!(cloned.status.success(), "{cloned:?}");
    repo.ok_json_in(
        parent.path(),
        &[
            "--dir",
            second.join(".orbit/board").to_str().unwrap(),
            "update",
            id,
            "--title",
            "Conflicting",
            "--json",
        ],
    );
    let source_task = std::fs::read(source.join("tasks").join(format!("{id}.md"))).unwrap();
    let args = [
        "init",
        anchor.to_str().unwrap(),
        "--agents",
        "none",
        "--json",
    ];
    let (status, failure) = repo.json_in(parent.path(), &args);
    assert_eq!(status, 1);
    assert_eq!(failure["error"]["code"], "CONFIG_ERROR");
    assert!(failure["error"]["message"].as_str().unwrap().contains(id));
    let destination = anchor.join(".orbit/board");
    assert!(
        !destination.join("tasks").join(format!("{id}.md")).exists(),
        "a later collision must not publish earlier Tasks"
    );
    assert!(
        !destination
            .join("comments")
            .join(format!("{id}.md"))
            .exists()
    );
    let config = std::fs::read_to_string(destination.join("config.toml")).unwrap();
    assert!(!config.contains("accepted_prefixes"), "{config}");
    assert_eq!(
        std::fs::read(source.join("tasks").join(format!("{id}.md"))).unwrap(),
        source_task
    );
    assert!(second.join(".orbit/board/config.toml").is_file());
    assert!(!anchor.join(".orbit/backups").exists());
    let (_, retry) = repo.json_in(parent.path(), &args);
    assert_eq!(retry["error"]["message"], failure["error"]["message"]);
}

#[test]
fn child_board_retry_accepts_previously_imported_repository_attribution() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let anchor = parent.path().join("acme");
    let child = anchor.join("api");
    init_child_repo(&repo, &child);
    repo.ok_json_in(&child, &["init", "--agents", "none", "--json"]);
    let source = child.join(".orbit/board");
    let added = repo.ok_json_in(
        parent.path(),
        &[
            "--dir",
            source.to_str().unwrap(),
            "add",
            "Board-wide Task",
            "--json",
        ],
    );
    let id = added["data"]["id"].as_str().unwrap();
    repo.ok_json_in(
        parent.path(),
        &[
            "--dir",
            source.to_str().unwrap(),
            "comment",
            "add",
            id,
            "--by",
            "test",
            "--body",
            "Preserved on retry",
            "--json",
        ],
    );
    let args = [
        "init",
        anchor.to_str().unwrap(),
        "--agents",
        "none",
        "--json",
    ];
    repo.ok_json_in(parent.path(), &args);
    let destination = anchor.join(".orbit/board");
    let task_path = destination.join("tasks").join(format!("{id}.md"));
    let imported = std::fs::read(&task_path).unwrap();
    assert!(String::from_utf8_lossy(&imported).contains("repository: api"));
    let comments_path = destination.join("comments").join(format!("{id}.md"));
    let comments = std::fs::read(&comments_path).unwrap();
    // Restore the source Board as if publication finished but backup relocation did not.
    std::fs::rename(anchor.join(".orbit/backups/api"), &source).unwrap();
    repo.ok_json_in(parent.path(), &args);
    assert_eq!(std::fs::read(&task_path).unwrap(), imported);
    assert_eq!(std::fs::read(&comments_path).unwrap(), comments);
    assert!(anchor.join(".orbit/backups/api/config.toml").is_file());
    assert!(!source.exists());
    let listed = repo.ok_json_in(&child, &["list", "--all", "--json"]);
    assert_eq!(listed["data"]["issues"].as_array().unwrap().len(), 1);
    assert_eq!(listed["data"]["issues"][0]["id"], id);
    let config: toml::Value =
        toml::from_str(&std::fs::read_to_string(destination.join("config.toml")).unwrap()).unwrap();
    assert_eq!(
        config["id"]["accepted_prefixes"].as_array().unwrap().len(),
        1
    );
    // A retry must still reject an actual edit in the destination.
    std::fs::rename(anchor.join(".orbit/backups/api"), &source).unwrap();
    repo.ok_json_in(
        &anchor,
        &["update", id, "--title", "Keep my edit", "--json"],
    );
    let edited = std::fs::read(&task_path).unwrap();
    let (status, failure) = repo.json_in(parent.path(), &args);
    assert_eq!(status, 1);
    assert_eq!(failure["error"]["code"], "CONFIG_ERROR");
    assert_eq!(std::fs::read(&task_path).unwrap(), edited);
    assert!(source.is_dir());
}

#[test]
fn a_child_repository_under_the_anchor_is_a_member_repository() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let workspace = parent.path().join("acme");
    std::fs::create_dir(&workspace).unwrap();
    repo.ok_json_in(
        parent.path(),
        &[
            "init",
            workspace.to_str().unwrap(),
            "--agents",
            "none",
            "--json",
        ],
    );
    let child = workspace.join("api");
    init_child_repo(&repo, &child);
    let nested = child.join("src/deep");
    std::fs::create_dir_all(&nested).unwrap();

    // `init` inside the child reuses the anchor Board; no second Board is
    // created and no ambiguity is reported.
    let initialized = repo.ok_json_in(&child, &["init", "--agents", "none", "--json"]);
    assert_eq!(initialized["data"]["created"], false);
    assert_eq!(
        initialized["data"]["board"],
        dunce::canonicalize(workspace.join(".orbit/board"))
            .unwrap()
            .to_str()
            .unwrap()
    );
    assert!(!child.join(".orbit").exists());

    // Tasks created inside the member Repository record it in `repo`.
    let added = repo.ok_json_in(&child, &["add", "Child task", "--json"]);
    let id = added["data"]["id"].as_str().unwrap().to_string();
    let content = std::fs::read_to_string(
        workspace
            .join(".orbit/board/tasks")
            .join(format!("{id}.md")),
    )
    .unwrap();
    assert!(content.contains("repository: api"), "{content}");
}

#[test]
fn workspace_init_refuses_an_unrecognized_orbit_layout() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let workspace = parent.path().join("acme");
    std::fs::create_dir_all(workspace.join(".orbit")).unwrap();
    std::fs::write(workspace.join(".orbit/user-data"), "keep me").unwrap();

    let (status, value) = repo.json_in(
        parent.path(),
        &[
            "init",
            workspace.to_str().unwrap(),
            "--agents",
            "none",
            "--json",
        ],
    );

    assert_eq!(status, 1);
    assert_eq!(value["error"]["code"], "ALREADY_INITIALIZED");
    assert!(workspace.join(".orbit/user-data").is_file());
}

#[test]
fn a_child_board_under_the_anchor_is_merged_not_ambiguous() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let workspace = parent.path().join("acme");
    std::fs::create_dir(&workspace).unwrap();
    repo.ok_json_in(
        parent.path(),
        &[
            "init",
            workspace.to_str().unwrap(),
            "--agents",
            "none",
            "--json",
        ],
    );
    let child = workspace.join("api");
    init_child_repo(&repo, &child);

    // A child repository cannot shadow the anchor Board with its own: `init`
    // inside it reuses the anchor Board, and `repo list` reports it as a
    // member Repository.
    repo.ok_json_in(&child, &["init", "--agents", "none", "--json"]);
    let added = repo.ok_json_in(&workspace, &["add", "Workspace task", "--json"]);
    let id = added["data"]["id"].as_str().unwrap();

    let listed = repo.ok_json_in(&child, &["list", "--all", "--json"]);
    assert_eq!(listed["data"]["issues"][0]["id"], id);
    assert!(listed["meta"].get("warnings").is_none(), "{listed}");
}

#[test]
fn workspace_init_reports_the_legacy_dot_orbit_board_for_migration() {
    let repo = TestRepo::new();
    let parent = tempfile::tempdir().unwrap();
    let workspace = parent.path().join("acme");
    let legacy = workspace.join(".orbit");
    std::fs::create_dir_all(legacy.join("tasks")).unwrap();
    std::fs::create_dir_all(legacy.join("comments")).unwrap();
    std::fs::write(
        legacy.join("config.toml"),
        "[board]\nbranch = \"orbit\"\n\n[id]\nprefix = \"orb-\"\n",
    )
    .unwrap();

    let (status, value) = repo.json_in(
        parent.path(),
        &[
            "init",
            workspace.to_str().unwrap(),
            "--agents",
            "none",
            "--json",
        ],
    );

    assert_eq!(status, 1);
    assert_eq!(value["error"]["code"], "CONFIG_ERROR");
    assert!(
        value["error"]["message"]
            .as_str()
            .unwrap()
            .contains("--dir")
    );
    assert!(legacy.join("config.toml").is_file());
    assert!(!workspace.join(".orbit/board").exists());

    let (status, compatible) = repo.json(&["--dir", legacy.to_str().unwrap(), "list", "--json"]);
    assert_eq!(status, 1);
    assert_eq!(compatible["error"]["code"], "BOARD_NOT_MIGRATED");
}

#[test]
fn scoped_board_access_holds_and_releases_the_selected_lock() {
    use orbit_tracker::board::{AccessMode, BoardAccess};
    let repo = TestRepo::new();
    repo.init();
    let root = repo.board_path();
    let access = BoardAccess::open(Some(&root), AccessMode::Write).unwrap();
    assert_eq!(access.board().root, dunce::canonicalize(&root).unwrap());
    assert!(access.board().lock_shared().is_err());
    drop(access);
    let first = BoardAccess::open(Some(&root), AccessMode::Inspect).unwrap();
    let second = BoardAccess::open(Some(&root), AccessMode::Read).unwrap();
    assert!(first.board().lock_exclusive().is_err());
    drop(first);
    drop(second);
    let _writer = BoardAccess::open(Some(&root), AccessMode::Write).unwrap();
}
