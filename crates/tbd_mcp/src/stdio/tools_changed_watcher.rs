//! Background long-poll of the bridge's external tool registry that writes MCP
//! `notifications/tools/list_changed` frames to the shared stdio writer.

use crate::client::wait_external_tools_changed;
use crate::stdio::stdio_framing::{FramingMode, write_stdio_frame};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Long-poll window per bridge request.
const WAIT_MS: u64 = 20_000;
/// Retry delay while the bridge is unreachable.
const RETRY_DELAY: Duration = Duration::from_secs(3);

/// Writer and framing shared between the request loop and the watcher.
pub(crate) struct SharedOutput<W: Write> {
    /// Destination for every outbound frame.
    pub(crate) writer: W,
    /// Framing of the client's first message; notifications wait until it is known.
    pub(crate) framing: Option<FramingMode>,
}

/// Spawns the watcher; it exits once `stop` is set.
pub(crate) fn spawn_tools_changed_watcher<W: Write + Send + 'static>(
    port: u16,
    output: Arc<Mutex<SharedOutput<W>>>,
    stop: Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        // `None` = bridge unreachable; any change after the first observation is announced,
        // including the bridge appearing or disappearing (its tools come and go with it).
        let mut observed: Option<Option<u64>> = None;
        while !stop.load(Ordering::Relaxed) {
            let since = observed.flatten().unwrap_or(u64::MAX);
            let current = wait_external_tools_changed(port, since, WAIT_MS)
                .ok()
                .map(|r| r.revision);
            if current.is_none() {
                std::thread::sleep(RETRY_DELAY);
            }
            if observed.is_some_and(|prev| prev != current) {
                notify(&output);
            }
            observed = Some(current);
        }
    });
}

fn notify<W: Write>(output: &Mutex<SharedOutput<W>>) {
    let mut out = output.lock().unwrap_or_else(|e| e.into_inner());
    let Some(framing) = out.framing else {
        return;
    };
    let frame = r#"{"jsonrpc":"2.0","method":"notifications/tools/list_changed"}"#;
    let _ = write_stdio_frame(&mut out.writer, framing, frame);
}
