//! Thin Arma 3 `callExtension` C ABI shim (`tbd_3den_tools_x64.dll`).
//!
//! Exports `RVExtensionVersion`, `RVExtensionRegisterCallback`, `RVExtension`,
//! and `RVExtensionArgs`, guarding all pointer boundaries and catching any
//! unexpected Rust panics so the host Arma 3 process can never abort.

#![allow(non_snake_case)]
#![deny(missing_docs)]

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::{Arc, OnceLock};
use tbd_core::{EngineCallbackSink, Runtime};
use tbd_protocol::{truncate_utf8_prefix, ErrorCode, ResponseEnvelope};

/// Function pointer signature passed by Arma 3 to [`RVExtensionRegisterCallback`].
pub type RvCallbackProc = unsafe extern "C" fn(
    name: *const c_char,
    function: *const c_char,
    data: *const c_char,
) -> c_int;

struct CCallbackSink {
    proc: RvCallbackProc,
}

impl EngineCallbackSink for CCallbackSink {
    fn emit(&self, name: &str, function: &str, data: &str) -> Result<i32, String> {
        let c_name = CString::new(name).map_err(|e| format!("invalid callback name: {e}"))?;
        let c_func =
            CString::new(function).map_err(|e| format!("invalid callback function: {e}"))?;
        let c_data = CString::new(data).map_err(|e| format!("invalid callback data: {e}"))?;
        // SAFETY: `self.proc` was supplied by the Arma 3 engine in `RVExtensionRegisterCallback`
        // and all three pointers reference valid NUL-terminated `CString` buffers outliving the call.
        let rc = unsafe { (self.proc)(c_name.as_ptr(), c_func.as_ptr(), c_data.as_ptr()) };
        Ok(rc)
    }
}

fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Arc<Runtime>> = OnceLock::new();
    RUNTIME.get_or_init(|| Runtime::new_arc(tbd_core::DbConfig::default()))
}

/// Writes `text` as a NUL-terminated UTF-8 string into `output` without overflowing
/// `output_size` or splitting a multi-byte UTF-8 character.
unsafe fn write_c_output(output: *mut c_char, output_size: c_int, text: &str) {
    if output.is_null() || output_size <= 0 {
        return;
    }
    let capacity = output_size as usize;
    if capacity == 1 {
        *output = 0;
        return;
    }
    let prefix = truncate_utf8_prefix(text, capacity - 1);
    let bytes = prefix.as_bytes();
    ptr::copy_nonoverlapping(bytes.as_ptr(), output.cast::<u8>(), bytes.len());
    *output.add(bytes.len()) = 0;
}

fn panic_fallback_json() -> String {
    let env = ResponseEnvelope::err(
        ErrorCode::InternalError,
        "internal extension panic caught at FFI boundary",
        None,
    );
    serde_json::to_string(&env).unwrap_or_else(|_| {
        r#"{"protocol_version":1,"ok":false,"status":"error","error":{"code":"internal_error","message":"internal panic"}}"#.to_string()
    })
}

/// Writes the extension semantic version into Arma 3's version buffer on DLL load.
///
/// # Safety
/// `output` must be either null or point to a writable allocation of at least
/// `output_size` bytes when `output_size > 0`.
#[no_mangle]
pub unsafe extern "C" fn RVExtensionVersion(output: *mut c_char, output_size: c_int) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        write_c_output(output, output_size, runtime().version());
    }));
}

/// Registers the engine's asynchronous `ExtensionCallback` function pointer.
///
/// # Safety
/// `callback` must be a valid function pointer provided by the Arma 3 engine
/// that remains valid for the lifetime of the loaded DLL.
#[no_mangle]
pub unsafe extern "C" fn RVExtensionRegisterCallback(callback: Option<RvCallbackProc>) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(proc) = callback {
            runtime()
                .callbacks()
                .register(Arc::new(CCallbackSink { proc }));
        }
    }));
}

