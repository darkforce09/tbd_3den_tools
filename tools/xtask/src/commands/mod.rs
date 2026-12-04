//! CLI subcommand routing for `cargo xtask`.

pub(crate) mod check_runner;

pub(crate) use check_runner::run_cli;
