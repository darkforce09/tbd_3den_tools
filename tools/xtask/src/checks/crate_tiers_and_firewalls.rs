//! Enforces crate tier DAG dependencies and third-party dependency firewalls
//! (`rusqlite` -> `storage` only, `agent-client-protocol`/`tokio`/`async-channel` -> `agents` only,
//! zero direct `anyhow` anywhere).

use crate::checks::cargo_manifest_parser::CrateManifest;
use std::collections::HashMap;

pub(crate) fn check(manifests: &[CrateManifest], errors: &mut Vec<String>) {
    let role_by_pkg: HashMap<&str, &str> = manifests
        .iter()
        .filter_map(|m| m.role.as_deref().map(|r| (m.package_name.as_str(), r)))
        .collect();

    for m in manifests {
        let Some(role) = m.role.as_deref() else {
            continue;
        };

        for dep in &m.deps {
            if dep == "anyhow" {
                errors.push(format!(
                    "{}: direct dependency on 'anyhow' is forbidden (use thiserror)",
                    m.rel_dir
                ));
            }
            if dep == "rusqlite" && role != "storage" {
                errors.push(format!(
                    "{}: only role = \"storage\" may depend on 'rusqlite'",
                    m.rel_dir
                ));
            }
            if matches!(
                dep.as_str(),
                "agent-client-protocol" | "tokio" | "async-channel"
            ) && role != "agents"
            {
                errors.push(format!(
                    "{}: only role = \"agents\" may depend on '{dep}'",
                    m.rel_dir
                ));
            }
            if role == "repo-tool" {
                errors.push(format!(
                    "{}: role = \"repo-tool\" must have zero dependencies (found '{dep}')",
                    m.rel_dir
                ));
            }

            if let Some(&dep_role) = role_by_pkg.get(dep.as_str())
                && !allowed_workspace_edge(role, dep_role)
            {
                errors.push(format!(
                    "{} (role = \"{role}\") may not depend on workspace crate '{dep}' (role = \"{dep_role}\")",
                    m.rel_dir
                ));
            }
        }
    }
}

fn allowed_workspace_edge(from_role: &str, to_role: &str) -> bool {
    match from_role {
        "contract" => false,
        "storage" => to_role == "contract",
        "domain" => matches!(to_role, "contract" | "domain"),
        "agents" => matches!(to_role, "contract" | "storage"),
        "runtime" => matches!(to_role, "contract" | "storage" | "domain" | "agents"),
        "ffi" => matches!(to_role, "contract" | "runtime"),
        "cli" => to_role == "contract",
        "repo-tool" => false,
        _ => false,
    }
}
