//! Dispatches `cargo xtask check <laws|fmt|clippy|test|all>`.

use crate::checks;
use crate::workspace_paths::repo_root;
use std::path::Path;
use std::process::Command;

pub(crate) fn run_cli(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("check") => run_check(args.get(1).map(String::as_str)),
        Some("-h") | Some("--help") | Some("help") | None => {
            println!(
                "Usage: cargo xtask check <laws|fmt|clippy|test|all>\n\n\
                 Commands:\n  \
                   check laws    Verify crate anatomy, dependency firewalls, layout, length caps, env config, docs, tests, SQF addon laws, SQF RPC contract\n  \
                   check fmt     Run cargo fmt --all --check\n  \
                   check clippy  Run cargo clippy --workspace --all-targets --locked -- -D warnings\n  \
                   check test    Run cargo test --workspace --locked\n  \
                   check all     Run laws, fmt, clippy, and test sequentially"
            );
            Ok(())
        }
        Some(other) => Err(format!("unknown xtask command '{other}' (run --help)")),
    }
}

fn run_check(target: Option<&str>) -> Result<(), String> {
    let root = repo_root()?;
    match target {
        Some("laws") => checks::run_all_laws(&root),
        Some("fmt") => run_cargo(&root, &["fmt", "--all", "--check"]),
        Some("clippy") => run_cargo(
            &root,
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--locked",
                "--",
                "-D",
                "warnings",
            ],
        ),
        Some("test") => run_cargo(&root, &["test", "--workspace", "--locked"]),
        Some("all") | None => {
            checks::run_all_laws(&root)?;
            run_cargo(&root, &["fmt", "--all", "--check"])?;
            run_cargo(
                &root,
                &[
                    "clippy",
                    "--workspace",
                    "--all-targets",
                    "--locked",
                    "--",
                    "-D",
                    "warnings",
                ],
            )?;
            run_cargo(&root, &["test", "--workspace", "--locked"])?;
            Ok(())
        }
        Some(other) => Err(format!("unknown check target '{other}'")),
    }
}

fn run_cargo(root: &Path, args: &[&str]) -> Result<(), String> {
    let status = Command::new("cargo")
        .args(args)
        .current_dir(root)
        .status()
        .map_err(|e| format!("failed to launch cargo {}: {e}", args.join(" ")))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "cargo {} failed with status {status}",
            args.join(" ")
        ))
    }
}
