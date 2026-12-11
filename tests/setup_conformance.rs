//! Executes every tracker operation the upstream mattpocock skills document,
//! using the command Orbit's generated `docs/agents/issue-tracker.md` maps it
//! to, against a temp Board. A new documented operation without a check here
//! fails the test and names the operation.

mod common;

use common::TestRepo;
use serde_json::Value;

const AGENT: &str = "conformance";

/// Split a command line on whitespace, keeping double-quoted spans together.
fn tokens(line: &str) -> Vec<String> {
    let (mut out, mut cur, mut quoted, mut any) = (vec![], String::new(), false, false);
    for ch in line.chars() {
        match ch {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    out.push(std::mem::take(&mut cur));
                    any = false;
                }
            }
            c => {
                cur.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(cur);
    }
    out
}

/// Every operation the generated doc documents, as `(operation, command)`:
/// the bold-labelled bullets, every `orbit` line of each publish block, and
/// the first command of the fetch block.
fn documented_operations(doc: &str) -> Vec<(String, String)> {
    let first_orbit = |text: &str| {
        text.split('`')
            .skip(1)
            .step_by(2)
            .find(|span| span.starts_with("orbit "))
            .map(str::to_string)
    };
    let (mut ops, mut section, mut in_block) = (vec![], String::new(), false);
    for line in doc.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            section = heading.to_string();
        } else if line.starts_with("```") {
            in_block = !in_block;
        } else if in_block && line.starts_with("orbit ") {
            if section.contains("publish") {
                ops.push(("publish".to_string(), line.to_string()));
            } else if !ops.iter().any(|(name, _)| name == "fetch") {
                ops.push(("fetch".to_string(), line.to_string()));
            }
        } else if let Some(rest) = line.strip_prefix("- **") {
            let label = rest.split(":**").next().unwrap();
            let group = section.split_whitespace().next().unwrap_or("");
            if matches!(group, "Conventions" | "Wayfinding") {
                let command = first_orbit(rest).unwrap_or_else(|| {
                    panic!("operation `{group}/{label}` documents no orbit command")
                });
                ops.push((format!("{group}/{label}"), command));
            }
        }
    }
    ops
}

/// The first ```json fenced block in the doc — the publish section's plan
/// sample.
fn json_block(doc: &str) -> String {
    let start = doc
        .find("```json\n")
        .unwrap_or_else(|| panic!("doc has no ```json block:\n{doc}"))
        + "```json\n".len();
    let end = doc[start..].find("```").expect("unclosed ```json block") + start;
    doc[start..end].trim_end().to_string()
}

struct Run<'a> {
    repo: &'a TestRepo,
}

impl Run<'_> {
    /// Execute a documented command with `<placeholder>` substitutions and
    /// return `data` of the JSON envelope.
    fn exec(&self, op: &str, command: &str, subs: &[(&str, &str)]) -> Value {
        let mut line = command.to_string();
        for (name, value) in subs {
            line = line.replace(&format!("<{name}>"), value);
        }
        let mut args = tokens(&line);
        assert_eq!(args.remove(0), "orbit", "operation `{op}`: {command}");
        if !args.iter().any(|arg| arg == "--json") {
            args.push("--json".into());
        }
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let (status, value) = if args.contains(&"--body-file") {
            self.repo
                .json_with_stdin(&args, "Body for the conformance check.\n")
        } else {
            self.repo.json(&args)
        };
        assert!(
            status == 0 && value["ok"] == true,
            "documented operation `{op}` failed: `{command}` -> {value}"
        );
        value["data"].clone()
    }

    fn id(data: &Value) -> String {
        data["id"].as_str().expect("data.id").to_string()
    }
}

