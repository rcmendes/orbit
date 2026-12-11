mod common;

use common::TestRepo;

const BODY: &str = "# Spec\n\nAs **Ana** I want `x`.\n\n- [ ] open item\n- [x] done item\n\n| Actor | Goal |\n|-------|------|\n| Ana | Read |\n";

#[test]
fn markdown_round_trips_and_renders_readably() {
    let repo = TestRepo::new();
    repo.init();
    let id = repo.add("Rich", &["--body", BODY]);
    repo.ok_json(&[
        "comment",
        "add",
        id.as_str(),
        "--by",
        "ana",
        "--body",
        BODY,
        "--json",
    ]);

    let json = repo.ok_json(&["show", id.as_str(), "--json"]);
    assert_eq!(
        json["data"]["body"].as_str().unwrap().trim_end(),
        BODY.trim_end()
    );
    let comments = repo.ok_json(&["comment", "list", id.as_str(), "--json"]);
    assert_eq!(
        comments["data"]["comments"][0]["body"]
            .as_str()
            .unwrap()
            .trim_end(),
        BODY.trim_end()
    );

    let human = String::from_utf8(repo.orbit(&["show", id.as_str()]).stdout).unwrap();
    assert!(human.contains("Spec\n====\n"), "{human}");
    assert!(human.contains("As Ana I want `x`."), "{human}");
    assert!(
        human.contains("☐ open item") && human.contains("☑ done item"),
        "{human}"
    );
    assert!(human.contains("Actor │ Goal"), "{human}");
    let listed = String::from_utf8(repo.orbit(&["comment", "list", id.as_str()]).stdout).unwrap();
    assert!(listed.contains("☑ done item"), "{listed}");
}
