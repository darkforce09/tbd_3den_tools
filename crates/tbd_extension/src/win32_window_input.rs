//! Windows/Proton `user32.dll` implementation of [`tbd_runtime::WindowInputSink`].
//!
//! Focuses the hosting Arma 3 process's own visible top-level `HWND` and injects
//! keyboard/mouse input via `SendInput` (with hardware scancodes so Arma 3's
//! DirectInput + UI layers both receive it).

/// Win32 window input sink targeting the current process's Arma 3 window.
pub(crate) struct Win32WindowInputSink;

#[cfg(windows)]
mod imp {
    use super::Win32WindowInputSink;
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::time::Duration;
    use tbd_runtime::WindowInputSink;

    type Hwnd = *mut c_void;
    type Bool = i32;
    type Dword = u32;
    type Uint = u32;
    type Word = u16;
    type Long = i32;
    type Lparam = isize;

    const INPUT_MOUSE: Dword = 0;
    const INPUT_KEYBOARD: Dword = 1;
    const KEYEVENTF_KEYUP: Dword = 0x0002;
    const KEYEVENTF_SCANCODE: Dword = 0x0008;
    const MOUSEEVENTF_MOVE: Dword = 0x0001;
    const MOUSEEVENTF_LEFTDOWN: Dword = 0x0002;
    const MOUSEEVENTF_LEFTUP: Dword = 0x0004;
    const MOUSEEVENTF_ABSOLUTE: Dword = 0x8000;
    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;
    const MAPVK_VK_TO_VSC: Uint = 0;
    const PW_RENDERFULLCONTENT: Uint = 0x0000_0002;
    const SRCCOPY: Dword = 0x00CC_0020;
    const BI_RGB: Dword = 0;
    const DIB_RGB_COLORS: Uint = 0;

    type Hdc = *mut c_void;
    type Hbitmap = *mut c_void;
    type Hgdiobj = *mut c_void;

    #[repr(C)]
    struct BitmapInfoHeader {
        bi_size: Dword,
        bi_width: Long,
        bi_height: Long,
        bi_planes: Word,
        bi_bit_count: Word,
        bi_compression: Dword,
        bi_size_image: Dword,
        bi_x_pels_per_meter: Long,
        bi_y_pels_per_meter: Long,
        bi_clr_used: Dword,
        bi_clr_important: Dword,
    }

    #[repr(C)]
    struct BitmapInfo {
        bmi_header: BitmapInfoHeader,
        bmi_colors: [Dword; 1],
    }

    #[repr(C)]
    struct Rect {
        left: Long,
        top: Long,
        right: Long,
        bottom: Long,
    }

