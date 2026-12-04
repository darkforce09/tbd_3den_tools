//! Thin Arma 3 `callExtension` C ABI shim (`tbd_3den_tools_x64.dll`).
//!
//! Exports `RVExtensionVersion`, `RVExtensionRegisterCallback`, `RVExtension`,
//! and `RVExtensionArgs`, guarding all pointer boundaries and catching any
//! unexpected Rust panics so the host Arma 3 process can never abort.

#![allow(non_snake_case)]
#![deny(missing_docs)]

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::sync::{Arc, OnceLock};
use tbd_protocol::{ErrorCode, ResponseEnvelope, truncate_utf8_prefix};
use tbd_runtime::{DbConfig, EngineCallbackSink, Runtime};

mod win32_window_input;

#[cfg(test)]
mod tests;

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

pub(crate) fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        let rt = Runtime::new(DbConfig::default());
        rt.resources()
            .window_input
            .register(Arc::new(win32_window_input::Win32WindowInputSink));
        rt
    })
}

/// Writes `text` as a NUL-terminated UTF-8 string into `output` without overflowing
/// `output_size` or splitting a multi-byte UTF-8 character.
pub(crate) unsafe fn write_c_output(output: *mut c_char, output_size: c_int, text: &str) {
    if output.is_null() || output_size <= 0 {
        return;
    }
    let capacity = output_size as usize;
    if capacity == 1 {
        // SAFETY: Caller guarantees `output` is writable for at least `output_size` bytes.
        unsafe { *output = 0 };
        return;
    }
    let prefix = truncate_utf8_prefix(text, capacity - 1);
    let bytes = prefix.as_bytes();
    // SAFETY: `bytes.len() < capacity` so the copy and trailing NUL stay within `output_size`.
    unsafe {
        ptr::copy_nonoverlapping(bytes.as_ptr(), output.cast::<u8>(), bytes.len());
        *output.add(bytes.len()) = 0;
    }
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
#[unsafe(no_mangle)]
pub unsafe extern "C" fn RVExtensionVersion(output: *mut c_char, output_size: c_int) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Forwarded from `RVExtensionVersion` safety contract.
        unsafe { write_c_output(output, output_size, runtime().version()) };
    }));
}

/// Registers the engine's asynchronous `ExtensionCallback` function pointer.
///
/// # Safety
/// `callback` must be a valid function pointer provided by the Arma 3 engine
/// that remains valid for the lifetime of the loaded DLL.
#[unsafe(no_mangle)]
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
#[unsafe(no_mangle)]
pub unsafe extern "C" fn RVExtension(
    output: *mut c_char,
    output_size: c_int,
    function: *const c_char,
) {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        if function.is_null() {
            return ResponseEnvelope::err(ErrorCode::EmptyCommand, "null function pointer", None);
        }
        // SAFETY: Caller guarantees `function` is a valid NUL-terminated C string.
        let input = unsafe { CStr::from_ptr(function) }.to_string_lossy();
        let max_bytes = usize::try_from(output_size).unwrap_or(0);
        let dispatched = runtime().dispatch_single(&input, max_bytes);
        // SAFETY: Forwarded from `RVExtension` safety contract.
        unsafe { write_c_output(output, output_size, &dispatched.output) };
        ResponseEnvelope::ok(serde_json::Value::Null, None)
    }));

    match outcome {
        Ok(err_env) if !err_env.ok => {
            if let Ok(s) = serde_json::to_string(&err_env) {
                // SAFETY: Forwarded from `RVExtension` safety contract.
                unsafe { write_c_output(output, output_size, &s) };
            }
        }
        Ok(_) => {}
        Err(_) => {
            let fallback = panic_fallback_json();
            // SAFETY: Forwarded from `RVExtension` safety contract.
            unsafe { write_c_output(output, output_size, &fallback) };
        }
    }
}

/// Handles structured `"tbd_3den_tools" callExtension [method, [args...]]` invocations.
///
/// # Safety
/// `output` must be null or writable for `output_size` bytes (`output_size > 0`),
/// `function` must be null or a valid NUL-terminated C string, and when `argc > 0`
/// `argv` must point to `argc` valid NUL-terminated C string pointers.
#[unsafe(no_mangle)]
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
                // SAFETY: Forwarded from `RVExtensionArgs` safety contract.
                unsafe { write_c_output(output, output_size, &s) };
            }
            return 1;
        }

        // SAFETY: Caller guarantees `function` is a valid NUL-terminated C string.
        let method = unsafe { CStr::from_ptr(function) }.to_string_lossy();
        let mut owned_args = Vec::new();
        if !argv.is_null() && argc > 0 {
            let count = argc as usize;
            owned_args.reserve(count);
            for i in 0..count {
                // SAFETY: Caller guarantees `argv` has `argc` valid pointers.
                let arg_ptr = unsafe { *argv.add(i) };
                if arg_ptr.is_null() {
                    owned_args.push(String::new());
                } else {
                    // SAFETY: Non-null element of `argv` is a valid NUL-terminated C string.
                    let arg = unsafe { CStr::from_ptr(arg_ptr) }.to_string_lossy();
                    owned_args.push(arg.into_owned());
                }
            }
        }
        let borrowed: Vec<&str> = owned_args.iter().map(String::as_str).collect();
        let max_bytes = usize::try_from(output_size).unwrap_or(0);
        let dispatched = runtime().dispatch_args(&method, &borrowed, max_bytes);
        // SAFETY: Forwarded from `RVExtensionArgs` safety contract.
        unsafe { write_c_output(output, output_size, &dispatched.output) };
        dispatched.return_code
    }));

    match outcome {
        Ok(code) => code,
        Err(_) => {
            let fallback = panic_fallback_json();
            // SAFETY: Forwarded from `RVExtensionArgs` safety contract.
            unsafe { write_c_output(output, output_size, &fallback) };
            1
        }
    }
}