#[test]
fn every_documented_upstream_operation_executes_against_a_board() {
    let repo = TestRepo::new();
    repo.init();
    // The guide contract uses triage transitions supplied by the consumer.
    std::fs::write(
        repo.path().join("triage.toml"),
        include_str!("fixtures/triage-profile.toml"),
    )
    .unwrap();
    repo.ok_json(&["setup", "./triage.toml", "--json"]);
    repo.ok_json(&["setup", "mattpocock", "--json"]);
    let doc = repo.read("docs/agents/issue-tracker.md");
    let ops = documented_operations(&doc);
    let command = |op: &str| {
        ops.iter()
            .find(|(name, _)| name == op)
            .unwrap_or_else(|| {
                panic!("operation `{op}` is missing from the generated tracker doc:\n{doc}")
            })
            .1
            .clone()
    };
    let run = Run { repo: &repo };
    let done = std::cell::RefCell::new(Vec::<&str>::new());
    let step = |op: &'static str, subs: &[(&str, &str)]| {
        done.borrow_mut().push(op);
        run.exec(op, &command(op), subs)
    };

    // The publish section documents a batch plan plus a single-ticket path;
    // run every orbit line in its bash blocks, in order.
    let publish: Vec<String> = ops
        .iter()
        .filter(|(name, _)| name == "publish")
        .map(|(_, line)| line.clone())
        .collect();
    assert!(
        publish.len() >= 4,
        "publish section must document the batch pair and the single-ticket pair:\n{doc}"
    );

    // The plan sample, with the doc's placeholders filled in, is the
    // `plan.json` the batch lines read.
    let mut plan = json_block(&doc);
    for (name, value) in [
        ("spec-key", "spec"),
        ("spec title", "Spec title"),
        ("slug-a", "a"),
        ("slug-b", "b"),
        ("ticket A", "Ticket A"),
        ("ticket B", "Ticket B"),
        ("repository", "repo"),
        ("scope and decisions", "Scope"),
        ("acceptance criteria", "AC"),
    ] {
        assert!(
            plan.contains(&format!("<{name}>")),
            "plan sample has no `<{name}>` placeholder:\n{plan}"
        );
        plan = plan.replace(&format!("<{name}>"), value);
    }
    std::fs::write(repo.path().join("plan.json"), plan).unwrap();

    let count = |repo: &TestRepo| {
        repo.ok_json(&["list", "--all", "--include-closed", "--json"])["data"]["issues"]
            .as_array()
            .unwrap()
            .len()
    };
    let before = count(&repo);

    let dry = run.exec("publish", &publish[0], &[]);
    assert_eq!(dry["dry_run"], true, "dry run must be flagged: {dry}");
    assert_eq!(dry["committed"], false, "dry run must not commit: {dry}");
    assert_eq!(count(&repo), before, "dry run created Issues");

    let applied = run.exec("publish", &publish[1], &[]);
    let keys = applied["keys"].as_object().expect("data.keys");
    let spec = keys["spec"].as_str().unwrap().to_string();
    let ticket_a = keys["spec:a"].as_str().unwrap().to_string();
    let ticket_b = keys["spec:b"].as_str().unwrap().to_string();
    for id in [&ticket_a, &ticket_b] {
        let shown = repo.ok_json(&["show", id, "--json"]);
        assert_eq!(
            shown["data"]["parent"].as_str().unwrap(),
            spec,
            "ticket {id} is not a sub-issue of the spec"
        );
        assert_eq!(shown["data"]["status"].as_str().unwrap(), "Ready");
    }
    let ready: Vec<String> = repo.ok_json(&["ready", "--all", "--json"])["data"]["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["id"].as_str().unwrap().to_string())
        .collect();
    assert!(
        ready.contains(&ticket_a),
        "unblocked ticket A must be ready: {ready:?}"
    );
    assert!(
        !ready.contains(&ticket_b),
        "ticket B depends on A and must not be ready: {ready:?}"
    );

    let single = Run::id(&run.exec("publish", &publish[2], &[("title", "Published")]));
    run.exec("publish", &publish[3], &[("ID", &single)]);
    let shown = repo.ok_json(&["show", &single, "--json"]);
    assert_eq!(shown["data"]["status"].as_str().unwrap(), "Ready");
    done.borrow_mut().push("publish");
    // Later steps need an Issue that can parent a sub-issue: the epic spec.
    let a = spec;
    let fetched = step("fetch", &[("ID", &a)]);
    assert_eq!(
        Run::id(&fetched),
        a,
        "operation `fetch` returned another Issue"
    );
    let b = Run::id(&step("Conventions/Create", &[]));
    step("Conventions/Read", &[("ID", &b)]);
    let listed = step("Conventions/List", &[]);
    assert!(
        listed.to_string().contains(&a),
        "operation `List` omits {a}"
    );
    let c = Run::id(&step("Conventions/Sub-issue", &[("PARENT_ID", &a)]));
    step("Conventions/Blocking", &[("ID", &b), ("DEP-ID", &a)]);
    step("Conventions/Count open blockers", &[("ID", &a)]);
    step("Conventions/Comment", &[("ID", &c), ("agent", AGENT)]);

    let map = Run::id(&step("Wayfinding/Map", &[("destination", "Somewhere")]));
    let t1 = Run::id(&step(
        "Wayfinding/Child ticket",
        &[("child title", "T1"), ("map-id", &map)],
    ));
    let t2 = Run::id(&step(
        "Wayfinding/Child ticket",
        &[("child title", "T2"), ("map-id", &map)],
    ));
    step(
        "Wayfinding/Blocking",
        &[("task-id", &t2), ("dependency-id", &t1)],
    );
    for id in [&t1, &t2] {
        repo.ok_json(&["transition", id, "ready-for-agent", "--json"]);
    }
    let frontier = step("Wayfinding/Frontier query", &[("map-id", &map)]).to_string();
    assert!(
        frontier.contains(&t1) && !frontier.contains(&t2),
        "operation `Frontier query` must list only the unblocked child: {frontier}"
    );
    step("Wayfinding/Claim", &[("id", &t1), ("agent", AGENT)]);
    step("Wayfinding/Resolve", &[("id", &t1), ("agent", AGENT)]);

    repo.ok_json(&["transition", &c, "ready-for-agent", "--json"]);
    repo.ok_json(&["claim", &c, "--by", AGENT, "--json"]);
    step("Conventions/Close", &[("ID", &c), ("agent", AGENT)]);

    // Anything documented without a check above is a new upstream operation.
    let done = done.borrow();
    for (op, _) in &ops {
        assert!(
            done.contains(&op.as_str()),
            "documented operation `{op}` has no conformance check in tests/setup_conformance.rs"
        );
    }
}
