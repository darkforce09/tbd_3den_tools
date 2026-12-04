# `xtask`

- **Role:** `repo-tool` (zero-dependency `std`-only workspace verifier)
- **Owns:** `cargo xtask check <laws|fmt|clippy|test|all>` enforcing Rust crate anatomy, tier/dependency firewalls, README hygiene, strict branch-vs-leaf layout, file length caps (`<= 500` prod / `<= 1,000` test), centralized `env_config`, test reachability, SQF addon role layout (`<= 250` lines), SQF role/state/DAG firewalls, and SQF <-> Rust RPC contract parity.
- **Depends on:** Rust `std` only.
- **Forbidden:** Any workspace or third-party dependencies.
