#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use mage_cursor::bonk::copy_id_photo_card_to_clipboard;
use mage_cursor::context::{
    detect_foreground_context, detect_schedule_alert, is_late_night, local_ymd_string, AppContext,
};
use mage_cursor::cursor_sys::{
    enable_per_monitor_dpi_v2, is_cursor_occluded_by_uac_topmost, is_foreground_fullscreen,
    poll_cursor_pos, poll_mouse_buttons, query_monitor_dpi_and_bounds, query_roam_perch_rail,
    restore_system_cursors_global, SystemCursorGuard,
};
use mage_cursor::focus::FocusTracker;
use mage_cursor::profile::{
    BowlStyle, UserProfile, GOLDEN_BOWL_UNLOCK_BONKS, MERIT_HALO_UNLOCK_BONKS,
    RGB_BOWL_UNLOCK_BONKS,
};
use mage_cursor::renderer::MageRenderer;
use mage_cursor::skin::{BuiltinSkin, LayerRole, LoadedSkin};
use mage_cursor::state::{InputSnapshot, MageEngineState};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

static RUNNING: AtomicBool = AtomicBool::new(true);
static ENABLED: AtomicBool = AtomicBool::new(true);
static MUYU_ENABLED: AtomicBool = AtomicBool::new(true);
static TYPING_REACT: AtomicBool = AtomicBool::new(true);
static ROAM_ENABLED: AtomicBool = AtomicBool::new(true);
static AUTO_PAUSE_FS: AtomicBool = AtomicBool::new(true);

// Milestone unlock & style atomics (0 = Silver, 1 = Gold24k, 2 = CyberRgb)
static GOLDEN_UNLOCKED: AtomicBool = AtomicBool::new(false);
static RGB_UNLOCKED: AtomicBool = AtomicBool::new(false);
static HALO_UNLOCKED: AtomicBool = AtomicBool::new(false);
static ACTIVE_BOWL_STYLE: AtomicU32 = AtomicU32::new(0);
static USE_MERIT_HALO: AtomicBool = AtomicBool::new(false);

static BABY_WHALE_ACTIVE: AtomicBool = AtomicBool::new(false);
static PENDING_TOGGLE_BABY: AtomicBool = AtomicBool::new(false);
static PENDING_SNAP_PHOTO: AtomicBool = AtomicBool::new(false);
static PENDING_ROAM_NOW: AtomicBool = AtomicBool::new(false);
static PENDING_SERVER_BUSY: AtomicBool = AtomicBool::new(false);
static PENDING_SHOW_REPORT: AtomicBool = AtomicBool::new(false);

static WM_TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static NEED_READD_TRAY: AtomicBool = AtomicBool::new(false);

static PENDING_WHEEL: AtomicI32 = AtomicI32::new(0);
static PENDING_KEYS: AtomicU32 = AtomicU32::new(0);
static PENDING_SIZE_CHANGE: AtomicU32 = AtomicU32::new(0);
static PENDING_SKIN_CHANGE: AtomicU32 = AtomicU32::new(0);
static ACTIVE_BUILTIN_SKIN: AtomicU32 = AtomicU32::new(0);
static PENDING_DEMO_ALERT: AtomicU32 = AtomicU32::new(0); // 1 = lunch demo, 2 = offwork demo
static CURRENT_DISPLAY_SIZE: AtomicU32 = AtomicU32::new(152);
static PROFILE_DIRTY: AtomicBool = AtomicBool::new(false);

// Live atomic counters mirrored for instant lock-free tray menu display
static STAT_BONKS: AtomicU64 = AtomicU64::new(0);
static STAT_KEYS: AtomicU64 = AtomicU64::new(0);
static STAT_RAGES: AtomicU64 = AtomicU64::new(0);
static STAT_FISH_PCT: AtomicU32 = AtomicU32::new(50);

fn bowl_style_to_u32(s: BowlStyle) -> u32 {
    match s {
        BowlStyle::Silver => 0,
        BowlStyle::Gold24k => 1,
        BowlStyle::CyberRgb => 2,
    }
}

fn u32_to_bowl_style(v: u32) -> BowlStyle {
    match v {
        1 => BowlStyle::Gold24k,
        2 => BowlStyle::CyberRgb,
        _ => BowlStyle::Silver,
    }
}

fn fish_title_from_pct(pct: u32) -> &'static str {
    if pct >= 80 {
        "深海带薪大肥鱼"
    } else if pct >= 58 {
        "合格摸鱼打工人"
    } else if pct >= 35 {
        "劳逸结合端水大师"
    } else {
        "无情敲码硬核卷王"
    }
}

#[derive(Clone)]
struct CliOptions {
    skin_dir: Option<PathBuf>,
    builtin_skin: Option<BuiltinSkin>,
    display_size: Option<u32>,
    fps: u32,
    hide_os_cursor: bool,
    auto_pause_fullscreen: bool,
    muyu_mode: bool,
}

