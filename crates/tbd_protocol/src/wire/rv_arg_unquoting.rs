//! Helpers for decoding arguments passed by Arma 3's `RVExtensionArgs` C ABI.

use std::borrow::Cow;

/// Unwraps a single argument element passed by Arma 3's `RVExtensionArgs`.
///
/// When SQF invokes `"ext" callExtension [method, [arg0, arg1, ...]]`, the
/// engine formats string elements in `argv` using SQF string literal syntax:
/// wrapped in outer double quotes (`"..."`) with embedded quotes doubled (`""`).
/// Unquoted values (numbers, arrays, booleans, or raw test inputs) are returned
/// unchanged without allocation.
pub fn unquote_rv_arg(raw: &str) -> Cow<'_, str> {
    let bytes = raw.as_bytes();
    if bytes.len() >= 2 && bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"' {
        let inner = &raw[1..raw.len() - 1];
        if inner.contains("\"\"") {
            Cow::Owned(inner.replace("\"\"", "\""))
        } else {
            Cow::Borrowed(inner)
        }
    } else {
        Cow::Borrowed(raw)
    }
}
