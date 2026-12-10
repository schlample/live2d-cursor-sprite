#[cfg(windows)]
mod win_impl {
    use crate::state::OsCursorKind;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::OnceLock;
    use windows::Win32::Foundation::{CloseHandle, HANDLE, HINSTANCE, POINT, RECT};
    use windows::Win32::Graphics::Gdi::{
        ClientToScreen, GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, MONITORINFO,
        MONITOR_DEFAULTTONEAREST,
    };
    use windows::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::HiDpi::{
        GetDpiForMonitor, SetProcessDpiAwarenessContext,
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, MDT_EFFECTIVE_DPI,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateCursor, GetAncestor, GetClassNameW, GetClientRect, GetCursorInfo, GetCursorPos,
        GetDesktopWindow, GetForegroundWindow, GetShellWindow, GetWindowLongW, GetWindowRect,
        GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed, LoadCursorW,
        SetSystemCursor, SystemParametersInfoW, WindowFromPoint, CURSORINFO, GA_ROOT, GWL_EXSTYLE,
        GWL_STYLE, HCURSOR, IDC_APPSTARTING, IDC_ARROW, IDC_HAND, IDC_IBEAM, IDC_NO, IDC_SIZEALL,
        IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE, IDC_WAIT, OCR_APPSTARTING, OCR_CROSS,
        OCR_HAND, OCR_IBEAM, OCR_NO, OCR_NORMAL, OCR_SIZEALL, OCR_SIZENESW, OCR_SIZENS,
        OCR_SIZENWSE, OCR_SIZEWE, OCR_UP, OCR_WAIT, SPI_SETCURSORS, SYSTEM_CURSOR_ID,
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WS_CAPTION, WS_EX_TOPMOST,
    };

    static CURSORS_HIDDEN: AtomicBool = AtomicBool::new(false);
    static SELF_ELEVATED: OnceLock<bool> = OnceLock::new();

    /// Enable Per-Monitor DPI Awareness v2 before creating any windows or querying coordinates.
    pub fn enable_per_monitor_dpi_v2() {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
    }

    /// Query the effective DPI scale (1.0 ..= 2.25) and physical monitor bounds `[left, top, right, bottom]`
    /// for the monitor containing `(pt_x, pt_y)`.
    pub fn query_monitor_dpi_and_bounds(pt_x: i32, pt_y: i32) -> (f32, [i32; 4]) {
        unsafe {
            let mon = MonitorFromPoint(POINT { x: pt_x, y: pt_y }, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let bounds = if GetMonitorInfoW(mon, &mut mi).as_bool() {
                [
                    mi.rcMonitor.left,
                    mi.rcMonitor.top,
                    mi.rcMonitor.right,
                    mi.rcMonitor.bottom,
                ]
            } else {
                [0, 0, 1920, 1080]
            };

            let mut dpi_x: u32 = 96;
            let mut dpi_y: u32 = 96;
            let scale = if GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y).is_ok()
                && dpi_x >= 72
            {
                (dpi_x as f32 / 96.0).clamp(1.0, 2.25)
            } else {
                1.0
            };
            (scale, bounds)
        }
    }

    pub fn restore_system_cursors_global() {
        if CURSORS_HIDDEN.swap(false, Ordering::SeqCst) {
            unsafe {
                let _ = SystemParametersInfoW(
                    SPI_SETCURSORS,
                    0,
                    None,
                    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
                );
            }
        }
    }

    pub struct SystemCursorGuard {
        h_arrow: isize,
        h_hand: isize,
        h_ibeam: isize,
        h_wait: isize,
        h_appstarting: isize,
        h_no: isize,
        h_sizens: isize,
        h_sizewe: isize,
        h_sizenwse: isize,
        h_sizenesw: isize,
        h_sizeall: isize,
        hidden: bool,
    }

    impl SystemCursorGuard {
        pub fn new() -> Self {
            let mut s = Self {
                h_arrow: 0,
                h_hand: 0,
                h_ibeam: 0,
                h_wait: 0,
                h_appstarting: 0,
                h_no: 0,
                h_sizens: 0,
                h_sizewe: 0,
                h_sizenwse: 0,
                h_sizenesw: 0,
                h_sizeall: 0,
                hidden: false,
            };
            s.refresh_handles();
            s
        }

        pub fn refresh_handles(&mut self) {
            unsafe {
                let load = |id| LoadCursorW(None, id).map(|h| h.0 as isize).unwrap_or(0);
                self.h_arrow = load(IDC_ARROW);
                self.h_hand = load(IDC_HAND);
                self.h_ibeam = load(IDC_IBEAM);
                self.h_wait = load(IDC_WAIT);
                self.h_appstarting = load(IDC_APPSTARTING);
                self.h_no = load(IDC_NO);
                self.h_sizens = load(IDC_SIZENS);
                self.h_sizewe = load(IDC_SIZEWE);
                self.h_sizenwse = load(IDC_SIZENWSE);
                self.h_sizenesw = load(IDC_SIZENESW);
                self.h_sizeall = load(IDC_SIZEALL);
            }
        }