fn parse_cli() -> CliOptions {
    let mut opts = CliOptions {
        skin_dir: None,
        builtin_skin: None,
        display_size: None,
        fps: 60,
        hide_os_cursor: true,
        auto_pause_fullscreen: true,
        muyu_mode: true,
    };

    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--skin" => {
                if let Some(v) = it.next() {
                    let p = PathBuf::from(&v);
                    if p.join("manifest.json").exists() {
                        opts.skin_dir = Some(p);
                        opts.builtin_skin = None;
                    } else if let Some(b) = BuiltinSkin::from_id(&v) {
                        opts.builtin_skin = Some(b);
                        opts.skin_dir = None;
                    } else {
                        opts.skin_dir = Some(p);
                        opts.builtin_skin = None;
                    }
                }
            }
            "--size" => {
                if let Some(v) = it.next() {
                    opts.display_size = v.parse().ok();
                }
            }
            "--fps" => {
                if let Some(v) = it.next() {
                    if let Ok(f) = v.parse::<u32>() {
                        opts.fps = f.clamp(30, 144);
                    }
                }
            }
            "--no-hide" => opts.hide_os_cursor = false,
            "--no-fullscreen-pause" => opts.auto_pause_fullscreen = false,
            "--no-muyu" => opts.muyu_mode = false,
            "--help" | "-h" => {
                show_info_box(
                    "Live2D 桌面宠物光标 - 参数与快捷键",
                    "用法:\n  mage_cursor [--skin fat_fish|hajimi|dragon_girl|目录] [--size 152] [--fps 60] [--no-hide] [--no-muyu]\n\n\
                     内置皮肤（右键右下角托盘图标可随时热切换）:\n\
                       • fat_fish     DeepSeek 大肥鱼\n\
                       • hajimi       哈基米猫娘\n\
                       • dragon_girl  白紫龙娘\n\n\
                     快捷键:\n\
                       Ctrl + Alt + M  切换原生指针 / 桌宠光标\n\
                       Ctrl + Alt + K  开关赛博敲饭盆模式\n\
                       Ctrl + Alt + P  一键抓拍「违规证件照」写入剪贴板\n\
                       Ctrl + Alt + Q  安全退出并还原原生指针",
                );
                std::process::exit(0);
            }
            _ => {}
        }
    }

    opts
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn show_error_box(title: &str, msg: &str) {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    restore_system_cursors_global();
    let t = to_wide_null(title);
    let m = to_wide_null(msg);
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(m.as_ptr()),
            PCWSTR(t.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(windows)]
fn show_info_box(title: &str, msg: &str) {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK};
    restore_system_cursors_global();
    let t = to_wide_null(title);
    let m = to_wide_null(msg);
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(m.as_ptr()),
            PCWSTR(t.as_ptr()),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

#[cfg(windows)]
fn open_config_folder_in_explorer() {
    use windows::core::{w, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let dir = UserProfile::config_dir();
    let dir_w = to_wide_null(&dir.display().to_string());
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(dir_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

#[cfg(not(windows))]
fn show_error_box(_title: &str, msg: &str) {
    eprintln!("{msg}");
}

#[cfg(not(windows))]
fn show_info_box(_title: &str, msg: &str) {
    println!("{msg}");
}

fn install_safety_hooks() {
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_system_cursors_global();
        prev_hook(info);
    }));

    #[cfg(windows)]
    unsafe {
        use windows::Win32::Foundation::BOOL;
        use windows::Win32::System::Console::SetConsoleCtrlHandler;

        unsafe extern "system" fn ctrl_handler(_ctrl_type: u32) -> BOOL {
            restore_system_cursors_global();
            RUNNING.store(false, Ordering::SeqCst);
            BOOL(1)
        }
        let _ = SetConsoleCtrlHandler(Some(ctrl_handler), true);
    }
}

#[cfg(windows)]
fn create_tray_icon_from_skin(
    skin: &LoadedSkin,
) -> Option<windows::Win32::UI::WindowsAndMessaging::HICON> {
    use windows::Win32::Graphics::Gdi::{
        CreateBitmap, CreateDIBSection, DeleteObject, GetDC, ReleaseDC, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, ICONINFO};

    let src = skin
        .head_variants
        .get("idle")
        .or_else(|| {
            skin.layers
                .iter()
                .find(|l| l.spec.role == LayerRole::Head)
                .map(|l| &l.pixmap)
        })
        .or_else(|| skin.layers.first().map(|l| &l.pixmap))?;

    let sw = src.width();
    let sh = src.height();
    let data = src.data();

    let (mut min_x, mut min_y, mut max_x, mut max_y) = (sw, sh, 0u32, 0u32);
    for y in 0..sh {
        for x in 0..sw {
            if data[((y * sw + x) * 4 + 3) as usize] > 20 {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if min_x >= max_x || min_y >= max_y {
        min_x = 0;
        min_y = 0;
        max_x = sw.saturating_sub(1);
        max_y = sh.saturating_sub(1);
    }

    let bw = (max_x - min_x + 1) as f32;
    let bh = (max_y - min_y + 1) as f32;
    let side = bw.max(bh);
    let cx = min_x as f32 + bw * 0.5;
    let cy = min_y as f32 + bh * 0.5;
    let x0 = cx - side * 0.5;
    let y0 = cy - side * 0.5;

    const ICON_SZ: i32 = 32;
    unsafe {
        let hdc = GetDC(None);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: ICON_SZ,
                biHeight: -ICON_SZ,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let hcolor = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        let _ = ReleaseDC(None, hdc);

        if bits.is_null() {
            let _ = DeleteObject(hcolor);
            return None;
        }
        let dst = std::slice::from_raw_parts_mut(bits as *mut u8, (ICON_SZ * ICON_SZ * 4) as usize);

        for dy in 0..ICON_SZ {
            for dx in 0..ICON_SZ {
                let fx = x0 + ((dx as f32 + 0.5) / ICON_SZ as f32) * side;
                let fy = y0 + ((dy as f32 + 0.5) / ICON_SZ as f32) * side;
                let ix = fx.floor() as i32;
                let iy = fy.floor() as i32;
                let o = ((dy * ICON_SZ + dx) * 4) as usize;
                if ix >= 0 && iy >= 0 && (ix as u32) < sw && (iy as u32) < sh {
                    let s = ((iy as u32 * sw + ix as u32) * 4) as usize;
                    let a = data[s + 3];
                    if a > 0 {
                        let af = a as f32 / 255.0;
                        let r = (data[s] as f32 / af).clamp(0.0, 255.0) as u8;
                        let g = (data[s + 1] as f32 / af).clamp(0.0, 255.0) as u8;
                        let b = (data[s + 2] as f32 / af).clamp(0.0, 255.0) as u8;
                        dst[o] = b;
                        dst[o + 1] = g;
                        dst[o + 2] = r;
                        dst[o + 3] = a;
                    }
                }
            }
        }

        let mask_bytes = vec![0u8; ((ICON_SZ * ICON_SZ) / 8) as usize];
        let hmask = CreateBitmap(ICON_SZ, ICON_SZ, 1, 1, Some(mask_bytes.as_ptr() as *const _));
        let ii = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hmask,
            hbmColor: hcolor,
        };
        let hicon = CreateIconIndirect(&ii).ok();
        let _ = DeleteObject(hmask);
        let _ = DeleteObject(hcolor);
        hicon
    }
}

#[cfg(windows)]
fn run_windows_app(
    mut opts: CliOptions,
    mut skin: LoadedSkin,
    active_builtin: Option<BuiltinSkin>,
    mut profile: UserProfile,
    mut current_dpi: f32,
    init_mon_bounds: [i32; 4],
    instance_mutex: windows::Win32::Foundation::HANDLE,
) {
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{
        CloseHandle, COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM,
    };
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
        SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL,
    };
    use windows::Win32::UI::Input::{
        GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE,
        RAWINPUTHEADER, RIDEV_INPUTSINK, RIDEV_REMOVE, RID_INPUT, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE,
    };
    use windows::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
        NOTIFYICONDATAW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
        DestroyWindow, DispatchMessageW, GetCursorPos, LoadIconW, MsgWaitForMultipleObjects,
        PeekMessageW, RegisterClassExW, RegisterWindowMessageW, SetForegroundWindow, SetWindowPos,
        ShowWindow, TrackPopupMenu, TranslateMessage, UpdateLayeredWindow, CS_HREDRAW, CS_VREDRAW,
        HWND_TOPMOST, IDI_APPLICATION, MF_CHECKED, MF_GRAYED, MF_SEPARATOR, MF_STRING,
        MF_UNCHECKED, MSG, PM_REMOVE, QS_ALLINPUT, RI_MOUSE_WHEEL, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
        ULW_ALPHA, WM_DESTROY, WM_HOTKEY, WM_INPUT, WM_LBUTTONDBLCLK, WM_RBUTTONUP, WM_USER,
        WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
        WS_EX_TRANSPARENT, WS_POPUP,
    };

    const HOTKEY_TOGGLE: i32 = 1;
    const HOTKEY_QUIT: i32 = 2;
    const HOTKEY_MUYU: i32 = 3;
    const HOTKEY_SNAP_PHOTO: i32 = 4;

    const WM_TRAYICON: u32 = WM_USER + 42;
    const MENU_DAILY_REPORT: usize = 1000;
    const MENU_TOGGLE_ENABLED: usize = 1001;
    const MENU_TOGGLE_MUYU: usize = 1002;
    const MENU_TOGGLE_TYPING: usize = 1003;
    const MENU_TOGGLE_FS_PAUSE: usize = 1004;
    const MENU_TOGGLE_ROAM: usize = 1007;

    const MENU_BOWL_SILVER: usize = 1030;
    const MENU_BOWL_GOLD: usize = 1031;
    const MENU_BOWL_RGB: usize = 1032;
    const MENU_TOGGLE_HALO: usize = 1033;
    const MENU_TOGGLE_BABY: usize = 1006;

    const MENU_SNAP_PHOTO: usize = 1040;
    const MENU_ROAM_NOW: usize = 1041;
    const MENU_DEMO_SERVER_BUSY: usize = 1042;
    const MENU_DEMO_LUNCH: usize = 1022;
    const MENU_DEMO_OFFWORK: usize = 1023;

    const MENU_SIZE_SMALL: usize = 1010;
    const MENU_SIZE_MEDIUM: usize = 1011;
    const MENU_SIZE_LARGE: usize = 1012;
    const MENU_SKIN_FAT_FISH: usize = 1050;
    const MENU_SKIN_HAJIMI: usize = 1051;
    const MENU_SKIN_DRAGON_GIRL: usize = 1052;
    const MENU_OPEN_CONFIG: usize = 1020;
    const MENU_ABOUT: usize = 1021;
    const MENU_QUIT: usize = 1099;

    unsafe fn set_raw_input_registered(hwnd: HWND, enable: bool) {
        let (flags, target) = if enable {
            (RIDEV_INPUTSINK, hwnd)
        } else {
            (RIDEV_REMOVE, HWND::default())
        };
        let rids = [
            RAWINPUTDEVICE {
                usUsagePage: 0x01,
                usUsage: 0x02, // Mouse wheel
                dwFlags: flags,
                hwndTarget: target,
            },
            RAWINPUTDEVICE {
                usUsagePage: 0x01,
                usUsage: 0x06, // Privacy-safe keyboard cadence only
                dwFlags: flags,
                hwndTarget: target,
            },
        ];
        let _ = RegisterRawInputDevices(&rids, std::mem::size_of::<RAWINPUTDEVICE>() as u32);
    }

    unsafe fn create_overlay_dib(
        mem_dc: HDC,
        phys_sz: u32,
    ) -> (HBITMAP, HGDIOBJ, *mut std::ffi::c_void) {
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: phys_sz as i32,
                biHeight: -(phys_sz as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut dib_bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let hbitmap: HBITMAP =
            CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut dib_bits, None, 0)
                .expect("创建 DIBSection 失败");
        let old_obj = SelectObject(mem_dc, hbitmap);
        (hbitmap, old_obj, dib_bits)
    }

    unsafe fn append_str(
        menu: windows::Win32::UI::WindowsAndMessaging::HMENU,
        flags: windows::Win32::UI::WindowsAndMessaging::MENU_ITEM_FLAGS,
        id: usize,
        text: &str,
    ) {
        let w = to_wide_null(text);
        let _ = AppendMenuW(menu, flags, id, PCWSTR(w.as_ptr()));
    }

    unsafe fn show_tray_menu(hwnd: HWND) {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };

        let bonks = STAT_BONKS.load(Ordering::Relaxed);
        let keys = STAT_KEYS.load(Ordering::Relaxed);
        let rages = STAT_RAGES.load(Ordering::Relaxed);
        let fish_pct = STAT_FISH_PCT.load(Ordering::Relaxed);
        let enabled = ENABLED.load(Ordering::SeqCst);
        let muyu = MUYU_ENABLED.load(Ordering::SeqCst);
        let typing = TYPING_REACT.load(Ordering::SeqCst);
        let roam_on = ROAM_ENABLED.load(Ordering::SeqCst);
        let fs_pause = AUTO_PAUSE_FS.load(Ordering::SeqCst);
        let gold_unlocked = GOLDEN_UNLOCKED.load(Ordering::SeqCst);
        let rgb_unlocked = RGB_UNLOCKED.load(Ordering::SeqCst);
        let halo_unlocked = HALO_UNLOCKED.load(Ordering::SeqCst);
        let bowl_style = u32_to_bowl_style(ACTIVE_BOWL_STYLE.load(Ordering::SeqCst));
        let halo_on = USE_MERIT_HALO.load(Ordering::SeqCst);
        let baby_on = BABY_WHALE_ACTIVE.load(Ordering::Relaxed);
        let cur_sz = CURRENT_DISPLAY_SIZE.load(Ordering::Relaxed);

        let stat_line = format!(
            "今日功德: {}  |  今日打字: {}  |  今日惹怒: {} 次",
            bonks, keys, rages
        );
        append_str(menu, MF_STRING | MF_GRAYED, 0, &stat_line);
        let report_line = format!(
            "今日含鱼量: {}% 【{}】(点击查看搬砖日报)",
            fish_pct,
            fish_title_from_pct(fish_pct)
        );
        append_str(menu, MF_STRING, MENU_DAILY_REPORT, &report_line);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        let chk = |b: bool| if b { MF_CHECKED } else { MF_UNCHECKED };
        append_str(
            menu,
            MF_STRING | chk(enabled),
            MENU_TOGGLE_ENABLED,
            "启用桌宠光标 (Ctrl+Alt+M)",
        );
        append_str(
            menu,
            MF_STRING | chk(muyu),
            MENU_TOGGLE_MUYU,
            "赛博敲饭盆模式 (Ctrl+Alt+K)",
        );
        append_str(
            menu,
            MF_STRING | chk(typing),
            MENU_TOGGLE_TYPING,
            "打字节奏干饭联动",
        );
        append_str(
            menu,
            MF_STRING | chk(roam_on),
            MENU_TOGGLE_ROAM,
            "闲置 45s 跳上窗口顶边/任务栏溜达",
        );
        append_str(
            menu,
            MF_STRING | chk(fs_pause),
            MENU_TOGGLE_FS_PAUSE,
            "全屏视频/游戏自动暂停",
        );

        let builtins = BuiltinSkin::available();
        if !builtins.is_empty() {
            let active_skin = BuiltinSkin::from_u32(ACTIVE_BUILTIN_SKIN.load(Ordering::Relaxed));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            for b in builtins {
                let menu_id = match b {
                    BuiltinSkin::FatFish => MENU_SKIN_FAT_FISH,
                    BuiltinSkin::Hajimi => MENU_SKIN_HAJIMI,
                    BuiltinSkin::DragonGirl => MENU_SKIN_DRAGON_GIRL,
                };
                let label = format!("切换内置皮肤: {}", b.label());
                append_str(menu, MF_STRING | chk(active_skin == Some(b)), menu_id, &label);
            }
        }

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        append_str(
            menu,
            MF_STRING | chk(bowl_style == BowlStyle::Silver),
            MENU_BOWL_SILVER,
            "铁盆外观: 原版不锈钢饭盆",
        );
        if gold_unlocked {
            append_str(
                menu,
                MF_STRING | chk(bowl_style == BowlStyle::Gold24k),
                MENU_BOWL_GOLD,
                "铁盆外观: 24K 镀金传说铁盆 (已解锁)",
            );
        } else {
            let lock_txt = format!(
                "铁盆外观: 24K 镀金铁盆 ({}/{})",
                bonks.min(GOLDEN_BOWL_UNLOCK_BONKS),
                GOLDEN_BOWL_UNLOCK_BONKS
            );
            append_str(menu, MF_STRING | MF_GRAYED, 0, &lock_txt);
        }
        if rgb_unlocked {
            append_str(
                menu,
                MF_STRING | chk(bowl_style == BowlStyle::CyberRgb),
                MENU_BOWL_RGB,
                "铁盆外观: 赛博 RGB 霓虹幻彩盆 (已解锁)",
            );
        } else {
            let lock_txt = format!(
                "铁盆外观: 赛博 RGB 霓虹盆 ({}/{})",
                bonks.min(RGB_BOWL_UNLOCK_BONKS),
                RGB_BOWL_UNLOCK_BONKS
            );
            append_str(menu, MF_STRING | MF_GRAYED, 0, &lock_txt);
        }
        if halo_unlocked {
            append_str(
                menu,
                MF_STRING | chk(halo_on),
                MENU_TOGGLE_HALO,
                "功德圆满: 脑后旋转金光佛轮 (已解锁)",
            );
        } else {
            let lock_txt = format!(
                "功德圆满: 旋转金光佛轮 ({}/{})",
                bonks.min(MERIT_HALO_UNLOCK_BONKS),
                MERIT_HALO_UNLOCK_BONKS
            );
            append_str(menu, MF_STRING | MF_GRAYED, 0, &lock_txt);
        }
        append_str(
            menu,
            MF_STRING | chk(baby_on),
            MENU_TOGGLE_BABY,
            "幼态过重: 幼态变身 (中键 / 原地画圈)",
        );

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        append_str(
            menu,
            MF_STRING,
            MENU_SNAP_PHOTO,
            "抓拍「违规证件照」到剪贴板 (Ctrl+Alt+P)",
        );
        append_str(
            menu,
            MF_STRING,
            MENU_ROAM_NOW,
            "互动: 立即跳上当前窗口顶边溜达",
        );
        append_str(
            menu,
            MF_STRING,
            MENU_DEMO_SERVER_BUSY,
            "彩蛋: 触发「服务器繁忙」过载 (敲盆重启)",
        );
        append_str(
            menu,
            MF_STRING,
            MENU_DEMO_LUNCH,
            "演示: 11:29 开饭倒计时 (5s)",
        );
        append_str(
            menu,
            MF_STRING,
            MENU_DEMO_OFFWORK,
            "演示: 17:29 下班打卡含鱼量播报 (5s)",
        );

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        append_str(
            menu,
            MF_STRING | chk(cur_sz <= 128),
            MENU_SIZE_SMALL,
            "角色尺寸: 小 (120px)",
        );
        append_str(
            menu,
            MF_STRING | chk(cur_sz > 128 && cur_sz < 170),
            MENU_SIZE_MEDIUM,
            "角色尺寸: 中 (152px)",
        );
        append_str(
            menu,
            MF_STRING | chk(cur_sz >= 170),
            MENU_SIZE_LARGE,
            "角色尺寸: 大 (188px)",
        );

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        append_str(menu, MF_STRING, MENU_OPEN_CONFIG, "打开配置目录 (自定义飘字)");
        append_str(menu, MF_STRING, MENU_ABOUT, "玩法与彩蛋全图鉴");
        append_str(
            menu,
            MF_STRING,
            MENU_QUIT,
            "安全退出并还原鼠标 (Ctrl+Alt+Q)",
        );

        // TrackPopupMenu runs a modal Win32 message loop that blocks our main render loop;
        // always restore native OS cursor before entering so the menu cursor is never invisible!
        restore_system_cursors_global();
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);

        match cmd.0 as usize {
            MENU_DAILY_REPORT => {
                PENDING_SHOW_REPORT.store(true, Ordering::SeqCst);
            }
            MENU_TOGGLE_ENABLED => {
                let prev = ENABLED.load(Ordering::SeqCst);
                ENABLED.store(!prev, Ordering::SeqCst);
            }
            MENU_TOGGLE_MUYU => {
                let prev = MUYU_ENABLED.load(Ordering::SeqCst);
                MUYU_ENABLED.store(!prev, Ordering::SeqCst);
            }
            MENU_TOGGLE_TYPING => {
                let prev = TYPING_REACT.load(Ordering::SeqCst);
                TYPING_REACT.store(!prev, Ordering::SeqCst);
                PROFILE_DIRTY.store(true, Ordering::Relaxed);
            }
            MENU_TOGGLE_ROAM => {
                let prev = ROAM_ENABLED.load(Ordering::SeqCst);
                ROAM_ENABLED.store(!prev, Ordering::SeqCst);
                PROFILE_DIRTY.store(true, Ordering::Relaxed);
            }
            MENU_TOGGLE_FS_PAUSE => {
                let prev = AUTO_PAUSE_FS.load(Ordering::SeqCst);
                AUTO_PAUSE_FS.store(!prev, Ordering::SeqCst);
            }
            MENU_BOWL_SILVER => {
                ACTIVE_BOWL_STYLE.store(bowl_style_to_u32(BowlStyle::Silver), Ordering::SeqCst);
                PROFILE_DIRTY.store(true, Ordering::Relaxed);
            }
            MENU_BOWL_GOLD => {
                if GOLDEN_UNLOCKED.load(Ordering::SeqCst) {
                    ACTIVE_BOWL_STYLE
                        .store(bowl_style_to_u32(BowlStyle::Gold24k), Ordering::SeqCst);
                    PROFILE_DIRTY.store(true, Ordering::Relaxed);
                }
            }
            MENU_BOWL_RGB => {
                if RGB_UNLOCKED.load(Ordering::SeqCst) {
                    ACTIVE_BOWL_STYLE
                        .store(bowl_style_to_u32(BowlStyle::CyberRgb), Ordering::SeqCst);
                    PROFILE_DIRTY.store(true, Ordering::Relaxed);
                }
            }
            MENU_TOGGLE_HALO => {
                if HALO_UNLOCKED.load(Ordering::SeqCst) {
                    let prev = USE_MERIT_HALO.load(Ordering::SeqCst);
                    USE_MERIT_HALO.store(!prev, Ordering::SeqCst);
                    PROFILE_DIRTY.store(true, Ordering::Relaxed);
                }
            }
            MENU_TOGGLE_BABY => {
                PENDING_TOGGLE_BABY.store(true, Ordering::SeqCst);
            }
            MENU_SNAP_PHOTO => {
                PENDING_SNAP_PHOTO.store(true, Ordering::SeqCst);
            }
            MENU_ROAM_NOW => {
                PENDING_ROAM_NOW.store(true, Ordering::SeqCst);
            }
            MENU_DEMO_SERVER_BUSY => {
                PENDING_SERVER_BUSY.store(true, Ordering::SeqCst);
            }
            MENU_DEMO_LUNCH => {
                PENDING_DEMO_ALERT.store(1, Ordering::SeqCst);
            }
            MENU_DEMO_OFFWORK => {
                PENDING_DEMO_ALERT.store(2, Ordering::SeqCst);
            }
            MENU_SIZE_SMALL => {
                PENDING_SIZE_CHANGE.store(120, Ordering::SeqCst);
            }
            MENU_SIZE_MEDIUM => {
                PENDING_SIZE_CHANGE.store(152, Ordering::SeqCst);
            }
            MENU_SIZE_LARGE => {
                PENDING_SIZE_CHANGE.store(188, Ordering::SeqCst);
            }
            MENU_SKIN_FAT_FISH => {
                PENDING_SKIN_CHANGE.store(BuiltinSkin::FatFish.to_u32(), Ordering::SeqCst);
            }
            MENU_SKIN_HAJIMI => {
                PENDING_SKIN_CHANGE.store(BuiltinSkin::Hajimi.to_u32(), Ordering::SeqCst);
            }
            MENU_SKIN_DRAGON_GIRL => {
                PENDING_SKIN_CHANGE.store(BuiltinSkin::DragonGirl.to_u32(), Ordering::SeqCst);
            }
            MENU_OPEN_CONFIG => {
                open_config_folder_in_explorer();
            }
            MENU_ABOUT => {
                show_info_box(
                    "DeepSeek 大肥鱼光标 - 玩法与彩蛋全图鉴",
                    "【赛博敲饭盆连招 & 三阶功德进化】\n\
                     • 第 1~5 下：轻松敲铁盆 + 功德 / 白饭 / Token / Bug -1\n\
                     • 第 6~9 下：大圆白眼 (O_O) → 飙委屈泪水 → 河豚气鼓鼓红温\n\
                     • 第 10 下：连跺 3 下脚 → 4.4倍高清铁盆砸屏 → 静默 3 秒转背赌气（点她回头吐舌「略略略！」）\n\
                     • 功德进化：100 击解锁「24K 金盆」｜500 击解锁「RGB 霓虹幻彩盆」｜1000 击解锁「旋转金光佛轮」\n\n\
                     【五大趣味彩蛋与物理剧场】\n\
                     • 服务器繁忙梗：手速狂飙打字/滚轮或系统卡顿转圈 2 秒，触发「⚠ 服务器繁忙，请稍后再试」冒烟宕机，敲一下铁盆即可物理重启！\n\
                     • 窗口顶边溜达：发呆满 45 秒自动跳到当前窗口标题栏（或任务栏顶边）散步、趴着偷看、梳头干饭；一动鼠标立刻吓一跳滑铲归位！\n\
                     • 违规证件照抓拍 (Ctrl+Alt+P)：随时定格当前滑稽表情，自动盖上红色违规章并写入剪贴板，直接在微信/飞书 Ctrl+V 斗图！\n\
                     • 甩鼠标晕船 & 边缘撞墙：左右狂甩鼠标自动放大 1.4 倍防丢并转圈冒金星「晕船啦~」；高速冲撞屏幕边框触发果冻回弹「咚！」\n\
                     • 幼态变身小蓝鲸：鼠标中键或原地画圈“撸头”变身小蓝鲸吐泡泡\n\n\
                     【安全快捷键】\n\
                     • Ctrl + Alt + M ：切回原生指针 / 恢复大肥鱼\n\
                     • Ctrl + Alt + K ：开关敲饭盆模式\n\
                     • Ctrl + Alt + P ：一键抓拍违规证件照到剪贴板\n\
                     • Ctrl + Alt + Q ：安全退出并还原原生鼠标",
                );
            }
            MENU_QUIT => {
                RUNNING.store(false, Ordering::SeqCst);
            }
            _ => {}
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_HOTKEY => {
                match wparam.0 as i32 {
                    HOTKEY_TOGGLE => {
                        let prev = ENABLED.load(Ordering::SeqCst);
                        ENABLED.store(!prev, Ordering::SeqCst);
                    }
                    HOTKEY_QUIT => {
                        RUNNING.store(false, Ordering::SeqCst);
                    }
                    HOTKEY_MUYU => {
                        let next = !MUYU_ENABLED.load(Ordering::SeqCst);
                        MUYU_ENABLED.store(next, Ordering::SeqCst);
                    }
                    HOTKEY_SNAP_PHOTO => {
                        PENDING_SNAP_PHOTO.store(true, Ordering::SeqCst);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_TRAYICON => {
                let ev = (lparam.0 & 0xFFFF) as u32;
                if ev == WM_RBUTTONUP {
                    show_tray_menu(hwnd);
                } else if ev == WM_LBUTTONDBLCLK {
                    let prev = ENABLED.load(Ordering::SeqCst);
                    ENABLED.store(!prev, Ordering::SeqCst);
                }
                LRESULT(0)
            }
            WM_INPUT => {
                if ENABLED.load(Ordering::Relaxed) {
                    let mut size = 0u32;
                    let hraw = HRAWINPUT(lparam.0 as *mut _);
                    let header_size = std::mem::size_of::<RAWINPUTHEADER>() as u32;
                    let _ = GetRawInputData(hraw, RID_INPUT, None, &mut size, header_size);
                    // Zero-heap stack buffer (`size_of::<RAWINPUT>()` is 48 bytes on x64 Windows)
                    let mut stack_buf = [0u8; 80];
                    if size > 0 && (size as usize) <= stack_buf.len() {
                        if GetRawInputData(
                            hraw,
                            RID_INPUT,
                            Some(stack_buf.as_mut_ptr() as *mut _),
                            &mut size,
                            header_size,
                        ) != u32::MAX
                        {
                            let raw = &*(stack_buf.as_ptr() as *const RAWINPUT);
                            if raw.header.dwType == RIM_TYPEMOUSE.0 {
                                let mouse = raw.data.mouse;
                                if (mouse.Anonymous.Anonymous.usButtonFlags & RI_MOUSE_WHEEL as u16)
                                    != 0
                                {
                                    let delta =
                                        mouse.Anonymous.Anonymous.usButtonData as i16 as i32;
                                    PENDING_WHEEL.fetch_add(delta, Ordering::Relaxed);
                                }
                            } else if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
                                // Privacy-safe cadence counter ONLY: checks key-down bit, never reads keycode
                                let kb = raw.data.keyboard;
                                if (kb.Flags & 1) == 0 {
                                    PENDING_KEYS.fetch_add(1, Ordering::Relaxed);
                                }
                            }
                        }
                    }
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_DESTROY => {
                RUNNING.store(false, Ordering::SeqCst);
                LRESULT(0)
            }
            other => {
                let tb_msg = WM_TASKBAR_CREATED.load(Ordering::Relaxed);
                if tb_msg != 0 && other == tb_msg {
                    NEED_READD_TRAY.store(true, Ordering::Relaxed);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
    }

    unsafe {
        WM_TASKBAR_CREATED.store(
            RegisterWindowMessageW(w!("TaskbarCreated")),
            Ordering::Relaxed,
        );

        let hinstance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class_name = w!("MageCursorLayeredOverlay");

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance,
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let mut renderer =
            MageRenderer::new_with_custom_texts_and_dpi(&profile.custom_texts, current_dpi);
        let init_phys_sz = renderer.physical_size();

        let ex_style = WS_EX_LAYERED
            | WS_EX_TRANSPARENT
            | WS_EX_TOPMOST
            | WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE;

        let hwnd = CreateWindowExW(
            ex_style,
            class_name,
            w!("DeepSeek大肥鱼光标"),
            WS_POPUP,
            0,
            0,
            init_phys_sz as i32,
            init_phys_sz as i32,
            None,
            None,
            hinstance,
            None,
        )
        .expect("创建透明置顶窗口失败");

        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);

        // Initialize atomic UI state from today's daily counters (auto-reset every day at 00:00)
        STAT_BONKS.store(profile.daily_bonks, Ordering::Relaxed);
        STAT_KEYS.store(profile.daily_keystrokes, Ordering::Relaxed);
        STAT_RAGES.store(profile.daily_rages, Ordering::Relaxed);
        STAT_FISH_PCT.store(profile.daily_fish_percent(), Ordering::Relaxed);
        GOLDEN_UNLOCKED.store(profile.golden_bowl_unlocked, Ordering::SeqCst);
        RGB_UNLOCKED.store(profile.rgb_bowl_unlocked, Ordering::SeqCst);
        HALO_UNLOCKED.store(profile.merit_halo_unlocked, Ordering::SeqCst);
        ACTIVE_BOWL_STYLE.store(
            bowl_style_to_u32(profile.active_bowl_style()),
            Ordering::SeqCst,
        );
        USE_MERIT_HALO.store(
            profile.merit_halo_unlocked && profile.use_merit_halo,
            Ordering::SeqCst,
        );
        TYPING_REACT.store(profile.typing_react_enabled, Ordering::SeqCst);
        ROAM_ENABLED.store(profile.roam_enabled, Ordering::SeqCst);
        AUTO_PAUSE_FS.store(opts.auto_pause_fullscreen, Ordering::SeqCst);
        CURRENT_DISPLAY_SIZE.store(skin.display_size, Ordering::Relaxed);
        ACTIVE_BUILTIN_SKIN.store(
            active_builtin.map(|b| b.to_u32()).unwrap_or(0),
            Ordering::Relaxed,
        );

        let mut custom_hicon = create_tray_icon_from_skin(&skin);
        let tray_hicon =
            custom_hicon.unwrap_or_else(|| LoadIconW(None, IDI_APPLICATION).unwrap_or_default());
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAYICON,
            hIcon: tray_hicon,
            ..Default::default()
        };
        let tip = format!(
            "{}（右键切皮肤 / Ctrl+Alt+P 抓拍证件照）",
            active_builtin
                .map(|b| b.label())
                .unwrap_or(skin.manifest.name.as_str())
        );
        for (dst, ch) in nid.szTip.iter_mut().zip(tip.encode_utf16()) {
            *dst = ch;
        }
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);

        let mods = HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0);
        let _ = RegisterHotKey(hwnd, HOTKEY_TOGGLE, mods, b'M' as u32);
        let _ = RegisterHotKey(hwnd, HOTKEY_QUIT, mods, b'Q' as u32);
        let _ = RegisterHotKey(hwnd, HOTKEY_MUYU, mods, b'K' as u32);
        let _ = RegisterHotKey(hwnd, HOTKEY_SNAP_PHOTO, mods, b'P' as u32);

        set_raw_input_registered(hwnd, true);
        let mut raw_input_active = true;

        let screen_dc = GetDC(None);
        let mem_dc: HDC = CreateCompatibleDC(screen_dc);
        let (mut hbitmap, mut old_obj, mut dib_bits) = create_overlay_dib(mem_dc, init_phys_sz);

        let mut cursor_guard = SystemCursorGuard::new();
        if opts.hide_os_cursor {
            cursor_guard.hide_system_cursors();
        }

        let mut layer_specs: Vec<_> = skin.layers.iter().map(|l| l.spec.clone()).collect();
        let has_bowl = layer_specs.iter().any(|l| l.role == LayerRole::Bowl);
        MUYU_ENABLED.store(opts.muyu_mode && has_bowl, Ordering::SeqCst);

        let mut focus_tracker = FocusTracker::new();
        let mut engine = MageEngineState::new(layer_specs.len());
        engine.muyu_mode = opts.muyu_mode && has_bowl;
        engine.custom_text_count = renderer.custom_text_count();
        engine.merit_count = profile.daily_bonks;
        engine.bowl_style = profile.active_bowl_style();
        engine.use_golden_bowl = engine.bowl_style == BowlStyle::Gold24k;
        engine.use_merit_halo = USE_MERIT_HALO.load(Ordering::SeqCst);
        engine.daily_fish_pct = profile.daily_fish_percent();
        engine.typing_react_enabled = TYPING_REACT.load(Ordering::SeqCst);
        engine.roam_enabled = ROAM_ENABLED.load(Ordering::SeqCst);
        engine.has_side_walk_frames =
            skin.peek_poses.contains_key("walk_1") && skin.peek_poses.contains_key("walk_2");
        engine.has_side_walk_3 = skin.peek_poses.contains_key("walk_3");
        engine.has_side_walk_4 = skin.peek_poses.contains_key("walk_4");
        let mut current_mon_bounds = init_mon_bounds;
        let mut current_roam_rail = query_roam_perch_rail(hwnd.0 as isize);
        engine.set_environment(current_dpi, current_mon_bounds, current_roam_rail);
        update_bowl_top_offset(&mut engine, &skin, &layer_specs);

        let mut last_tick = Instant::now();
        let mut fast_env_tick = Instant::now();
        let mut occ_check_tick = Instant::now();
        let mut context_check_tick = Instant::now();
        let mut topmost_keepalive_tick = Instant::now();
        let mut save_tick = Instant::now();
        let mut paused_by_fullscreen = false;
        let mut occluded_by_uac = false;
        let mut occlusion_hold_timer: f32 = 0.0;
        let mut last_occ_pos: (i32, i32) = (i32::MIN, i32::MIN);
        let mut overlay_visible = true;
        let mut current_app_ctx = AppContext::Normal;
        let mut current_late_night = is_late_night();
        let mut current_today = local_ymd_string();
        let mut current_schedule = detect_schedule_alert();
        let mut msg = MSG::default();

        while RUNNING.load(Ordering::SeqCst) {
            let frame_start = Instant::now();

            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            // Re-add tray icon automatically if Windows Explorer restarted
            if NEED_READD_TRAY.swap(false, Ordering::Relaxed) {
                let _ = Shell_NotifyIconW(NIM_ADD, &nid);
            }

            if PENDING_SHOW_REPORT.swap(false, Ordering::SeqCst) {
                profile.ensure_today(&current_today);
                let report = profile.format_daily_report();
                show_info_box("DeepSeek 大肥鱼 - 今日搬砖与含鱼量日报", &report);
            }

            // Hot-switch built-in skin from tray menu (FatFish / Hajimi / DragonGirl)
            let req_skin_u32 = PENDING_SKIN_CHANGE.swap(0, Ordering::SeqCst);
            if let Some(target_builtin) = BuiltinSkin::from_u32(req_skin_u32) {
                if let Ok(reloaded) = LoadedSkin::load_builtin_with_dpi(
                    target_builtin,
                    Some(skin.display_size),
                    current_dpi,
                ) {
                    opts.skin_dir = None;
                    opts.builtin_skin = Some(target_builtin);
                    ACTIVE_BUILTIN_SKIN.store(target_builtin.to_u32(), Ordering::Relaxed);
                    skin = reloaded;
                    layer_specs = skin.layers.iter().map(|l| l.spec.clone()).collect();
                    engine.has_side_walk_frames = skin.peek_poses.contains_key("walk_1")
                        && skin.peek_poses.contains_key("walk_2");
                    engine.has_side_walk_3 = skin.peek_poses.contains_key("walk_3");
                    engine.has_side_walk_4 = skin.peek_poses.contains_key("walk_4");
                    update_bowl_top_offset(&mut engine, &skin, &layer_specs);
                    if let Some(new_icon) = create_tray_icon_from_skin(&skin) {
                        let old_icon = custom_hicon.replace(new_icon);
                        nid.hIcon = new_icon;
                        nid.szTip.fill(0);
                        let new_tip = format!(
                            "{}（右键切皮肤 / Ctrl+Alt+P 抓拍证件照）",
                            target_builtin.label()
                        );
                        for (dst, ch) in nid.szTip.iter_mut().zip(new_tip.encode_utf16()) {
                            *dst = ch;
                        }
                        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
                        if let Some(old) = old_icon {
                            let _ = DestroyIcon(old);
                        }
                    }
                    profile.selected_skin = Some(target_builtin.id().to_string());
                    profile.save();
                }
            }

            // Hot-reload display size from tray menu (Small / Medium / Large)
            let new_sz = PENDING_SIZE_CHANGE.swap(0, Ordering::SeqCst);
            if new_sz > 0 {
                let mut reload_opts = opts.clone();
                reload_opts.display_size = Some(new_sz);
                if let Ok((reloaded, _)) = load_skin_from_options(&reload_opts, current_dpi) {
                    skin = reloaded;
                    layer_specs = skin.layers.iter().map(|l| l.spec.clone()).collect();
                    engine.has_side_walk_frames = skin.peek_poses.contains_key("walk_1")
                        && skin.peek_poses.contains_key("walk_2");
                    engine.has_side_walk_3 = skin.peek_poses.contains_key("walk_3");
                    engine.has_side_walk_4 = skin.peek_poses.contains_key("walk_4");
                    update_bowl_top_offset(&mut engine, &skin, &layer_specs);
                    CURRENT_DISPLAY_SIZE.store(skin.display_size, Ordering::Relaxed);
                    profile.display_size = skin.display_size;
                    PROFILE_DIRTY.store(true, Ordering::Relaxed);
                }
            }

            let demo_req = PENDING_DEMO_ALERT.swap(0, Ordering::SeqCst);
            if demo_req == 1 {
                engine.demo_is_lunch = true;
                engine.demo_countdown_timer = 9.0;
            } else if demo_req == 2 {
                engine.demo_is_lunch = false;
                engine.demo_countdown_timer = 9.0;
            }
            if PENDING_TOGGLE_BABY.swap(false, Ordering::SeqCst) {
                engine.toggle_baby_whale();
            }
            if PENDING_ROAM_NOW.swap(false, Ordering::SeqCst) {
                current_roam_rail = query_roam_perch_rail(hwnd.0 as isize);
                engine.set_environment(current_dpi, current_mon_bounds, current_roam_rail);
                engine.trigger_roam_now(true);
            }
            if PENDING_SERVER_BUSY.swap(false, Ordering::SeqCst) {
                engine.trigger_server_busy();
            }

            // 250ms clock and per-monitor DPI check
            if fast_env_tick.elapsed() >= Duration::from_millis(250) {
                fast_env_tick = Instant::now();
                current_schedule = detect_schedule_alert();
                let (cx_chk, cy_chk) = poll_cursor_pos();
                let (mon_dpi, mon_bounds) = query_monitor_dpi_and_bounds(cx_chk, cy_chk);
                current_mon_bounds = mon_bounds;
                if (mon_dpi - current_dpi).abs() > 0.02 {
                    current_dpi = mon_dpi;
                    let mut reload_opts = opts.clone();
                    reload_opts.display_size = Some(skin.display_size);
                    if let Ok((reloaded, _)) = load_skin_from_options(&reload_opts, current_dpi) {
                        skin = reloaded;
                        layer_specs = skin.layers.iter().map(|l| l.spec.clone()).collect();
                        engine.has_side_walk_frames = skin.peek_poses.contains_key("walk_1")
                            && skin.peek_poses.contains_key("walk_2");
                        engine.has_side_walk_3 = skin.peek_poses.contains_key("walk_3");
                        engine.has_side_walk_4 = skin.peek_poses.contains_key("walk_4");
                        update_bowl_top_offset(&mut engine, &skin, &layer_specs);
                    }
                    if renderer.set_dpi_scale(current_dpi) {
                        SelectObject(mem_dc, old_obj);
                        let _ = DeleteObject(hbitmap);
                        let (nh, no, nb) = create_overlay_dib(mem_dc, renderer.physical_size());
                        hbitmap = nh;
                        old_obj = no;
                        dib_bits = nb;
                    }
                }
                engine.set_environment(current_dpi, current_mon_bounds, current_roam_rail);
            }

            // 1.2s low-frequency foreground app, fullscreen, roam-rail & daily slacking sampler
            if context_check_tick.elapsed() >= Duration::from_millis(1200) {
                context_check_tick = Instant::now();
                paused_by_fullscreen = if AUTO_PAUSE_FS.load(Ordering::SeqCst) {
                    is_foreground_fullscreen(hwnd.0 as isize)
                } else {
                    false
                };
                current_app_ctx = detect_foreground_context();
                current_late_night = is_late_night();
                current_today = local_ymd_string();
                let prev_date = profile.daily_date.clone();
                profile.ensure_today(&current_today);
                if profile.daily_date != prev_date {
                    // Midnight rollover -> reset all displayed daily counters cleanly to 0!
                    STAT_BONKS.store(0, Ordering::Relaxed);
                    STAT_KEYS.store(0, Ordering::Relaxed);
                    STAT_RAGES.store(0, Ordering::Relaxed);
                    STAT_FISH_PCT.store(50, Ordering::Relaxed);
                    engine.daily_fish_pct = 50;
                    engine.merit_count = 0;
                    PROFILE_DIRTY.store(true, Ordering::Relaxed);
                }
                current_roam_rail = query_roam_perch_rail(hwnd.0 as isize);
                engine.set_environment(current_dpi, current_mon_bounds, current_roam_rail);

                if ENABLED.load(Ordering::Relaxed) && !paused_by_fullscreen {
                    // Only count active daytime work/slacking; stop accruing slacking points when AFK >= 120s!
                    let is_coding = current_app_ctx == AppContext::Coding && engine.idle_time < 30.0;
                    let is_slacking = engine.idle_time < 120.0
                        && (engine.is_detached_roaming()
                            || matches!(current_app_ctx, AppContext::Chat | AppContext::Browser)
                            || engine.idle_time >= 20.0);
                    if is_coding || is_slacking {
                        profile.record_context_sample(is_coding, is_slacking, &current_today);
                        let pct = profile.daily_fish_percent();
                        STAT_FISH_PCT.store(pct, Ordering::Relaxed);
                        engine.daily_fish_pct = pct;
                        PROFILE_DIRTY.store(true, Ordering::Relaxed);
                    }
                }
            }

            let active = ENABLED.load(Ordering::SeqCst) && !paused_by_fullscreen;
            if active != raw_input_active {
                set_raw_input_registered(hwnd, active);
                raw_input_active = active;
                let _ = PENDING_WHEEL.swap(0, Ordering::Relaxed);
                let _ = PENDING_KEYS.swap(0, Ordering::Relaxed);
            }

            if active {
                if !overlay_visible {
                    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    overlay_visible = true;
                }

                let dt = (frame_start - last_tick).as_secs_f32().clamp(0.001, 0.05);
                last_tick = frame_start;

                let (cx, cy) = poll_cursor_pos();
                let (left_down, right_down, middle_down) = poll_mouse_buttons();
                let wheel_raw = PENDING_WHEEL.swap(0, Ordering::Relaxed);
                let keys_raw = PENDING_KEYS.swap(0, Ordering::Relaxed);
                let os_cursor = cursor_guard.detect_cursor_kind();
                let focus_pos =
                    focus_tracker.poll_focus(keys_raw > 0 || engine.typing_active_timer > 0.0);

                engine.muyu_mode = MUYU_ENABLED.load(Ordering::SeqCst);
                engine.typing_react_enabled = TYPING_REACT.load(Ordering::SeqCst);
                engine.roam_enabled = ROAM_ENABLED.load(Ordering::SeqCst);
                engine.bowl_style = u32_to_bowl_style(ACTIVE_BOWL_STYLE.load(Ordering::SeqCst));
                engine.use_golden_bowl = engine.bowl_style == BowlStyle::Gold24k;
                engine.use_merit_halo = USE_MERIT_HALO.load(Ordering::SeqCst);

                engine.update(
                    &InputSnapshot {
                        cursor_x: cx,
                        cursor_y: cy,
                        left_down,
                        right_down,
                        middle_down,
                        scroll_delta: (wheel_raw as f32) / 120.0,
                        os_cursor,
                        keystrokes: keys_raw,
                        app_context: current_app_ctx,
                        is_late_night: current_late_night,
                        schedule_alert: current_schedule,
                        focus_pos,
                    },
                    &layer_specs,
                    dt,
                );
                BABY_WHALE_ACTIVE.store(engine.baby_whale_mode, Ordering::Relaxed);

                let any_mouse_down = left_down || right_down || middle_down;

                // Zero-lag higher-Z-Band / higher-Z-order occlusion check (Taskbar, Taskbar Thumbnail
                // Preview, Start Menu, Tray Overflow, Alt+Tab, Task Manager, UAC, etc.):
                // COMPLETELY FROZEN while any mouse button is held down so we NEVER call
                // `SPI_SETCURSORS` / `SetSystemCursor` / `SetWindowPos` in the middle of an active
                // Explorer OLE file drag-and-drop (`DoDragDrop`) or window resize/move!
                if !any_mouse_down {
                    if (cx, cy) != last_occ_pos
                        || occ_check_tick.elapsed() >= Duration::from_millis(80)
                    {
                        last_occ_pos = (cx, cy);
                        occ_check_tick = frame_start;
                        occluded_by_uac = is_cursor_occluded_by_uac_topmost(
                            hwnd.0 as isize,
                            cx,
                            cy,
                            current_dpi,
                        );
                    }
                    if occluded_by_uac {
                        occlusion_hold_timer = 0.14;
                    } else if occlusion_hold_timer > 0.0 {
                        occlusion_hold_timer = (occlusion_hold_timer - dt).max(0.0);
                    }
                }
                let effective_occluded = occluded_by_uac || occlusion_hold_timer > 0.0;

                // Safe OS cursor visibility: never mutate global system cursor tables mid-click/mid-drag!
                if !any_mouse_down {
                    let should_hide_os = opts.hide_os_cursor
                        && !engine.is_detached_roaming()
                        && !effective_occluded;
                    if should_hide_os && !cursor_guard.is_hidden() {
                        cursor_guard.hide_system_cursors();
                    } else if !should_hide_os && cursor_guard.is_hidden() {
                        cursor_guard.restore_system_cursors();
                    }
                }

                // Persist stats & handle 100 / 500 / 1000-bonk milestone unlocks!
                let is_coding = current_app_ctx == AppContext::Coding;
                if engine.bonk_recorded_this_frame {
                    let (u_gold, u_rgb, u_halo) = profile.record_bonk(is_coding, &current_today);
                    STAT_BONKS.store(profile.daily_bonks, Ordering::Relaxed);
                    let pct = profile.daily_fish_percent();
                    STAT_FISH_PCT.store(pct, Ordering::Relaxed);
                    engine.daily_fish_pct = pct;
                    PROFILE_DIRTY.store(true, Ordering::Relaxed);

                    if u_gold {
                        GOLDEN_UNLOCKED.store(true, Ordering::SeqCst);
                        ACTIVE_BOWL_STYLE
                            .store(bowl_style_to_u32(BowlStyle::Gold24k), Ordering::SeqCst);
                        engine.trigger_golden_bowl_unlock_celebration();
                    }
                    if u_rgb {
                        RGB_UNLOCKED.store(true, Ordering::SeqCst);
                        ACTIVE_BOWL_STYLE
                            .store(bowl_style_to_u32(BowlStyle::CyberRgb), Ordering::SeqCst);
                        engine.trigger_rgb_bowl_unlock_celebration();
                    }
                    if u_halo {
                        HALO_UNLOCKED.store(true, Ordering::SeqCst);
                        USE_MERIT_HALO.store(true, Ordering::SeqCst);
                        engine.trigger_merit_halo_unlock_celebration();
                    }
                }
                if engine.rage_recorded_this_frame {
                    profile.record_rage(&current_today);
                    STAT_RAGES.store(profile.daily_rages, Ordering::Relaxed);
                    PROFILE_DIRTY.store(true, Ordering::Relaxed);
                }
                if keys_raw > 0 {
                    profile.record_keystrokes(keys_raw as u64, is_coding, &current_today);
                    STAT_KEYS.store(profile.daily_keystrokes, Ordering::Relaxed);
                    let pct = profile.daily_fish_percent();
                    STAT_FISH_PCT.store(pct, Ordering::Relaxed);
                    engine.daily_fish_pct = pct;
                    PROFILE_DIRTY.store(true, Ordering::Relaxed);
                }

                // Handle `Ctrl+Alt+P` / tray ID-Photo Compliance Meme Card snapshot to clipboard!
                if PENDING_SNAP_PHOTO.swap(false, Ordering::SeqCst) {
                    let _ = renderer.render(&skin, &engine);
                    let (stamp_text, is_pass, is_red_bg) = engine.compliance_verdict();
                    let pct = profile.daily_fish_percent();
                    let line1 = format!(
                        "今日功德: {}  |  今日击键: {}  |  今日惹怒: {} 次",
                        profile.daily_bonks, profile.daily_keystrokes, profile.daily_rages
                    );
                    let line2 = format!(
                        "今日含鱼量: {}% ({})  •  DeepSeek 大肥鱼实时抓拍",
                        pct,
                        fish_title_from_pct(pct)
                    );
                    let _ = copy_id_photo_card_to_clipboard(
                        renderer.pixmap(),
                        stamp_text,
                        is_pass,
                        is_red_bg,
                        &line1,
                        &line2,
                    );
                    engine.trigger_photo_shutter();
                }

                let bgra = renderer.render(&skin, &engine);
                if !dib_bits.is_null() {
                    std::ptr::copy_nonoverlapping(bgra.as_ptr(), dib_bits as *mut u8, bgra.len());
                }

                let (anchor_screen_x, anchor_screen_y) = engine.effective_anchor_screen_pos(cx, cy);
                let (phys_ax, phys_ay) = renderer.physical_anchor();
                let phys_sz = renderer.physical_size() as i32;
                let win_pos = POINT {
                    x: anchor_screen_x - phys_ax,
                    y: anchor_screen_y - phys_ay,
                };
                let win_size = SIZE {
                    cx: phys_sz,
                    cy: phys_sz,
                };
                let src_pt = POINT { x: 0, y: 0 };
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };

                let _ = UpdateLayeredWindow(
                    hwnd,
                    screen_dc,
                    Some(&win_pos),
                    Some(&win_size),
                    mem_dc,
                    Some(&src_pt),
                    COLORREF(0),
                    Some(&blend),
                    ULW_ALPHA,
                );

                // Low-frequency 2.0s topmost Z-order keepalive (skipped during active mouse drag!)
                if !any_mouse_down && topmost_keepalive_tick.elapsed() >= Duration::from_secs(2) {
                    topmost_keepalive_tick = Instant::now();
                    let _ = SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }

                let target_fps = engine.recommended_fps(opts.fps);
                let budget = Duration::from_secs_f64(1.0 / target_fps.max(15) as f64);
                let spent = frame_start.elapsed();
                if spent < budget {
                    std::thread::sleep(budget - spent);
                }
            } else {
                if cursor_guard.is_hidden() {
                    cursor_guard.restore_system_cursors();
                }
                if overlay_visible {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    overlay_visible = false;
                }
                last_tick = Instant::now();
                // Zero-CPU blocking wait while paused/disabled (wakes instantly on any hotkey or tray message)
                let _ = MsgWaitForMultipleObjects(None, false, 240, QS_ALLINPUT);
            }

            if save_tick.elapsed() >= Duration::from_secs(10)
                && PROFILE_DIRTY.swap(false, Ordering::Relaxed)
            {
                save_tick = Instant::now();
                profile.typing_react_enabled = TYPING_REACT.load(Ordering::SeqCst);
                profile.roam_enabled = ROAM_ENABLED.load(Ordering::SeqCst);
                profile.set_bowl_style(u32_to_bowl_style(
                    ACTIVE_BOWL_STYLE.load(Ordering::SeqCst),
                ));
                profile.use_merit_halo = USE_MERIT_HALO.load(Ordering::SeqCst);
                profile.save();
            }
        }

        // Clean shutdown: flush profile, remove tray icon, release mutex & guarantee cursor restore
        profile.typing_react_enabled = TYPING_REACT.load(Ordering::SeqCst);
        profile.roam_enabled = ROAM_ENABLED.load(Ordering::SeqCst);
        profile.set_bowl_style(u32_to_bowl_style(ACTIVE_BOWL_STYLE.load(Ordering::SeqCst)));
        profile.use_merit_halo = USE_MERIT_HALO.load(Ordering::SeqCst);
        profile.save();

        if raw_input_active {
            set_raw_input_registered(hwnd, false);
        }
        cursor_guard.restore_system_cursors();
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        if let Some(hicon) = custom_hicon {
            let _ = DestroyIcon(hicon);
        }
        let _ = UnregisterHotKey(hwnd, HOTKEY_TOGGLE);
        let _ = UnregisterHotKey(hwnd, HOTKEY_QUIT);
        let _ = UnregisterHotKey(hwnd, HOTKEY_MUYU);
        let _ = UnregisterHotKey(hwnd, HOTKEY_SNAP_PHOTO);
        SelectObject(mem_dc, old_obj);
        let _ = DeleteObject(hbitmap);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);
        let _ = DestroyWindow(hwnd);
        if !instance_mutex.0.is_null() {
            let _ = CloseHandle(instance_mutex);
        }
    }
}

