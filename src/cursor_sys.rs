#[cfg(windows)]
mod win_impl {
    use crate::state::OsCursorKind;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::{BOOL, HWND, HINSTANCE, POINT, RECT};
    use windows::Win32::Graphics::Gdi::{
        ClientToScreen, GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, MONITORINFO,
        MONITOR_DEFAULTTONEAREST,
    };
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows::Win32::UI::HiDpi::{
        GetDpiForMonitor, SetProcessDpiAwarenessContext,
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, MDT_EFFECTIVE_DPI,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateCursor, GetAncestor, GetClassNameW, GetClientRect, GetCursorInfo, GetCursorPos,
        GetDesktopWindow, GetForegroundWindow, GetShellWindow, GetWindow, GetWindowLongW,
        GetWindowRect, IsIconic, IsWindowVisible, IsZoomed, LoadCursorW, SetSystemCursor,
        SetWindowPos, SystemParametersInfoW, WindowFromPoint, CURSORINFO, GA_ROOT, GWL_STYLE,
        GW_HWNDPREV, HCURSOR, HWND_TOPMOST, IDC_APPSTARTING, IDC_ARROW, IDC_HAND, IDC_IBEAM,
        IDC_NO, IDC_SIZEALL, IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE, IDC_WAIT,
        OCR_APPSTARTING, OCR_CROSS, OCR_HAND, OCR_IBEAM, OCR_NO, OCR_NORMAL, OCR_SIZEALL,
        OCR_SIZENESW, OCR_SIZENS, OCR_SIZENWSE, OCR_SIZEWE, OCR_UP, OCR_WAIT, SPI_SETCURSORS,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SYSTEM_CURSOR_ID,
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WS_CAPTION,
    };

