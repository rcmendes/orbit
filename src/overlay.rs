//! Orbit overlay skills: skills shipped beside the stock mattpocock skills.
//! An overlay says "follow the stock skill, except these steps"; it never
//! edits the stock skill. See `overlays/README.md` for the layout.

/// One overlay skill. The source lives at `overlays/<stock>/SKILL.md` and is
/// installed as `orbit-<stock>`.
pub struct Overlay {
    pub stock: &'static str,
    /// Full `SKILL.md`, including the managed marker block.
    pub body: &'static str,
}

impl Overlay {
    pub fn name(&self) -> String {
        format!("orbit-{}", self.stock)
    }

    /// Install path, relative to the project root or the user's home.
    pub fn path(&self) -> String {
        format!(".agents/skills/{}/SKILL.md", self.name())
    }
}

/// Every shipped overlay. A new overlay is one folder plus one line here.
pub const ALL: &[Overlay] = &[
    Overlay {
        stock: "implement-spec",
        body: include_str!("../overlays/implement-spec/SKILL.md"),
    },
    Overlay {
        stock: "to-tickets",
        body: include_str!("../overlays/to-tickets/SKILL.md"),
    },
    Overlay {
        stock: "artifact-links",
        body: include_str!("../overlays/artifact-links/SKILL.md"),
    },
    Overlay {
        stock: "status-retro",
        body: include_str!("../overlays/status-retro/SKILL.md"),
    },
    Overlay {
        stock: "triage",
        body: include_str!("../overlays/triage/SKILL.md"),
    },
];

/// A spec with at most this many tickets, in one repository, stays on the stock skill.
pub const SMALL_SPEC_MAX_TICKETS: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Stock,
    Overlay,
}

/// The routing rule: single-repository small specs use the stock skill.
pub fn route(repositories: usize, tickets: usize) -> Route {
    if repositories <= 1 && tickets <= SMALL_SPEC_MAX_TICKETS {
        Route::Stock
    } else {
        Route::Overlay
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_single_repo_specs_use_the_stock_skill() {
        assert_eq!(route(1, 1), Route::Stock);
        assert_eq!(route(1, 5), Route::Stock);
    }

    #[test]
    fn multi_repo_or_large_specs_use_the_overlay() {
        assert_eq!(route(2, 1), Route::Overlay);
        assert_eq!(route(1, 6), Route::Overlay);
    }

    #[test]
    fn shipped_overlays_are_named_and_managed() {
        for overlay in ALL {
            assert!(overlay.body.contains(crate::setup::BEGIN_MARKER));
            assert!(overlay.body.contains(&format!("name: {}", overlay.name())));
        }
    }

    #[test]
    fn implement_spec_overlay_has_multi_repo_section_without_kinetic() {
        let body = ALL
            .iter()
            .find(|o| o.stock == "implement-spec")
            .unwrap()
            .body;
        assert!(body.contains("## Multi-repo specs"));
        for needle in [
            "per-repo integration branch",
            "cross-link",
            "code-review",
            "orbit repo list",
            "git worktree remove",
        ] {
            assert!(body.contains(needle), "missing {needle}");
        }
        assert!(!body.to_lowercase().contains("kinetic"));
    }

    #[test]
    fn no_shipped_overlay_mentions_kinetic() {
        for overlay in ALL {
            assert!(
                !overlay.body.to_lowercase().contains("kinetic"),
                "{} mentions kinetic",
                overlay.stock
            );
        }
    }

    #[test]
    fn to_tickets_overlay_publishes_one_dry_run_checked_batch() {
        let body = ALL.iter().find(|o| o.stock == "to-tickets").unwrap().body;
        for needle in [
            "--dry-run",
            "\"depend\"",
            "repository",
            "ready-for-agent",
            "key:",
        ] {
            assert!(body.contains(needle), "missing {needle}");
        }
    }

    #[test]
    fn artifact_links_overlay_records_links_and_delivery_property() {
        let body = ALL
            .iter()
            .find(|o| o.stock == "artifact-links")
            .unwrap()
            .body;
        for needle in [
            "--type adr",
            "--type research",
            "--type prototype",
            "orbit property set",
            "pr_url",
            "branch",
        ] {
            assert!(body.contains(needle), "missing {needle}");
        }
    }

    #[test]
    fn status_retro_overlay_reads_digest_changes_and_history() {
        let body = ALL.iter().find(|o| o.stock == "status-retro").unwrap().body;
        for needle in ["orbit digest", "orbit changes", "orbit history", "--since"] {
            assert!(body.contains(needle), "missing {needle}");
        }
    }

    #[test]
    fn triage_overlay_swaps_only_write_steps_and_states_the_boundary() {
        let body = ALL.iter().find(|o| o.stock == "triage").unwrap().body;
        for needle in [
            "triage_context",
            "triage_review",
            "triage_apply",
            "orbit triage",
            "metadata",
            "agent brief",
            ".out-of-scope",
            "approve",
        ] {
            assert!(body.contains(needle), "missing {needle}");
        }
    }
}
