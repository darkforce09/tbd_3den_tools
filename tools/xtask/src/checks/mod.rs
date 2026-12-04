//! Architectural law verification suite invoked by `cargo xtask check laws`.

pub(crate) mod cargo_manifest_parser;
pub(crate) mod central_env_config;
pub(crate) mod crate_anatomy;
pub(crate) mod crate_readme_and_docs;
pub(crate) mod crate_tiers_and_firewalls;
pub(crate) mod file_length_limits;
pub(crate) mod module_layout_rules;
pub(crate) mod test_reachability;

use cargo_manifest_parser::load_workspace_manifests;
use std::path::Path;

/// Runs all architectural law checkers and aggregates every violation before returning.
pub(crate) fn run_all_laws(root: &Path) -> Result<(), String> {
    let manifests = load_workspace_manifests(root)?;
    let mut errors = Vec::new();

    crate_anatomy::check(root, &manifests, &mut errors);
    crate_tiers_and_firewalls::check(&manifests, &mut errors);
    crate_readme_and_docs::check(root, &manifests, &mut errors);
    module_layout_rules::check(root, &manifests, &mut errors);
    file_length_limits::check(root, &manifests, &mut errors);
    central_env_config::check(root, &manifests, &mut errors);
    test_reachability::check(root, &manifests, &mut errors);

    if errors.is_empty() {
        println!(
            "xtask check laws: OK ({} workspace members verified across 7 law suites)",
            manifests.len()
        );
        Ok(())
    } else {
        let mut msg = format!("xtask check laws found {} violation(s):\n", errors.len());
        for err in &errors {
            msg.push_str("  - ");
            msg.push_str(err);
            msg.push('\n');
        }
        Err(msg)
    }
}
