#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppContext {
    Normal,
    Coding,
    Chat,
    Browser,
}

#[cfg(windows)]
pub fn detect_foreground_context() -> AppContext {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return AppContext::Normal;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return AppContext::Normal;
        }
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return AppContext::Normal;
        };
        let mut buf = [0u16; 260];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok || len == 0 {
            return AppContext::Normal;
        }

        let full = String::from_utf16_lossy(&buf[..len as usize]).to_ascii_lowercase();
        let exe = full.rsplit('\\').next().unwrap_or(&full);

        match exe {
            "code.exe"
            | "cursor.exe"
            | "windsurf.exe"
            | "antigravity.exe"
            | "devenv.exe"
            | "idea64.exe"
            | "clion64.exe"
            | "rustrover64.exe"
            | "pycharm64.exe"
            | "goland64.exe"
            | "webstorm64.exe"
            | "zed.exe"
            | "sublime_text.exe"
            | "windowsterminal.exe"
            | "wt.exe"
            | "powershell.exe"
            | "pwsh.exe"
            | "cmd.exe" => AppContext::Coding,
            "wechat.exe"
            | "weixin.exe"
            | "qq.exe"
            | "tim.exe"
            | "discord.exe"
            | "slack.exe"
            | "feishu.exe"
            | "lark.exe"
            | "dingtalk.exe"
            | "telegram.exe" => AppContext::Chat,
            "chrome.exe" | "msedge.exe" | "firefox.exe" | "brave.exe" | "arc.exe" | "opera.exe" => {
                AppContext::Browser
            }
            _ => AppContext::Normal,
        }
    }
}

#[cfg(not(windows))]
pub fn detect_foreground_context() -> AppContext {
    AppContext::Normal
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleAlert {
    None,
    /// 11:29:00 ..= 11:29:59 -> remaining seconds (60..=1)
    LunchCountdown(u16),
    /// 11:30:00 ..= 11:30:15 -> 开饭啦！
    LunchReady,
    /// 17:29:00 ..= 17:29:59 -> remaining seconds (60..=1)
    OffWorkCountdown(u16),
    /// 17:30:00 ..= 17:30:20 -> 打卡打卡！
    PunchOutNow,
}

#[cfg(windows)]
pub fn local_hms() -> (u16, u16, u16) {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    unsafe {
        let st = GetLocalTime();
        (st.wHour, st.wMinute, st.wSecond)
    }
}

#[cfg(not(windows))]
pub fn local_hms() -> (u16, u16, u16) {
    (12, 0, 0)
}

#[cfg(windows)]
pub fn local_ymd_string() -> String {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    unsafe {
        let st = GetLocalTime();
        format!("{:04}-{:02}-{:02}", st.wYear, st.wMonth, st.wDay)
    }
}

#[cfg(not(windows))]
pub fn local_ymd_string() -> String {
    "2026-12-10".to_string()
}

pub fn local_hour() -> u16 {
    local_hms().0
}

pub fn is_late_night() -> bool {
    local_hour() < 5
}

pub fn detect_schedule_alert() -> ScheduleAlert {
    let (h, m, s) = local_hms();
    if h == 11 && m == 29 {
        ScheduleAlert::LunchCountdown(60u16.saturating_sub(s).max(1))
    } else if h == 11 && m == 30 && s <= 15 {
        ScheduleAlert::LunchReady
    } else if h == 17 && m == 29 {
        ScheduleAlert::OffWorkCountdown(60u16.saturating_sub(s).max(1))
    } else if h == 17 && m == 30 && s <= 20 {
        ScheduleAlert::PunchOutNow
    } else {
        ScheduleAlert::None
    }
}