    #[repr(C)]
    struct Point {
        x: Long,
        y: Long,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MouseInput {
        dx: Long,
        dy: Long,
        mouse_data: Dword,
        dw_flags: Dword,
        time: Dword,
        dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct KeybdInput {
        w_vk: Word,
        w_scan: Word,
        dw_flags: Dword,
        time: Dword,
        dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    union InputUnion {
        mi: MouseInput,
        ki: KeybdInput,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Input {
        r#type: Dword,
        u: InputUnion,
    }

    struct FindCtx {
        pid: Dword,
        found: Hwnd,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcessId() -> Dword;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumWindows(
            lp_enum_func: unsafe extern "system" fn(Hwnd, Lparam) -> Bool,
            l_param: Lparam,
        ) -> Bool;
        fn GetWindowThreadProcessId(h_wnd: Hwnd, lpdw_process_id: *mut Dword) -> Dword;
        fn IsWindowVisible(h_wnd: Hwnd) -> Bool;
        fn SetForegroundWindow(h_wnd: Hwnd) -> Bool;
        fn GetClientRect(h_wnd: Hwnd, lp_rect: *mut Rect) -> Bool;
        fn ClientToScreen(h_wnd: Hwnd, lp_point: *mut Point) -> Bool;
        fn GetSystemMetrics(n_index: i32) -> i32;
        fn MapVirtualKeyW(u_code: Uint, u_map_type: Uint) -> Uint;
        fn SendInput(c_inputs: Uint, p_inputs: *const Input, cb_size: i32) -> Uint;
        fn GetDC(h_wnd: Hwnd) -> Hdc;
        fn ReleaseDC(h_wnd: Hwnd, h_dc: Hdc) -> i32;
        fn PrintWindow(h_wnd: Hwnd, hdc_blt: Hdc, n_flags: Uint) -> Bool;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
        fn DeleteDC(hdc: Hdc) -> Bool;
        fn CreateCompatibleBitmap(hdc: Hdc, cx: i32, cy: i32) -> Hbitmap;
        fn SelectObject(hdc: Hdc, h: Hgdiobj) -> Hgdiobj;
        fn DeleteObject(ho: Hgdiobj) -> Bool;
        fn BitBlt(
            hdc: Hdc,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            hdc_src: Hdc,
            x1: i32,
            y1: i32,
            rop: Dword,
        ) -> Bool;
        fn GetDIBits(
            hdc: Hdc,
            hbm: Hbitmap,
            start: Uint,
            c_lines: Uint,
            lpv_bits: *mut c_void,
            lpbmi: *mut BitmapInfo,
            usage: Uint,
        ) -> i32;
    }

    unsafe extern "system" fn enum_proc(hwnd: Hwnd, lparam: Lparam) -> Bool {
        let ctx = unsafe { &mut *(lparam as *mut FindCtx) };
        let mut win_pid: Dword = 0;
        unsafe { GetWindowThreadProcessId(hwnd, &mut win_pid) };
        if win_pid == ctx.pid && unsafe { IsWindowVisible(hwnd) } != 0 {
            let mut rect = Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if unsafe { GetClientRect(hwnd, &mut rect) } != 0
                && (rect.right - rect.left) >= 200
                && (rect.bottom - rect.top) >= 150
            {
                ctx.found = hwnd;
                return 0;
            }
        }
        1
    }

    fn find_process_hwnd() -> Result<Hwnd, String> {
        let mut ctx = FindCtx {
            pid: unsafe { GetCurrentProcessId() },
            found: std::ptr::null_mut(),
        };
        unsafe { EnumWindows(enum_proc, (&mut ctx as *mut FindCtx) as Lparam) };
        if ctx.found.is_null() {
            Err("could not locate visible Arma 3 window for current process".to_string())
        } else {
            Ok(ctx.found)
        }
    }

    fn send_single_input(input: Input) -> Result<(), String> {
        let sent = unsafe { SendInput(1, &input, size_of::<Input>() as i32) };
        if sent == 1 {
            Ok(())
        } else {
            Err("Win32 SendInput returned 0".to_string())
        }
    }

    impl WindowInputSink for Win32WindowInputSink {
        fn send_key(&self, vk: u16) -> Result<(), String> {
            let hwnd = find_process_hwnd()?;
            unsafe { SetForegroundWindow(hwnd) };
            std::thread::sleep(Duration::from_millis(50));

            let scan = (unsafe { MapVirtualKeyW(vk as Uint, MAPVK_VK_TO_VSC) } & 0xFF) as Word;
            let flags_down = if scan != 0 { KEYEVENTF_SCANCODE } else { 0 };
            let flags_up = flags_down | KEYEVENTF_KEYUP;

            send_single_input(Input {
                r#type: INPUT_KEYBOARD,
                u: InputUnion {
                    ki: KeybdInput {
                        w_vk: vk,
                        w_scan: scan,
                        dw_flags: flags_down,
                        time: 0,
                        dw_extra_info: 0,
                    },
                },
            })?;
            std::thread::sleep(Duration::from_millis(40));
            send_single_input(Input {
                r#type: INPUT_KEYBOARD,
                u: InputUnion {
                    ki: KeybdInput {
                        w_vk: vk,
                        w_scan: scan,
                        dw_flags: flags_up,
                        time: 0,
                        dw_extra_info: 0,
                    },
                },
            })
        }

        fn click_client_fraction(
            &self,
            x_frac: f64,
            y_frac: f64,
            double_click: bool,
        ) -> Result<(), String> {
            let hwnd = find_process_hwnd()?;
            unsafe { SetForegroundWindow(hwnd) };
            std::thread::sleep(Duration::from_millis(50));

            let mut rect = Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if unsafe { GetClientRect(hwnd, &mut rect) } == 0 {
                return Err("GetClientRect failed".to_string());
            }
            let mut pt = Point {
                x: (x_frac.clamp(0.0, 1.0) * (rect.right - rect.left).max(1) as f64).round()
                    as Long,
                y: (y_frac.clamp(0.0, 1.0) * (rect.bottom - rect.top).max(1) as f64).round()
                    as Long,
            };
            if unsafe { ClientToScreen(hwnd, &mut pt) } == 0 {
                return Err("ClientToScreen failed".to_string());
            }

            let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(1) as f64;
            let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(1) as f64;
            let abs_x = ((pt.x as f64) * 65535.0 / screen_w).round() as Long;
            let abs_y = ((pt.y as f64) * 65535.0 / screen_h).round() as Long;

            let clicks = if double_click { 2 } else { 1 };
            for _ in 0..clicks {
                send_single_input(Input {
                    r#type: INPUT_MOUSE,
                    u: InputUnion {
                        mi: MouseInput {
                            dx: abs_x,
                            dy: abs_y,
                            mouse_data: 0,
                            dw_flags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
                            time: 0,
                            dw_extra_info: 0,
                        },
                    },
                })?;
                std::thread::sleep(Duration::from_millis(20));
                send_single_input(Input {
                    r#type: INPUT_MOUSE,
                    u: InputUnion {
                        mi: MouseInput {
                            dx: abs_x,
                            dy: abs_y,
                            mouse_data: 0,
                            dw_flags: MOUSEEVENTF_LEFTDOWN | MOUSEEVENTF_ABSOLUTE,
                            time: 0,
                            dw_extra_info: 0,
                        },
                    },
                })?;
                std::thread::sleep(Duration::from_millis(25));
                send_single_input(Input {
                    r#type: INPUT_MOUSE,
                    u: InputUnion {
                        mi: MouseInput {
                            dx: abs_x,
                            dy: abs_y,
                            mouse_data: 0,
                            dw_flags: MOUSEEVENTF_LEFTUP | MOUSEEVENTF_ABSOLUTE,
                            time: 0,
                            dw_extra_info: 0,
                        },
                    },
                })?;
                std::thread::sleep(Duration::from_millis(35));
            }
            Ok(())
        }

        fn capture_rgba(&self) -> Result<(u32, u32, Vec<u8>), String> {
            let hwnd = find_process_hwnd()?;
            let mut rect = Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if unsafe { GetClientRect(hwnd, &mut rect) } == 0 {
                return Err("GetClientRect failed".to_string());
            }
            let w = (rect.right - rect.left).max(0) as u32;
            let h = (rect.bottom - rect.top).max(0) as u32;
            if w == 0 || h == 0 {
                return Err("Arma 3 client window has zero size".to_string());
            }

            let win_dc = unsafe { GetDC(hwnd) };
            if win_dc.is_null() {
                return Err("GetDC(hwnd) returned null".to_string());
            }
            let mem_dc = unsafe { CreateCompatibleDC(win_dc) };
            if mem_dc.is_null() {
                unsafe { ReleaseDC(hwnd, win_dc) };
                return Err("CreateCompatibleDC returned null".to_string());
            }
            let bmp = unsafe { CreateCompatibleBitmap(win_dc, w as i32, h as i32) };
            if bmp.is_null() {
                unsafe {
                    DeleteDC(mem_dc);
                    ReleaseDC(hwnd, win_dc);
                }
                return Err("CreateCompatibleBitmap returned null".to_string());
            }
            let prev = unsafe { SelectObject(mem_dc, bmp) };

            let printed = unsafe { PrintWindow(hwnd, mem_dc, PW_RENDERFULLCONTENT) } != 0;
            if !printed {
                unsafe { BitBlt(mem_dc, 0, 0, w as i32, h as i32, win_dc, 0, 0, SRCCOPY) };
            }

            let mut bmi = BitmapInfo {
                bmi_header: BitmapInfoHeader {
                    bi_size: size_of::<BitmapInfoHeader>() as Dword,
                    bi_width: w as Long,
                    bi_height: -(h as Long), // top-down scanlines
                    bi_planes: 1,
                    bi_bit_count: 32,
                    bi_compression: BI_RGB,
                    bi_size_image: 0,
                    bi_x_pels_per_meter: 0,
                    bi_y_pels_per_meter: 0,
                    bi_clr_used: 0,
                    bi_clr_important: 0,
                },
                bmi_colors: [0],
            };
            let mut buf = vec![0_u8; (w as usize) * (h as usize) * 4];
            let lines = unsafe {
                GetDIBits(
                    mem_dc,
                    bmp,
                    0,
                    h,
                    buf.as_mut_ptr().cast::<c_void>(),
                    &mut bmi,
                    DIB_RGB_COLORS,
                )
            };

            // If PrintWindow produced all zeros, retry with BitBlt from the live client DC.
            if printed && buf.iter().all(|&b| b == 0) {
                unsafe { BitBlt(mem_dc, 0, 0, w as i32, h as i32, win_dc, 0, 0, SRCCOPY) };
                let _ = unsafe {
                    GetDIBits(
                        mem_dc,
                        bmp,
                        0,
                        h,
                        buf.as_mut_ptr().cast::<c_void>(),
                        &mut bmi,
                        DIB_RGB_COLORS,
                    )
                };
            }

            unsafe {
                SelectObject(mem_dc, prev);
                DeleteObject(bmp);
                DeleteDC(mem_dc);
                ReleaseDC(hwnd, win_dc);
            }

            if lines <= 0 {
                return Err("GetDIBits failed to read window pixels".to_string());
            }
            // Swizzle BGRA -> RGBA with opaque alpha.
            for px in buf.chunks_exact_mut(4) {
                px.swap(0, 2);
                px[3] = 255;
            }
            Ok((w, h, buf))
        }
    }
}

#[cfg(not(windows))]
impl tbd_runtime::WindowInputSink for Win32WindowInputSink {
    fn send_key(&self, _vk: u16) -> Result<(), String> {
        Err("native Win32 window input is only available on Windows/Proton builds".to_string())
    }

    fn click_client_fraction(
        &self,
        _x_frac: f64,
        _y_frac: f64,
        _double_click: bool,
    ) -> Result<(), String> {
        Err("native Win32 window input is only available on Windows/Proton builds".to_string())
    }

    fn capture_rgba(&self) -> Result<(u32, u32, Vec<u8>), String> {
        Err(
            "native Win32 screenshot capture is only available on Windows/Proton builds"
                .to_string(),
        )
    }
}