fn update_bowl_top_offset(
    engine: &mut MageEngineState,
    skin: &LoadedSkin,
    layer_specs: &[mage_cursor::skin::LayerSpec],
) {
    engine.feet_offset_y = (0.918 - skin.manifest.hotspot[1]) * skin.display_size as f32;
    if let Some(bowl_spec) = layer_specs.iter().find(|l| l.role == LayerRole::Bowl) {
        let bx = (bowl_spec.pivot[0] - skin.manifest.hotspot[0]) * skin.display_size as f32;
        let by =
            ((bowl_spec.pivot[1] - 0.14) - skin.manifest.hotspot[1]) * skin.display_size as f32;
        engine.bowl_top_offset = [bx, by];
    }
}

fn load_skin_from_options(
    opts: &CliOptions,
    dpi_scale: f32,
) -> Result<(LoadedSkin, Option<BuiltinSkin>), String> {
    if let Some(ref dir) = opts.skin_dir {
        let skin = LoadedSkin::load_with_dpi(dir, opts.display_size, dpi_scale)?;
        return Ok((skin, None));
    }

    if let Some(builtin) = opts.builtin_skin {
        if builtin.is_embedded() {
            let skin = LoadedSkin::load_builtin_with_dpi(builtin, opts.display_size, dpi_scale)?;
            return Ok((skin, Some(builtin)));
        }
        let ext = PathBuf::from("assets").join(builtin.id());
        if ext.join("manifest.json").exists() {
            let skin = LoadedSkin::load_with_dpi(&ext, opts.display_size, dpi_scale)?;
            return Ok((skin, None));
        }
        return Err(format!(
            "皮肤 `{}` 未内嵌在当前 exe 中，且未找到外部目录 {}",
            builtin.id(),
            ext.display()
        ));
    }

    if let Some(default_builtin) = BuiltinSkin::available().into_iter().next() {
        let skin =
            LoadedSkin::load_builtin_with_dpi(default_builtin, opts.display_size, dpi_scale)?;
        return Ok((skin, Some(default_builtin)));
    }

    for candidate in [
        "assets/fat_fish",
        "assets/hajimi",
        "assets/dragon_girl",
        "assets/cat_mage",
        "assets/mage",
    ] {
        let p = PathBuf::from(candidate);
        if p.join("manifest.json").exists() {
            let skin = LoadedSkin::load_with_dpi(&p, opts.display_size, dpi_scale)?;
            return Ok((skin, None));
        }
    }

    let skin = LoadedSkin::load_with_dpi(&PathBuf::from("assets/fat_fish"), opts.display_size, dpi_scale)?;
    Ok((skin, None))
}

