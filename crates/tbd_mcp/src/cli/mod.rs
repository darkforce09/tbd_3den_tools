//! CLI argument parsing, centralized environment lookup, and subcommand execution.

pub(crate) mod cli_args;
pub(crate) mod env_config;
pub(crate) mod subcommand_runner;

pub(crate) use cli_args::parse_cli_args;
pub(crate) use subcommand_runner::run_subcommand;
