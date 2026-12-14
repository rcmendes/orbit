# Comments: orbit-wc6fk4

<!-- orbit:comment {"author":"devin","created_at":"2026-11-13T15:17:21.608860Z"} -->
Architecture review 2026-11-13: first step of epic orbit-sv6jvt. The same session and client should feed the adapter and the shared diagnosis (orbit-sv6jvt.2p5zgh).
<!-- /orbit:comment -->

<!-- orbit:comment {"author":"devin","created_at":"2026-11-13T16:55:10.889105Z"} -->
Client built once at each remote command edge (github_resolver helper / existing cmd_status, doctor_issues, connect_origin, cmd_connect_fields, cmd_connect_project sites) and shared via BoardResolver::with_client into every adapter the operation resolves. BoardResolver::new keeps a lazy client_from_env default in port.rs for paths that may not touch GitHub (auto-push hook, triage publishability, issues refresh with zero projects); that lazy branch is the only non-edge call site. Deviation from spec: the shared handle is Arc<dyn GitHubClient> rather than &dyn — the same client feeds both direct calls and the boxed GitHubAdapter, so shared ownership is required. FixtureClient stays in client.rs; ORBIT_GITHUB_FIXTURE unchanged. No user-visible change; docs not updated (internal refactor only).
<!-- /orbit:comment -->
