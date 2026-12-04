//! Dual newline-delimited JSON and LSP `Content-Length` stdio frame reader/writer.

use std::io::{self, BufRead, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FramingMode {
    NewlineJson,
    ContentLength,
}

/// Reads the next framed JSON-RPC message from `reader`, returning `Ok(None)` at EOF.
pub(crate) fn read_next_stdio_frame<R: BufRead>(
    reader: &mut R,
) -> io::Result<Option<(FramingMode, Vec<u8>)>> {
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(rest) = trimmed
            .strip_prefix("Content-Length:")
            .or_else(|| trimmed.strip_prefix("content-length:"))
        {
            let content_len: usize = rest.trim().parse().map_err(|e| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid Content-Length: {e}"),
                )
            })?;
            loop {
                let mut hline = String::new();
                let hn = reader.read_line(&mut hline)?;
                if hn == 0 || hline.trim().is_empty() {
                    break;
                }
            }
            let mut body = vec![0_u8; content_len];
            reader.read_exact(&mut body)?;
            return Ok(Some((FramingMode::ContentLength, body)));
        }

        return Ok(Some((
            FramingMode::NewlineJson,
            trimmed.as_bytes().to_vec(),
        )));
    }
}

/// Writes a serialized JSON payload using the matching `frame_mode`.
pub(crate) fn write_stdio_frame<W: Write>(
    writer: &mut W,
    frame_mode: FramingMode,
    serialized: &str,
) -> io::Result<()> {
    match frame_mode {
        FramingMode::NewlineJson => {
            writer.write_all(serialized.as_bytes())?;
            writer.write_all(b"\n")?;
        }
        FramingMode::ContentLength => {
            let hdr = format!("Content-Length: {}\r\n\r\n", serialized.len());
            writer.write_all(hdr.as_bytes())?;
            writer.write_all(serialized.as_bytes())?;
        }
    }
    writer.flush()
}