    static CURSORS_HIDDEN: AtomicBool = AtomicBool::new(false);
    static HANDLES_STALE: AtomicBool = AtomicBool::new(false);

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
            HANDLES_STALE.store(true, Ordering::SeqCst);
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
    }

    impl SystemCursorGuard {
        pub fn new() -> Self {
            // Self-heal on startup in case a previous process was force-terminated via Task Manager
            unsafe {
                let _ = SystemParametersInfoW(
                    SPI_SETCURSORS,
                    0,
                    None,
                    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
                );
            }
            CURSORS_HIDDEN.store(false, Ordering::SeqCst);
            HANDLES_STALE.store(false, Ordering::SeqCst);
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
            CURSORS_HIDDEN.load(Ordering::SeqCst)
        }

        pub fn hide_system_cursors(&mut self) {
            if CURSORS_HIDDEN.load(Ordering::SeqCst) {
                return;
            }
            HANDLES_STALE.store(false, Ordering::SeqCst);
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

            CURSORS_HIDDEN.store(true, Ordering::SeqCst);
        }

        pub fn restore_system_cursors(&mut self) {
            if !CURSORS_HIDDEN.swap(false, Ordering::SeqCst) {
                return;
            }
            HANDLES_STALE.store(false, Ordering::SeqCst);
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

        pub fn detect_cursor_kind(&mut self) -> OsCursorKind {
            if HANDLES_STALE.swap(false, Ordering::SeqCst) {
                self.refresh_handles();
            }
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

    type GetWindowBandFn = unsafe extern "system" fn(HWND, *mut u32) -> BOOL;

    fn get_window_band_fn() -> Option<GetWindowBandFn> {
        static FN_CACHE: OnceLock<Option<GetWindowBandFn>> = OnceLock::new();
        *FN_CACHE.get_or_init(|| unsafe {
            use windows::core::{s, w};
            let hmod = GetModuleHandleW(w!("user32.dll")).ok()?;
            let proc = GetProcAddress(hmod, s!("GetWindowBand"))?;
            Some(std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                GetWindowBandFn,
            >(proc))
        })
    }

    /// Query the Win32 DWM Window Z-Order Band (`ZBID_DESKTOP = 1`, `ZBID_UIACCESS = 2`,
    /// `ZBID_IMMERSIVE_* / ZBID_SYSTEM_TOOLS > 1`).
    pub fn query_window_band(hwnd: HWND) -> Option<u32> {
        let f = get_window_band_fn()?;
        let mut band = 0u32;
        unsafe {
            if f(hwnd, &mut band).as_bool() {
                Some(band)
            } else {
                None
            }
        }
    }

    fn is_desktop_wallpaper_class(cls: &str) -> bool {
        // Also ignore transient Windows Shell / OLE drag-image & tooltip helpers so active file
        // drag-and-drop (`SysDragImage`) never triggers Z-order contention or cursor resets.
        matches!(
            cls,
            "Progman" | "WorkerW" | "SysDragImage" | "tooltips_class32"
        )
    }

    fn is_system_shell_flyout_class(cls: &str) -> bool {
        matches!(
            cls,
            "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "TaskListThumbnailWnd"
                | "XamlExplorerHostIslandWindow"
                | "TopLevelWindowForOverflowXamlIsland"
                | "NotifyIconOverflowWindow"
                | "Windows.UI.Core.CoreWindow"
                | "StartMenuSizingFrame"
                | "MultitaskingViewFrame"
                | "Credential Dialog Xaml Host"
        )
    }

    /// Walk upward (`GW_HWNDPREV`) from `own_hwnd` in the live Win32 Z-order list to check
    /// whether `target` is currently composited in front of `own_hwnd`.
    unsafe fn is_hwnd_above(target: HWND, own_hwnd: HWND) -> bool {
        let mut cur = GetWindow(own_hwnd, GW_HWNDPREV).unwrap_or_default();
        let mut steps = 0usize;
        while !cur.0.is_null() && steps < 512 {
            if cur == target {
                return true;
            }
            cur = GetWindow(cur, GW_HWNDPREV).unwrap_or_default();
            steps += 1;
        }
        false
    }

    /// Check whether a root window `target` hit at screen coordinates occludes our `own_hwnd` overlay.
    /// - If `target` sits in a higher DWM Z-Order Band (`Band > own_band`, e.g. Taskbar, Taskbar Thumbnail
    ///   Preview, Start Menu, Tray Overflow, Action Center, Alt+Tab, Always-on-Top Task Manager), our
    ///   `ZBID_DESKTOP` window can NEVER rise above it (even when running as `Administrator`), so we
    ///   immediately return `true` to unhide the native OS cursor.
    /// - If `target` is in the same `ZBID_DESKTOP` band and just jumped ahead of `own_hwnd` (e.g. a normal
    ///   app context menu `#32768` or tooltip), we try once (throttled per target HWND to prevent Z-fighting)
    ///   to reclaim `HWND_TOPMOST`; if `own_hwnd` rises above `target`, Fat Fish stays visible on top,
    ///   otherwise (e.g. UIPI elevated topmost or shell contention) we return `true` to unhide native cursor.
    unsafe fn is_target_hwnd_occluding(own_hwnd: HWND, target: HWND) -> bool {
        static RECLAIM_GUARD: OnceLock<Mutex<(isize, Instant)>> = OnceLock::new();

        if target.0.is_null()
            || target == own_hwnd
            || target == GetDesktopWindow()
            || target == GetShellWindow()
            || !IsWindowVisible(target).as_bool()
        {
            return false;
        }

        let mut cls_buf = [0u16; 96];
        let cls_len = GetClassNameW(target, &mut cls_buf) as usize;
        let cls = if cls_len > 0 {
            String::from_utf16_lossy(&cls_buf[..cls_len])
        } else {
            String::new()
        };

        if is_desktop_wallpaper_class(&cls) {
            return false;
        }
        if cls == "Credential Dialog Xaml Host" {
            return true;
        }

        // 1. Cross-Band DWM check: any non-desktop window in a higher ZBID band (`tb > ob`)
        //    always composites above `ZBID_DESKTOP` regardless of UAC / Administrator privileges!
        let own_band = query_window_band(own_hwnd).unwrap_or(1);
        if let Some(target_band) = query_window_band(target) {
            if target_band > own_band {
                return true;
            }
        }

        // 2. Same-band (or fallback) real Win32 Z-order check: is `target` actually in front of `own_hwnd`?
        if !is_hwnd_above(target, own_hwnd) {
            return false;
        }

        // Never fight Windows Explorer taskbar / thumbnail / shell flyouts for Z-order
        if is_system_shell_flyout_class(&cls) {
            return true;
        }

        // Never mutate Z-order while any mouse button is held down (protects active OLE DoDragDrop / window drag!)
        let mouse_dragging = ((GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0)
            || ((GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000) != 0);
        if mouse_dragging {
            return false;
        }

        // 3. Same-band non-shell window jumped ahead of us (e.g. `#32768` context menu):
        //    attempt to reclaim `HWND_TOPMOST` at most once per 1.0s for this `target` HWND.
        let guard = RECLAIM_GUARD
            .get_or_init(|| Mutex::new((0, Instant::now() - Duration::from_secs(10))));
        let target_raw = target.0 as isize;
        let can_try_reclaim = if let Ok(mut state) = guard.lock() {
            let now = Instant::now();
            if state.0 == target_raw && now.duration_since(state.1) < Duration::from_millis(1000) {
                // `target` fought back within < 1s -> stop Z-fighting and yield to native OS cursor!
                false
            } else {
                *state = (target_raw, now);
                true
            }
        } else {
            false
        };

        if can_try_reclaim {
            let _ = SetWindowPos(
                own_hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            // Verify immediately whether `own_hwnd` actually moved in front of `target`
            return is_hwnd_above(target, own_hwnd);
        }

        true
    }

    /// Detect in ~0.003ms whether the cursor tip `(cx, cy)` (or the lower body of the 15px mini-arrow)
    /// is currently occluded by any higher Z-Band / higher Z-order window so the caller can immediately
    /// show the native hardware cursor and eliminate "both cursor and Fat Fish disappeared" blind spots.
    pub fn is_cursor_occluded_by_uac_topmost(
        own_hwnd_raw: isize,
        cx: i32,
        cy: i32,
        dpi_scale: f32,
    ) -> bool {
        if own_hwnd_raw == 0 {
            return false;
        }
        let own_hwnd = HWND(own_hwnd_raw as *mut _);
        unsafe {
            let hit1 = WindowFromPoint(POINT { x: cx, y: cy });
            let root1 = if hit1.0.is_null() {
                HWND::default()
            } else {
                let r = GetAncestor(hit1, GA_ROOT);
                if r.0.is_null() { hit1 } else { r }
            };
            if !root1.0.is_null() && is_target_hwnd_occluding(own_hwnd, root1) {
                return true;
            }

            // Secondary sample near the bottom-right of the 15px mini-arrow (`+6, +12` logical px)
            // so descending onto the top border of the Taskbar / Thumbnail preview hands off cleanly
            // before 90% of the arrow & character body get swallowed underneath.
            let s = dpi_scale.clamp(1.0, 2.25);
            let pt2 = POINT {
                x: cx + (6.0 * s).round() as i32,
                y: cy + (12.0 * s).round() as i32,
            };
            let hit2 = WindowFromPoint(pt2);
            if hit2.0.is_null() || hit2 == hit1 {
                return false;
            }
            let root2 = {
                let r = GetAncestor(hit2, GA_ROOT);
                if r.0.is_null() { hit2 } else { r }
            };
            if root2.0.is_null() || root2 == root1 {
                return false;
            }
            is_target_hwnd_occluding(own_hwnd, root2)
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

            // Floating window with headroom above its top border -> return exact physical top-frame ledge `wr.top`
            if wr.top >= mr.top + 80 && wr.top <= wk.bottom - 90 {
                let left = wr.left.max(mr.left + 48) + 45;
                let right = wr.right.min(mr.right - 48) - 45;
                if right - left >= 120 {
                    return Some([left, right, wr.top]);
                }
            }

            // Maximized or top-docked window -> return exact top surface of the bottom taskbar `wk.bottom`
            let surface_y = if wk.bottom < mr.bottom - 16 {
                wk.bottom
            } else {
                mr.top + 140
            };
            let left = wk.left + 90;
            let right = wk.right - 90;
            if right - left >= 160 {
                Some([left, right, surface_y])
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
        pub fn detect_cursor_kind(&mut self) -> OsCursorKind {
            OsCursorKind::Arrow
        }
    }
    pub fn poll_cursor_pos() -> (i32, i32) {
        (0, 0)
    }
    pub fn poll_mouse_buttons() -> (bool, bool, bool) {
        (false, false, false)
    }
    pub fn is_cursor_occluded_by_uac_topmost(_: isize, _: i32, _: i32, _: f32) -> bool {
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

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use windows::core::w;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    #[test]
    fn window_band_resolver_and_null_guard_work() {
        assert!(!is_cursor_occluded_by_uac_topmost(0, 100, 100, 1.0));
        unsafe {
            let hinst = GetModuleHandleW(None).unwrap_or_default();
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("BandProbe"),
                WS_POPUP,
                0,
                0,
                10,
                10,
                None,
                None,
                hinst,
                None,
            )
            .expect("create probe popup");
            let band = query_window_band(hwnd);
            let _ = DestroyWindow(hwnd);
            // Standard Win32 windows (even running as Administrator) are created in ZBID_DESKTOP (1)
            assert_eq!(band, Some(1));
        }
    }
}
