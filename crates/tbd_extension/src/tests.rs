//! FFI boundary tests for `tbd_extension`.

use super::*;
use std::sync::atomic::{AtomicI32, Ordering};

static CAPTURED_RC: AtomicI32 = AtomicI32::new(0);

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
    unsafe extern "C" fn mock_cb(
        _name: *const c_char,
        _func: *const c_char,
        _data: *const c_char,
    ) -> c_int {
        CAPTURED_RC.store(42, Ordering::SeqCst);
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
        assert_eq!(CAPTURED_RC.load(Ordering::SeqCst), 42);
    }
}