        pub fn is_hidden(&self) -> bool {
            self.hidden
        }

        pub fn hide_system_cursors(&mut self) {
            if self.hidden {
                return;
            }
            self.refresh_handles();
            let ids: [SYSTEM_CURSOR_ID; 13] = [
                OCR_NORMAL,
                OCR_IBEAM,
                OCR_WAIT,
                OCR_CROSS,
                OCR_UP,
                OCR_SIZENWSE,
                OCR_SIZENESW,
                OCR_SIZEWE,
                OCR_SIZENS,
                OCR_SIZEALL,
                OCR_NO,
                OCR_HAND,
                OCR_APPSTARTING,
            ];

            // 1x1 fully transparent cursor (AND mask = 0xFF, XOR mask = 0x00)
            let and_mask: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];
            let xor_mask: [u8; 4] = [0x00, 0x00, 0x00, 0x00];

            unsafe {
                for id in ids {
                    if let Ok(blank) = CreateCursor(
                        HINSTANCE::default(),
                        0,
                        0,
                        1,
                        1,
                        and_mask.as_ptr() as *const _,
                        xor_mask.as_ptr() as *const _,
                    ) {
                        // SetSystemCursor takes ownership of the created cursor handle
                        let _ = SetSystemCursor(blank, id);
                    }
                }
            }

            self.hidden = true;
            CURSORS_HIDDEN.store(true, Ordering::SeqCst);
        }

        pub fn restore_system_cursors(&mut self) {
            if !self.hidden {
                return;
            }
            self.hidden = false;
            CURSORS_HIDDEN.store(false, Ordering::SeqCst);
            unsafe {
                let _ = SystemParametersInfoW(
                    SPI_SETCURSORS,
                    0,
                    None,
                    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
                );
            }
            self.refresh_handles();
        }

