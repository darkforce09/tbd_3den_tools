//! Computer-wide local agent log scanners, ACP remote session aggregation,
//! unified newest-first session index, and on-demand transcript reader.

pub mod acp_remote_sessions;
pub mod claude_code_scanner;
pub mod codex_scanner;
pub mod gemini_cli_scanner;
pub mod scanner_registry;
pub mod session_index;
pub mod transcript_reader;

pub use scanner_registry::scan_all_local_sessions;
pub use session_index::{merge_and_filter_sessions, query_sessions};
pub use transcript_reader::read_session_transcript;
