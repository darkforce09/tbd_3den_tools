//! Standalone `stdio` Model Context Protocol (MCP) JSON-RPC 2.0 server and
//! zero-Python CLI client (`tbd_mcp` / `tbd_mcp.exe`) connecting any AI agent
//! to `tbd_3den_tools_x64.dll` over `127.0.0.1:19833`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod cli;
mod client;
mod error;
mod stdio;

#[cfg(test)]
mod tests;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cfg = match cli::parse_cli_args(&args) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(2);
        }
    };

    if let Err(code) = cli::run_subcommand(cfg) {
        std::process::exit(code);
    }
}