        pub fn detect_cursor_kind(&self) -> OsCursorKind {
            unsafe {
                let mut ci = CURSORINFO {
                    cbSize: std::mem::size_of::<CURSORINFO>() as u32,
                    ..Default::default()
                };
                if GetCursorInfo(&mut ci).is_ok() {
                    let h = ci.hCursor.0 as isize;
                    if h == self.h_hand && h != 0 {
                        return OsCursorKind::Hand;
                    }
                    if h == self.h_ibeam && h != 0 {
                        return OsCursorKind::IBeam;
                    }
                    if (h == self.h_wait || h == self.h_appstarting) && h != 0 {
                        return OsCursorKind::Wait;
                    }
                    if h == self.h_no && h != 0 {
                        return OsCursorKind::No;
                    }
                    if h == self.h_sizens && h != 0 {
                        return OsCursorKind::SizeNS;
                    }
                    if h == self.h_sizewe && h != 0 {
                        return OsCursorKind::SizeWE;
                    }
                    if h == self.h_sizenwse && h != 0 {
                        return OsCursorKind::SizeNWSE;
                    }
                    if h == self.h_sizenesw && h != 0 {
                        return OsCursorKind::SizeNESW;
                    }
                    if h == self.h_sizeall && h != 0 {
                        return OsCursorKind::SizeAll;
                    }
                    if h == self.h_arrow && h != 0 {
                        return OsCursorKind::Arrow;
                    }
                }
            }
            OsCursorKind::Arrow
        }
    }

    impl Drop for SystemCursorGuard {
        fn drop(&mut self) {
            self.restore_system_cursors();
        }
    }

    pub fn poll_cursor_pos() -> (i32, i32) {
        let mut pt = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut pt);
        }
        (pt.x, pt.y)
    }

    pub fn poll_mouse_buttons() -> (bool, bool, bool) {
        unsafe {
            let left = (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0;
            let right = (GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000) != 0;
            let middle = (GetAsyncKeyState(VK_MBUTTON.0 as i32) as u16 & 0x8000) != 0;
            (left, right, middle)
        }
    }

    fn is_token_elevated(proc_handle: HANDLE) -> Option<bool> {
        unsafe {
            let mut tok = HANDLE::default();
            if OpenProcessToken(proc_handle, TOKEN_QUERY, &mut tok).is_err() {
                return None;
            }
            let mut elev = TOKEN_ELEVATION::default();
            let mut ret_len = 0u32;
            let ok = GetTokenInformation(
                tok,
                TokenElevation,
                Some(&mut elev as *mut _ as *mut _),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            )
            .is_ok();
            let _ = CloseHandle(tok);
            if ok {
                Some(elev.TokenIsElevated != 0)
            } else {
                None
            }
        }
    }

    pub fn is_self_elevated() -> bool {
        *SELF_ELEVATED.get_or_init(|| unsafe {
            is_token_elevated(GetCurrentProcess()).unwrap_or(false)
        })
    }

    /// Detect if the cursor is currently over an elevated UAC topmost window (e.g. Always-on-top Task Manager
    /// or Credential Dialog) that sits in a higher UIPI Z-band than our non-elevated overlay, so we can
    /// temporarily unhide the native cursor and prevent "invisible cursor" blind spots!
    pub fn is_cursor_occluded_by_uac_topmost(own_hwnd_raw: isize, cx: i32, cy: i32) -> bool {
        unsafe {
            let hit = WindowFromPoint(POINT { x: cx, y: cy });
            if hit.0.is_null() || hit.0 as isize == own_hwnd_raw {
                return false;
            }
            let root = GetAncestor(hit, GA_ROOT);
            let target = if root.0.is_null() { hit } else { root };
            if target.0 as isize == own_hwnd_raw
                || target == GetDesktopWindow()
                || target == GetShellWindow()
            {
                return false;
            }

            let mut cls_buf = [0u16; 96];
            let cls_len = GetClassNameW(target, &mut cls_buf) as usize;
            if cls_len > 0 {
                let cls = String::from_utf16_lossy(&cls_buf[..cls_len]);
                if cls == "Credential Dialog Xaml Host" {
                    return true;
                }
                if !is_self_elevated() && cls == "TaskManagerWindow" {
                    let ex = GetWindowLongW(target, GWL_EXSTYLE) as u32;
                    if (ex & WS_EX_TOPMOST.0) != 0 {
                        return true;
                    }
                }
            }

            if is_self_elevated() {
                return false;
            }

            let ex = GetWindowLongW(target, GWL_EXSTYLE) as u32;
            if (ex & WS_EX_TOPMOST.0) == 0 {
                return false;
            }

            let mut pid = 0u32;
            GetWindowThreadProcessId(target, Some(&mut pid));
            if pid == 0 {
                return false;
            }
            match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                Ok(h) => {
                    let elevated = is_token_elevated(h).unwrap_or(true);
                    let _ = CloseHandle(h);
                    elevated
                }
                // Protected / system / higher-privilege process denied access
                Err(_) => true,
            }
        }
    }

    fn is_shell_or_desktop_class(cls: &str) -> bool {
        matches!(
            cls,
            "Progman"
                | "WorkerW"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "Windows.UI.Core.CoreWindow"
                | "NotifyIconOverflowWindow"
                | "TopLevelWindowForOverflowXamlIsland"
                | "MultitaskingViewFrame"
        )
    }

    /// Detect if a real fullscreen exclusive/borderless game OR browser F11 / HTML5 video fullscreen
    /// (Chrome/Edge/Firefox, which keep `WS_CAPTION` set in fullscreen) is covering the monitor,
    /// while explicitly excluding Windows Desktop (`Progman`/`WorkerW`) and regular maximized windows!
    pub fn is_foreground_fullscreen(own_hwnd_raw: isize) -> bool {
        unsafe {
            let fg = GetForegroundWindow();
            if fg.0.is_null()
                || fg.0 as isize == own_hwnd_raw
                || fg == GetDesktopWindow()
                || fg == GetShellWindow()
            {
                return false;
            }

            let mut cls_buf = [0u16; 128];
            let cls_len = GetClassNameW(fg, &mut cls_buf) as usize;
            if cls_len > 0 {
                let cls = String::from_utf16_lossy(&cls_buf[..cls_len]);
                if is_shell_or_desktop_class(&cls) {
                    return false;
                }
            }

            let mut wr = RECT::default();
            if GetWindowRect(fg, &mut wr).is_err() {
                return false;
            }
            let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !GetMonitorInfoW(mon, &mut mi).as_bool() {
                return false;
            }
            let mr = mi.rcMonitor;
            let covers_mon = wr.left <= mr.left
                && wr.top <= mr.top
                && wr.right >= mr.right
                && wr.bottom >= mr.bottom;
            if !covers_mon {
                return false;
            }

            let style = GetWindowLongW(fg, GWL_STYLE) as u32;
            if (style & WS_CAPTION.0) == WS_CAPTION.0 {
                // Standard maximized titled windows (even with auto-hide taskbar) have IsZoomed == true
                // and an 8px invisible resize border overhanging `rcMonitor`. They are NOT fullscreen video/games.
                if IsZoomed(fg).as_bool() {
                    return false;
                }
                // Chromium / Electron / Firefox F11 or video fullscreen keeps WS_CAPTION bit set
                // while un-zoomed and stretches its client area to exact `rcMonitor` dimensions!
                let mut cr = RECT::default();
                if GetClientRect(fg, &mut cr).is_err() {
                    return false;
                }
                let mut tl = POINT { x: cr.left, y: cr.top };
                let mut br = POINT { x: cr.right, y: cr.bottom };
                if !ClientToScreen(fg, &mut tl).as_bool() || !ClientToScreen(fg, &mut br).as_bool() {
                    return false;
                }
                let client_covers_mon = tl.x <= mr.left
                    && tl.y <= mr.top
                    && br.x >= mr.right
                    && br.y >= mr.bottom;
                return client_covers_mon;
            }

            true
        }
    }

    /// Query a horizontal perch rail `[min_x, max_x, perch_y]` on the active window's top titlebar
    /// (for floating windows) or along the top ledge of the taskbar / maximized tab bar (for maximized windows),
    /// allowing Fat Fish to hop off the idle cursor and stroll along the window edge!
    pub fn query_roam_perch_rail(own_hwnd_raw: isize) -> Option<[i32; 3]> {
        unsafe {
            let fg = GetForegroundWindow();
            if fg.0.is_null()
                || fg.0 as isize == own_hwnd_raw
                || fg == GetDesktopWindow()
                || fg == GetShellWindow()
                || !IsWindowVisible(fg).as_bool()
                || IsIconic(fg).as_bool()
            {
                return None;
            }

            let mut cls_buf = [0u16; 128];
            let cls_len = GetClassNameW(fg, &mut cls_buf) as usize;
            if cls_len > 0 {
                let cls = String::from_utf16_lossy(&cls_buf[..cls_len]);
                if is_shell_or_desktop_class(&cls) {
                    return None;
                }
            }

            let mut wr = RECT::default();
            if GetWindowRect(fg, &mut wr).is_err() {
                return None;
            }
            let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !GetMonitorInfoW(mon, &mut mi).as_bool() {
                return None;
            }
            let mr = mi.rcMonitor;
            let wk = mi.rcWork;

            // Floating window with headroom above its top border -> walk directly along the window's top frame!
            if wr.top >= mr.top + 68 && wr.top <= wk.bottom - 90 {
                let left = wr.left.max(mr.left + 48) + 45;
                let right = wr.right.min(mr.right - 48) - 45;
                if right - left >= 120 {
                    // Place hotspot anchor slightly above `wr.top` so her feet/belly rest cleanly on `wr.top`
                    return Some([left, right, wr.top - 52]);
                }
            }

            // Maximized or top-docked window -> stroll along the top of the bottom taskbar (or window titlebar ledge)!
            let perch_y = if wk.bottom < mr.bottom - 16 {
                wk.bottom - 64
            } else {
                mr.top + 38
            };
            let left = wk.left + 90;
            let right = wk.right - 90;
            if right - left >= 160 {
                Some([left, right, perch_y])
            } else {
                None
            }
        }
    }

    #[allow(dead_code)]
    fn _typecheck_hcursor(_: HCURSOR) {}
}