/// Handles single-string `"tbd_3den_tools" callExtension "..."` invocations.
///
/// # Safety
/// `output` must be null or writable for `output_size` bytes (`output_size > 0`),
/// and `function` must be null or point to a valid NUL-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn RVExtension(
    output: *mut c_char,
    output_size: c_int,
    function: *const c_char,
) {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        if function.is_null() {
            return ResponseEnvelope::err(ErrorCode::EmptyCommand, "null function pointer", None);
        }
        let input = CStr::from_ptr(function).to_string_lossy();
        let max_bytes = usize::try_from(output_size).unwrap_or(0);
        let dispatched = runtime().dispatch_single(&input, max_bytes);
        write_c_output(output, output_size, &dispatched.output);
        ResponseEnvelope::ok(serde_json::Value::Null, None)
    }));

    match outcome {
        Ok(err_env) if !err_env.ok => {
            if let Ok(s) = serde_json::to_string(&err_env) {
                write_c_output(output, output_size, &s);
            }
        }
        Ok(_) => {}
        Err(_) => {
            let fallback = panic_fallback_json();
            write_c_output(output, output_size, &fallback);
        }
    }
}

/// Handles structured `"tbd_3den_tools" callExtension [method, [args...]]` invocations.
///
/// # Safety
/// `output` must be null or writable for `output_size` bytes (`output_size > 0`),
/// `function` must be null or a valid NUL-terminated C string, and when `argc > 0`
/// `argv` must point to `argc` valid NUL-terminated C string pointers.
#[no_mangle]
pub unsafe extern "C" fn RVExtensionArgs(
    output: *mut c_char,
    output_size: c_int,
    function: *const c_char,
    argv: *const *const c_char,
    argc: c_int,
) -> c_int {
    let outcome = catch_unwind(AssertUnwindSafe(|| -> c_int {
        if function.is_null() {
            let env = ResponseEnvelope::err(ErrorCode::EmptyCommand, "null function pointer", None);
            if let Ok(s) = serde_json::to_string(&env) {
                write_c_output(output, output_size, &s);
            }
            return 1;
        }

        let method = CStr::from_ptr(function).to_string_lossy();
        let mut owned_args = Vec::new();
        if !argv.is_null() && argc > 0 {
            let count = argc as usize;
            owned_args.reserve(count);
            for i in 0..count {
                let ptr = *argv.add(i);
                if ptr.is_null() {
                    owned_args.push(String::new());
                } else {
                    owned_args.push(CStr::from_ptr(ptr).to_string_lossy().into_owned());
                }
            }
        }
        let borrowed: Vec<&str> = owned_args.iter().map(String::as_str).collect();
        let max_bytes = usize::try_from(output_size).unwrap_or(0);
        let dispatched = runtime().dispatch_args(&method, &borrowed, max_bytes);
        write_c_output(output, output_size, &dispatched.output);
        dispatched.return_code
    }));

    match outcome {
        Ok(code) => code,
        Err(_) => {
            let fallback = panic_fallback_json();
            write_c_output(output, output_size, &fallback);
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_c_output_handles_zero_tiny_and_utf8_buffers() {
        let mut buf = [b'X' as c_char; 8];
        unsafe {
            write_c_output(ptr::null_mut(), 8, "abc");
            write_c_output(buf.as_mut_ptr(), 0, "abc");
            assert_eq!(buf[0], b'X' as c_char);

            write_c_output(buf.as_mut_ptr(), 1, "abc");
            assert_eq!(buf[0], 0);

            // "ab🎯" is 6 bytes + 1 NUL = 7 bytes; buffer of 6 must snap before '🎯' -> "ab\0"
            write_c_output(buf.as_mut_ptr(), 6, "ab🎯cd");
            let written = CStr::from_ptr(buf.as_ptr()).to_str().unwrap();
            assert_eq!(written, "ab");
        }
    }

    #[test]
    fn rv_extension_version_and_callback_registration_work() {
        static mut CAPTURED_RC: c_int = 0;
        unsafe extern "C" fn mock_cb(
            _name: *const c_char,
            _func: *const c_char,
            _data: *const c_char,
        ) -> c_int {
            CAPTURED_RC = 42;
            42
        }

        let mut buf = [0 as c_char; 64];
        unsafe {
            RVExtensionVersion(buf.as_mut_ptr(), buf.len() as c_int);
            let ver = CStr::from_ptr(buf.as_ptr()).to_str().unwrap();
            assert_eq!(ver, env!("CARGO_PKG_VERSION"));

            RVExtensionRegisterCallback(Some(mock_cb));
            assert!(runtime().callbacks().is_registered());
            let rc = runtime()
                .callbacks()
                .send_event("test.event", serde_json::json!({"ok": true}), None)
                .unwrap();
            assert_eq!(rc, 42);
        }
    }
}
