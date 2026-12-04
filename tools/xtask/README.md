# `xtask`

- **Role:** `repo-tool` (zero-dependency `std`-only workspace verifier)
- **Owns:** `cargo xtask check <laws|fmt|clippy|test|all>` enforcing crate anatomy, tier/dependency firewalls, README hygiene, strict branch-vs-leaf layout, file length caps (`<= 500` prod / `<= 1,000` test), centralized `env_config`, and test reachability.
- **Depends on:** Rust `std` only.
- **Forbidden:** Any workspace or third-party dependencies.
