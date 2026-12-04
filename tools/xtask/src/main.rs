//! Zero-dependency workspace verifier (`cargo xtask check <laws|fmt|clippy|test|all>`).

#![forbid(unsafe_code)]

mod checks;
mod commands;
mod workspace_paths;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(err) = commands::run_cli(&args) {
        eprintln!("xtask error: {err}");
        std::process::exit(1);
    }
}
