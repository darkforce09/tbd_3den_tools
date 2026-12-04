//! System handling `chunk.fetch` retrieval of staged UTF-8 response chunks.

use crate::dispatch::rv_extension_framing::{
    DispatchOutcome, error_outcome, parse_chunk_fetch_args,
};
use crate::resources::WorldResources;

/// Fetches the requested chunk slice from [`WorldResources::chunks`].
pub fn handle_chunk_fetch(resources: &WorldResources, raw_args: &[&str]) -> DispatchOutcome {
    let parsed_req = parse_chunk_fetch_args(raw_args);
    match parsed_req.and_then(|req| resources.chunks.fetch(&req.transfer_id, req.index)) {
        Ok(raw_chunk) => DispatchOutcome {
            output: raw_chunk,
            return_code: 0,
        },
        Err(err) => error_outcome(err.code, err.message, None),
    }
}