#[cfg(windows)]
fn acquire_single_instance_mutex() -> Result<windows::Win32::Foundation::HANDLE, ()> {
    use windows::core::w;
    use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::CreateMutexW;
    unsafe {
        let Ok(h) = CreateMutexW(
            None,
            false,
            w!("Local\\DeepSeekFatFishCursor_SingleInstance_Mutex"),
        ) else {
            return Ok(windows::Win32::Foundation::HANDLE::default());
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(h);
            return Err(());
        }
        Ok(h)
    }
}

fn main() {
    enable_per_monitor_dpi_v2();

    #[cfg(windows)]
    let instance_mutex = match acquire_single_instance_mutex() {
        Ok(h) => h,
        Err(()) => {
            show_info_box(
                "桌宠光标（三合一版）",
                "桌宠光标已在后台运行中（请查看右下角托盘图标）。\n\
                 • 右键托盘图标可随时切换：大肥鱼 / 哈基米猫娘 / 白紫龙娘\n\
                 • 按 Ctrl + Alt + M 可切换显示\n\
                 • 按 Ctrl + Alt + P 可一键抓拍违规证件照",
            );
            return;
        }
    };

    install_safety_hooks();
    let mut opts = parse_cli();
    let today = local_ymd_string();
    let profile = UserProfile::load(&today);
    if opts.display_size.is_none() {
        opts.display_size = Some(profile.display_size);
    }
    if opts.skin_dir.is_none() && opts.builtin_skin.is_none() {
        if let Some(ref saved_id) = profile.selected_skin {
            if let Some(b) = BuiltinSkin::from_id(saved_id) {
                if b.is_embedded() {
                    opts.builtin_skin = Some(b);
                }
            }
        }
    }

    let (init_cx, init_cy) = poll_cursor_pos();
    let (init_dpi, init_bounds) = query_monitor_dpi_and_bounds(init_cx, init_cy);

    let (skin, active_builtin) = match load_skin_from_options(&opts, init_dpi) {
        Ok(s) => s,
        Err(err) => {
            show_error_box("Live2D 桌面宠物光标 - 启动失败", &err);
            std::process::exit(1);
        }
    };
    if let Some(b) = active_builtin {
        opts.builtin_skin = Some(b);
    }

    #[cfg(windows)]
    run_windows_app(
        opts,
        skin,
        active_builtin,
        profile,
        init_dpi,
        init_bounds,
        instance_mutex,
    );

    #[cfg(not(windows))]
    {
        let _ = (opts, skin, active_builtin, profile, init_dpi, init_bounds);
        eprintln!("mage_cursor 仅支持 Windows 平台。");
    }
}