#[cfg(windows)]
pub use win_impl::*;

#[cfg(not(windows))]
mod stub_impl {
    use crate::state::OsCursorKind;
    pub fn enable_per_monitor_dpi_v2() {}
    pub fn query_monitor_dpi_and_bounds(_: i32, _: i32) -> (f32, [i32; 4]) {
        (1.0, [0, 0, 1920, 1080])
    }
    pub fn restore_system_cursors_global() {}
    pub struct SystemCursorGuard;
    impl SystemCursorGuard {
        pub fn new() -> Self {
            Self
        }
        pub fn refresh_handles(&mut self) {}
        pub fn is_hidden(&self) -> bool {
            false
        }
        pub fn hide_system_cursors(&mut self) {}
        pub fn restore_system_cursors(&mut self) {}
        pub fn detect_cursor_kind(&self) -> OsCursorKind {
            OsCursorKind::Arrow
        }
    }
    pub fn poll_cursor_pos() -> (i32, i32) {
        (0, 0)
    }
    pub fn poll_mouse_buttons() -> (bool, bool, bool) {
        (false, false, false)
    }
    pub fn is_self_elevated() -> bool {
        false
    }
    pub fn is_cursor_occluded_by_uac_topmost(_: isize, _: i32, _: i32) -> bool {
        false
    }
    pub fn is_foreground_fullscreen(_: isize) -> bool {
        false
    }
    pub fn query_roam_perch_rail(_: isize) -> Option<[i32; 3]> {
        None
    }
}

#[cfg(not(windows))]
pub use stub_impl::*;
