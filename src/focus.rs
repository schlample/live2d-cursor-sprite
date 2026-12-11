//! 3-Tier Windows typing focus / caret coordinate tracker:
//! 1. Instant Win32 `GetGUIThreadInfo` + `ClientToScreen` (~0.01ms, exact caret for native apps).
//! 2. Background-thread Windows UI Automation (`IUIAutomation::GetFocusedElement` + `TextPattern2`
//!    or focused control bounding rect) for Chromium / Electron apps (Chrome, Edge, VSCode, WeChat).
//! 3. Zero-cost fallback to last left-click coordinate inside `MageEngineState`.

#[cfg(windows)]
mod win_focus {
    use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::{POINT, RECT};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_MULTITHREADED,
    };
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationTextPattern2, UIA_TextPattern2Id,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetGUIThreadInfo, GetSystemMetrics, GetWindowThreadProcessId,
        GUITHREADINFO, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
    };

    struct SharedFocus {
        query_requested: AtomicBool,
        stop: AtomicBool,
        has_uia_pos: AtomicBool,
        uia_x: AtomicI32,
        uia_y: AtomicI32,
    }

    pub struct FocusTracker {
        shared: Arc<SharedFocus>,
        last_query_time: Instant,
    }

    impl FocusTracker {
        pub fn new() -> Self {
            let shared = Arc::new(SharedFocus {
                query_requested: AtomicBool::new(false),
                stop: AtomicBool::new(false),
                has_uia_pos: AtomicBool::new(false),
                uia_x: AtomicI32::new(0),
                uia_y: AtomicI32::new(0),
            });

            let bg = Arc::clone(&shared);
            let _ = std::thread::Builder::new()
                .name("uia-focus".into())
                .spawn(move || uia_worker_loop(bg));

            Self {
                shared,
                last_query_time: Instant::now() - Duration::from_secs(5),
            }
        }

        /// Query the current typing focus screen coordinates (x, y) without ever blocking the render loop.
        pub fn poll_focus(&mut self, typing_active: bool) -> Option<(i32, i32)> {
            // Skip cross-thread GetGUIThreadInfo queries completely when not actively typing,
            // avoiding unnecessary 60Hz thread-info queries on Explorer during file click/drag.
            if !typing_active {
                return None;
            }

            // Tier 1: Native Win32 GetGUIThreadInfo exact caret (instant, ~0.01ms)
            if let Some(pos) = query_win32_caret() {
                return Some(pos);
            }

            // Tier 2: Trigger async UIA background lookup gently during active typing (max ~2.5Hz)
            if typing_active && self.last_query_time.elapsed() >= Duration::from_millis(420) {
                self.last_query_time = Instant::now();
                self.shared.query_requested.store(true, Ordering::Release);
            }

            if self.shared.has_uia_pos.load(Ordering::Acquire) {
                return Some((
                    self.shared.uia_x.load(Ordering::Relaxed),
                    self.shared.uia_y.load(Ordering::Relaxed),
                ));
            }

            None
        }
    }

    impl Drop for FocusTracker {
        fn drop(&mut self) {
            self.shared.stop.store(true, Ordering::Release);
        }
    }

    fn query_win32_caret() -> Option<(i32, i32)> {
        unsafe {
            let fg = GetForegroundWindow();
            if fg.0.is_null() {
                return None;
            }
            let tid = GetWindowThreadProcessId(fg, None);
            if tid == 0 {
                return None;
            }
            let mut gti = GUITHREADINFO {
                cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
                ..Default::default()
            };
            if GetGUIThreadInfo(tid, &mut gti).is_err() {
                return None;
            }
            if gti.hwndCaret.0.is_null() {
                return None;
            }
            let rc: RECT = gti.rcCaret;
            if rc.left == 0 && rc.top == 0 && rc.right == 0 && rc.bottom == 0 {
                return None;
            }
            let mut pt = POINT {
                x: (rc.left + rc.right) / 2,
                y: (rc.top + rc.bottom) / 2,
            };
            if !ClientToScreen(gti.hwndCaret, &mut pt).as_bool() {
                return None;
            }
            Some((pt.x, pt.y))
        }
    }

    fn uia_worker_loop(shared: Arc<SharedFocus>) {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let uia: Option<IUIAutomation> =
                CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok();

            while !shared.stop.load(Ordering::Acquire) {
                if !shared.query_requested.swap(false, Ordering::AcqRel) {
                    std::thread::sleep(Duration::from_millis(60));
                    continue;
                }

                let Some(ref auto) = uia else {
                    continue;
                };

                if let Some((x, y)) = query_uia_focus(auto) {
                    shared.uia_x.store(x, Ordering::Relaxed);
                    shared.uia_y.store(y, Ordering::Relaxed);
                    shared.has_uia_pos.store(true, Ordering::Release);
                } else {
                    shared.has_uia_pos.store(false, Ordering::Release);
                }
            }

            CoUninitialize();
        }
    }

    unsafe fn query_uia_focus(uia: &IUIAutomation) -> Option<(i32, i32)> {
        let elem = uia.GetFocusedElement().ok()?;

        // Tier 2A: Try TextPattern2::GetCaretRange for exact text caret in browsers / editors
        if let Ok(pat) = elem.GetCurrentPatternAs::<IUIAutomationTextPattern2>(UIA_TextPattern2Id) {
            let mut is_active = windows::Win32::Foundation::BOOL(0);
            if let Ok(range) = pat.GetCaretRange(&mut is_active) {
                if let Ok(sa) = range.GetBoundingRectangles() {
                    if !sa.is_null() {
                        // SAFEARRAY of 4 f64 values: [left, top, width, height]
                        let r = &*sa;
                        if r.cDims == 1 && r.rgsabound[0].cElements >= 4 && !r.pvData.is_null() {
                            let vals = std::slice::from_raw_parts(r.pvData as *const f64, 4);
                            let (left, top, width, height) = (vals[0], vals[1], vals[2], vals[3]);
                            let _ = windows::Win32::System::Ole::SafeArrayDestroy(sa);
                            if (width > 0.0 || height > 0.0)
                                && left.is_finite()
                                && top.is_finite()
                            {
                                return Some((
                                    (left + width * 0.5) as i32,
                                    (top + height * 0.5) as i32,
                                ));
                            }
                        } else {
                            let _ = windows::Win32::System::Ole::SafeArrayDestroy(sa);
                        }
                    }
                }
            }
        }

        // Tier 2B: Fallback to focused input control bounding box (skip huge full-screen containers)
        let rc = elem.CurrentBoundingRectangle().ok()?;
        let w = rc.right - rc.left;
        let h = rc.bottom - rc.top;
        let screen_w = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1280);
        let screen_h = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(720);
        if w > 8 && h > 8 && (w < (screen_w * 85) / 100 || h < (screen_h * 85) / 100) {
            return Some(((rc.left + rc.right) / 2, (rc.top + rc.bottom) / 2));
        }

        None
    }
}

#[cfg(windows)]
pub use win_focus::FocusTracker;

#[cfg(not(windows))]
pub struct FocusTracker;

#[cfg(not(windows))]
impl FocusTracker {
    pub fn new() -> Self {
        Self
    }
    pub fn poll_focus(&mut self, _typing_active: bool) -> Option<(i32, i32)> {
        None
    }
}
