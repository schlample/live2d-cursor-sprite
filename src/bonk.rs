use tiny_skia::Pixmap;

/// Pre-rendered floating cyber-merit, coding, care-reminder & custom popup sprites.
/// Rasterized once at startup (or on DPI change) via native Win32 GDI (Microsoft YaHei UI)
/// with crisp dark outline, requiring zero bundled font files.
pub struct MeritSprites {
    pub sprites: Vec<Pixmap>,
}

pub const SPRITE_MERIT: usize = 0;          // 功德 +1
pub const SPRITE_RICE: usize = 1;           // 白饭 +1
pub const SPRITE_TOKEN: usize = 2;          // Token +1
pub const SPRITE_DANG: usize = 3;           // 当！
pub const SPRITE_ANGRY: usize = 4;          // 气鼓鼓！
pub const SPRITE_REFUSE: usize = 5;         // 不给敲！
pub const SPRITE_RAGE: usize = 6;           // 吃我一盆！
pub const SPRITE_BUG_MINUS: usize = 7;      // Bug -1
pub const SPRITE_CODE_PLUS: usize = 8;      // 代码 +1
pub const SPRITE_BUILD_PASS: usize = 9;     // 编译必过
pub const SPRITE_SLACK: usize = 10;         // 摸鱼 +1
pub const SPRITE_WATER: usize = 11;         // 喝口水吧
pub const SPRITE_NIGHT: usize = 12;         // 该睡觉啦
pub const SPRITE_GOLDEN_UNLOCK: usize = 13; // 解锁金盆！
pub const SPRITE_TEASE: usize = 14;         // 略略略！
pub const SPRITE_BABY_WHALE: usize = 15;    // 幼态过重！
pub const SPRITE_BABY_BACK: usize = 16;     // 变回来啦！
pub const SPRITE_NEON_UNLOCK: usize = 17;   // 解锁霓虹盆！
pub const SPRITE_HALO_UNLOCK: usize = 18;   // 功德圆满！
pub const SPRITE_REBOOT_OK: usize = 19;     // 物理重启！
pub const SPRITE_DIZZY: usize = 20;         // 晕船啦~
pub const SPRITE_CRASH_WALL: usize = 21;    // 咚！
pub const SPRITE_SNAP_PHOTO: usize = 22;    // 咔嚓！已复制
pub const SPRITE_ROAM_BACK: usize = 23;     // 回来啦！
pub const BUILTIN_SPRITE_COUNT: usize = 24;

impl MeritSprites {
    pub fn build(custom_texts: &[String]) -> Self {
        Self::build_with_dpi(custom_texts, 1.0)
    }

    pub fn build_with_dpi(custom_texts: &[String], dpi_scale: f32) -> Self {
        let dpi_scale = dpi_scale.clamp(1.0, 2.25);
        let entries: [(&str, [u8; 3]); BUILTIN_SPRITE_COUNT] = [
            ("功德 +1", [255, 226, 118]),    // 0: golden merit
            ("白饭 +1", [255, 250, 232]),    // 1: warm rice white
            ("Token +1", [130, 232, 255]),   // 2: cyber cyan
            ("当！", [255, 198, 120]),       // 3: metallic bonk
            ("气鼓鼓！", [255, 130, 140]),   // 4: puffed angry
            ("不给敲！", [255, 155, 165]),   // 5: 3s silenced sulk
            ("吃我一盆！", [255, 105, 105]), // 6: 10-hit throw bowl
            ("Bug -1", [125, 245, 165]),     // 7: coding green
            ("代码 +1", [140, 235, 255]),    // 8: coding cyan
            ("编译必过", [255, 235, 125]),   // 9: coding gold
            ("摸鱼 +1", [165, 215, 255]),    // 10: chat/browser
            ("喝口水吧", [135, 240, 255]),   // 11: 50m break reminder
            ("该睡觉啦", [210, 185, 255]),   // 12: late-night reminder
            ("解锁金盆！", [255, 218, 75]),  // 13: 100-bonk golden bowl
            ("略略略！", [255, 175, 215]),   // 14: cheeky tongue tease
            ("幼态过重！", [125, 232, 255]), // 15: baby whale transform
            ("变回来啦！", [255, 232, 145]), // 16: restore humanoid form
            ("解锁霓虹盆！", [255, 140, 250]), // 17: 500-bonk cyber RGB bowl
            ("功德圆满！", [255, 232, 90]),  // 18: 1000-bonk golden halo
            ("物理重启！", [120, 255, 185]), // 19: bonk reboot from server busy
            ("晕船啦~", [195, 212, 255]),    // 20: shake-to-find dizziness
            ("咚！", [255, 178, 130]),       // 21: screen-edge crash squash
            ("咔嚓！已复制", [255, 244, 150]), // 22: ID-photo clipboard snapshot
            ("回来啦！", [145, 238, 255]),   // 23: dash back from titlebar roaming
        ];

        let mut sprites = Vec::with_capacity(entries.len() + custom_texts.len());
        for (text, rgb) in entries {
            if let Some(pm) = render_outlined_text_pixmap_scaled(text, rgb, [24, 34, 68], dpi_scale)
            {
                sprites.push(pm);
            }
        }
        for (i, txt) in custom_texts.iter().take(16).enumerate() {
            let trimmed = txt.trim();
            if trimmed.is_empty() {
                continue;
            }
            let palette = [
                [255, 228, 125],
                [140, 235, 255],
                [255, 185, 225],
                [150, 248, 175],
            ];
            let rgb = palette[i % palette.len()];
            if let Some(pm) =
                render_outlined_text_pixmap_scaled(trimmed, rgb, [24, 34, 68], dpi_scale)
            {
                sprites.push(pm);
            }
        }
        Self { sprites }
    }

    pub fn build_default() -> Self {
        Self::build(&[])
    }

    pub fn custom_count(&self) -> usize {
        self.sprites.len().saturating_sub(BUILTIN_SPRITE_COUNT)
    }
}

/// Render a wider crisp outlined Chinese status banner (e.g. "开饭倒计时 59s" / "⚠ 服务器繁忙，请稍后再试").
pub fn render_banner_pixmap(text: &str, fg: [u8; 3], outline: [u8; 3]) -> Option<Pixmap> {
    render_banner_pixmap_scaled(text, fg, outline, 1.0)
}

pub fn render_banner_pixmap_scaled(
    text: &str,
    fg: [u8; 3],
    outline: [u8; 3],
    dpi_scale: f32,
) -> Option<Pixmap> {
    let s = dpi_scale.clamp(1.0, 2.25);
    let w = (224.0 * s).round() as i32;
    let h = (32.0 * s).round() as i32;
    let fh = (-16.0 * s).round() as i32;
    render_outlined_text_sized(text, fg, outline, w, h, fh)
}

#[cfg(windows)]
fn render_outlined_text_pixmap_scaled(
    text: &str,
    fg: [u8; 3],
    outline: [u8; 3],
    dpi_scale: f32,
) -> Option<Pixmap> {
    let s = dpi_scale.clamp(1.0, 2.25);
    let w = (128.0 * s).round() as i32;
    let h = (30.0 * s).round() as i32;
    let fh = (-16.0 * s).round() as i32;
    render_outlined_text_sized(text, fg, outline, w, h, fh)
}

#[cfg(not(windows))]
fn render_outlined_text_pixmap_scaled(
    _text: &str,
    _fg: [u8; 3],
    _outline: [u8; 3],
    _dpi_scale: f32,
) -> Option<Pixmap> {
    None
}

#[cfg(windows)]
fn render_outlined_text_sized(
    text: &str,
    fg: [u8; 3],
    outline: [u8; 3],
    w: i32,
    h: i32,
    font_height: i32,
) -> Option<Pixmap> {
    use windows::core::w;
    use windows::Win32::Foundation::{COLORREF, RECT};
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, DrawTextW,
        GetDC, ReleaseDC, SelectObject, SetBkColor, SetBkMode, SetTextColor, ANTIALIASED_QUALITY,
        BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
        DEFAULT_PITCH, DIB_RGB_COLORS, DT_CENTER, DT_NOCLIP, DT_SINGLELINE, DT_VCENTER, FW_BOLD,
        OUT_TT_PRECIS, TRANSPARENT,
    };

    unsafe {
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let hbmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        let old_bmp = SelectObject(mem_dc, hbmp);
        std::ptr::write_bytes(bits as *mut u8, 0, (w * h * 4) as usize);

        let font = CreateFontW(
            font_height,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_TT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            ANTIALIASED_QUALITY.0 as u32,
            DEFAULT_PITCH.0 as u32,
            w!("Microsoft YaHei UI"),
        );
        let old_font = SelectObject(mem_dc, font);
        SetBkMode(mem_dc, TRANSPARENT);
        SetBkColor(mem_dc, COLORREF(0x00000000));
        SetTextColor(mem_dc, COLORREF(0x00FFFFFF));

        let mut wide: Vec<u16> = text.encode_utf16().collect();
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        };
        DrawTextW(
            mem_dc,
            &mut wide,
            &mut rect,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
        );

        let raw = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
        let mut mask = vec![0u8; (w * h) as usize];
        for i in 0..(w * h) as usize {
            let b = raw[i * 4];
            let g = raw[i * 4 + 1];
            let r = raw[i * 4 + 2];
            mask[i] = r.max(g).max(b);
        }

        SelectObject(mem_dc, old_font);
        let _ = DeleteObject(font);
        SelectObject(mem_dc, old_bmp);
        let _ = DeleteObject(hbmp);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);

        let mut pm = Pixmap::new(w as u32, h as u32)?;
        let dst = pm.data_mut();

        for y in 0..h {
            for x in 0..w {
                let idx = (y * w + x) as usize;
                let fg_a = mask[idx] as f32 / 255.0;

                let mut max_n = 0u8;
                for dy in -1..=1 {
                    let ny = y + dy;
                    if ny < 0 || ny >= h {
                        continue;
                    }
                    for dx in -1..=1 {
                        let nx = x + dx;
                        if nx < 0 || nx >= w {
                            continue;
                        }
                        let v = mask[(ny * w + nx) as usize];
                        if v > max_n {
                            max_n = v;
                        }
                    }
                }
                let out_a = (max_n as f32 / 255.0 * 0.94).clamp(0.0, 1.0);
                let total_a = (fg_a + out_a * (1.0 - fg_a)).clamp(0.0, 1.0);
                if total_a < 0.01 {
                    continue;
                }

                let pr = (fg[0] as f32 * fg_a) + (outline[0] as f32 * out_a * (1.0 - fg_a));
                let pg = (fg[1] as f32 * fg_a) + (outline[1] as f32 * out_a * (1.0 - fg_a));
                let pb = (fg[2] as f32 * fg_a) + (outline[2] as f32 * out_a * (1.0 - fg_a));

                dst[idx * 4] = pr.round().clamp(0.0, 255.0) as u8;
                dst[idx * 4 + 1] = pg.round().clamp(0.0, 255.0) as u8;
                dst[idx * 4 + 2] = pb.round().clamp(0.0, 255.0) as u8;
                dst[idx * 4 + 3] = (total_a * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }

        Some(pm)
    }
}

#[cfg(not(windows))]
fn render_outlined_text_sized(
    _text: &str,
    _fg: [u8; 3],
    _outline: [u8; 3],
    _w: i32,
    _h: i32,
    _font_height: i32,
) -> Option<Pixmap> {
    None
}

/// Generate a crisp 380x460 "ID Photo Compliance Report (证件照合规检测报告)" meme card from the
/// character's live rendered frame, stamp it with a diagonal red/green rubber stamp, and copy it
/// straight to the Windows Clipboard (`CF_DIB`) for instant `Ctrl+V` sharing in WeChat/QQ/Feishu!
#[cfg(windows)]
pub fn copy_id_photo_card_to_clipboard(
    live_pixmap: &Pixmap,
    stamp_text: &str,
    is_pass: bool,
    is_alert_red_bg: bool,
    stats_line1: &str,
    stats_line2: &str,
) -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::{COLORREF, HANDLE, RECT};
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, CreateFontW, CreatePen, DeleteDC, DeleteObject,
        DrawTextW, GetDC, ReleaseDC, SelectObject, SetBkMode, SetTextColor,
        ANTIALIASED_QUALITY, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CLIP_DEFAULT_PRECIS,
        DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS, DT_CENTER, DT_NOCLIP, DT_SINGLELINE,
        DT_VCENTER, FW_BOLD, FW_NORMAL, OUT_TT_PRECIS, PS_SOLID, TRANSPARENT,
    };
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Ole::CF_DIB;

    const CARD_W: i32 = 380;
    const CARD_H: i32 = 462;
    const PHOTO_X: i32 = 52;
    const PHOTO_Y: i32 = 58;
    const PHOTO_SZ: i32 = 276;

    unsafe {
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: CARD_W,
                biHeight: -CARD_H, // top-down while drawing
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let Ok(hbmp) = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = DeleteDC(mem_dc);
            let _ = ReleaseDC(None, screen_dc);
            return false;
        };
        if bits.is_null() {
            let _ = DeleteObject(hbmp);
            let _ = DeleteDC(mem_dc);
            let _ = ReleaseDC(None, screen_dc);
            return false;
        }
        let old_bmp = SelectObject(mem_dc, hbmp);
        let buf = std::slice::from_raw_parts_mut(bits as *mut u8, (CARD_W * CARD_H * 4) as usize);

        // 1. Fill card base (#F4F7FC), top header (#1B2C58), outer border, and ID photo gradient box
        for y in 0..CARD_H {
            for x in 0..CARD_W {
                let o = ((y * CARD_W + x) * 4) as usize;
                let (mut r, mut g, mut b) = if y < 44 {
                    (27u8, 44u8, 88u8)
                } else if x < 3 || x >= CARD_W - 3 || y >= CARD_H - 3 {
                    (42u8, 64u8, 118u8)
                } else {
                    (244u8, 247u8, 252u8)
                };

                // Photo outer frame & inner studio gradient backdrop
                if x >= PHOTO_X - 4
                    && x < PHOTO_X + PHOTO_SZ + 4
                    && y >= PHOTO_Y - 4
                    && y < PHOTO_Y + PHOTO_SZ + 4
                {
                    if x < PHOTO_X
                        || x >= PHOTO_X + PHOTO_SZ
                        || y < PHOTO_Y
                        || y >= PHOTO_Y + PHOTO_SZ
                    {
                        r = 255;
                        g = 255;
                        b = 255;
                    } else {
                        let py = (y - PHOTO_Y) as f32 / PHOTO_SZ as f32;
                        if is_alert_red_bg {
                            r = (255.0 - py * 18.0) as u8;
                            g = (224.0 - py * 44.0) as u8;
                            b = (228.0 - py * 40.0) as u8;
                        } else {
                            // Classic sky-blue ID photo studio backdrop
                            r = (206.0 - py * 58.0) as u8;
                            g = (234.0 - py * 36.0) as u8;
                            b = (255.0 - py * 10.0) as u8;
                        }
                    }
                }
                // Subtle shadow border around photo frame
                if (x == PHOTO_X - 5 || x == PHOTO_X + PHOTO_SZ + 4)
                    && y >= PHOTO_Y - 5
                    && y <= PHOTO_Y + PHOTO_SZ + 4
                    || (y == PHOTO_Y - 5 || y == PHOTO_Y + PHOTO_SZ + 4)
                        && x >= PHOTO_X - 5
                        && x <= PHOTO_X + PHOTO_SZ + 4
                {
                    r = 185;
                    g = 198;
                    b = 222;
                }

                buf[o] = b;
                buf[o + 1] = g;
                buf[o + 2] = r;
                buf[o + 3] = 255;
            }
        }

        // 2. Auto-crop & composite the live character pixmap centered inside the 276x276 photo box!
        let sw = live_pixmap.width() as i32;
        let sh = live_pixmap.height() as i32;
        let sdata = live_pixmap.data();
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (sw, sh, 0i32, 0i32);
        for sy in 0..sh {
            for sx in 0..sw {
                if sdata[((sy * sw + sx) * 4 + 3) as usize] > 18 {
                    min_x = min_x.min(sx);
                    min_y = min_y.min(sy);
                    max_x = max_x.max(sx);
                    max_y = max_y.max(sy);
                }
            }
        }
        if min_x < max_x && min_y < max_y {
            let bw = (max_x - min_x + 1) as f32;
            let bh = (max_y - min_y + 1) as f32;
            let side = bw.max(bh) * 1.16; // 16% studio margin
            let cx = min_x as f32 + bw * 0.5;
            let cy = min_y as f32 + bh * 0.5;
            let src_x0 = cx - side * 0.5;
            let src_y0 = cy - side * 0.5;

            for dy in 0..PHOTO_SZ {
                for dx in 0..PHOTO_SZ {
                    let fx = src_x0 + ((dx as f32 + 0.5) / PHOTO_SZ as f32) * side;
                    let fy = src_y0 + ((dy as f32 + 0.5) / PHOTO_SZ as f32) * side;
                    if let Some(px) = sample_bilinear_premul(sdata, sw, sh, fx, fy) {
                        let sa = px[3] as f32 / 255.0;
                        if sa > 0.004 {
                            let o = (((PHOTO_Y + dy) * CARD_W + (PHOTO_X + dx)) * 4) as usize;
                            let inv = 1.0 - sa;
                            // px is RGBA premultiplied; buf is BGRA opaque
                            buf[o] = (px[2] as f32 + buf[o] as f32 * inv).clamp(0.0, 255.0) as u8;
                            buf[o + 1] =
                                (px[1] as f32 + buf[o + 1] as f32 * inv).clamp(0.0, 255.0) as u8;
                            buf[o + 2] =
                                (px[0] as f32 + buf[o + 2] as f32 * inv).clamp(0.0, 255.0) as u8;
                        }
                    }
                }
            }
        }

        // 3. Draw header title, compliance subtitle, and live footer stats via GDI ClearType
        SetBkMode(mem_dc, TRANSPARENT);

        let font_header = CreateFontW(
            -18,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_TT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            ANTIALIASED_QUALITY.0 as u32,
            DEFAULT_PITCH.0 as u32,
            w!("Microsoft YaHei UI"),
        );
        let old_f = SelectObject(mem_dc, font_header);
        SetTextColor(mem_dc, COLORREF(0x00FF_FFFF));
        let mut title_w: Vec<u16> = "DeepSeek 桌面证件照合规检测报告".encode_utf16().collect();
        let mut rc_title = RECT {
            left: 0,
            top: 0,
            right: CARD_W,
            bottom: 44,
        };
        DrawTextW(
            mem_dc,
            &mut title_w,
            &mut rc_title,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        // Verdict pill bar below photo
        let verdict_color = if is_pass {
            COLORREF(0x0038_8E26) // BGR dark green
        } else {
            COLORREF(0x002E_28D6) // BGR crimson red
        };
        SetTextColor(mem_dc, verdict_color);
        let mut verdict_w: Vec<u16> = stamp_text.encode_utf16().collect();
        let mut rc_verdict = RECT {
            left: 16,
            top: 344,
            right: CARD_W - 16,
            bottom: 376,
        };
        DrawTextW(
            mem_dc,
            &mut verdict_w,
            &mut rc_verdict,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        // Footer stats lines
        let font_stats = CreateFontW(
            -14,
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_TT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            ANTIALIASED_QUALITY.0 as u32,
            DEFAULT_PITCH.0 as u32,
            w!("Microsoft YaHei UI"),
        );
        SelectObject(mem_dc, font_stats);
        SetTextColor(mem_dc, COLORREF(0x0058_3C28));
        let mut s1_w: Vec<u16> = stats_line1.encode_utf16().collect();
        let mut rc_s1 = RECT {
            left: 12,
            top: 382,
            right: CARD_W - 12,
            bottom: 410,
        };
        DrawTextW(
            mem_dc,
            &mut s1_w,
            &mut rc_s1,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        SetTextColor(mem_dc, COLORREF(0x0088_6852));
        let mut s2_w: Vec<u16> = stats_line2.encode_utf16().collect();
        let mut rc_s2 = RECT {
            left: 12,
            top: 412,
            right: CARD_W - 12,
            bottom: 442,
        };
        DrawTextW(
            mem_dc,
            &mut s2_w,
            &mut rc_s2,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        // 4. Diagonal rubber stamp across the bottom-right corner of the ID photo (-13 deg tilt)!
        let stamp_ang_tenths = 130; // +13.0 deg counter-clockwise tilt
        let font_stamp = CreateFontW(
            -19,
            0,
            stamp_ang_tenths,
            stamp_ang_tenths,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_TT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            ANTIALIASED_QUALITY.0 as u32,
            DEFAULT_PITCH.0 as u32,
            w!("Microsoft YaHei UI"),
        );
        SelectObject(mem_dc, font_stamp);
        SetTextColor(mem_dc, verdict_color);

        // Tilted stamp box border centered around (214, 294)
        let scx = 214.0f32;
        let scy = 294.0f32;
        let rad = -13.0f32.to_radians();
        let (ca, sa) = (rad.cos(), rad.sin());
        let pen_outer = CreatePen(PS_SOLID, 3, verdict_color);
        let pen_inner = CreatePen(PS_SOLID, 1, verdict_color);
        let old_pen = SelectObject(mem_dc, pen_outer);
        draw_tilted_rect(mem_dc, scx, scy, 110.0, 22.0, ca, sa);
        SelectObject(mem_dc, pen_inner);
        draw_tilted_rect(mem_dc, scx, scy, 104.0, 17.0, ca, sa);
        SelectObject(mem_dc, old_pen);
        let _ = DeleteObject(pen_outer);
        let _ = DeleteObject(pen_inner);

        let mut stamp_short: Vec<u16> = stamp_text.encode_utf16().collect();
        let tx = (scx - 94.0 * ca + 10.0 * sa).round() as i32;
        let ty = (scy - 94.0 * sa - 10.0 * ca).round() as i32;
        let mut rc_stamp = RECT {
            left: tx,
            top: ty,
            right: tx + 220,
            bottom: ty + 40,
        };
        DrawTextW(mem_dc, &mut stamp_short, &mut rc_stamp, DT_NOCLIP | DT_SINGLELINE);

        SelectObject(mem_dc, old_f);
        let _ = DeleteObject(font_header);
        let _ = DeleteObject(font_stats);
        let _ = DeleteObject(font_stamp);

        // 5. Pack bottom-up 24-bit BGR `CF_DIB` into GlobalAlloc for 100% universal WeChat/QQ/Feishu paste!
        let row_stride = ((CARD_W as usize * 3 + 3) / 4) * 4;
        let img_bytes = row_stride * CARD_H as usize;
        let header_bytes = std::mem::size_of::<BITMAPINFOHEADER>();
        let total_bytes = header_bytes + img_bytes;

        let mut copied = false;
        if let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, total_bytes) {
            let ptr = GlobalLock(hmem) as *mut u8;
            if !ptr.is_null() {
                let dib_hdr = BITMAPINFOHEADER {
                    biSize: header_bytes as u32,
                    biWidth: CARD_W,
                    biHeight: CARD_H, // positive bottom-up DIB
                    biPlanes: 1,
                    biBitCount: 24,
                    biCompression: BI_RGB.0,
                    biSizeImage: img_bytes as u32,
                    ..Default::default()
                };
                std::ptr::copy_nonoverlapping(
                    &dib_hdr as *const _ as *const u8,
                    ptr,
                    header_bytes,
                );
                let dst_pixels =
                    std::slice::from_raw_parts_mut(ptr.add(header_bytes), img_bytes);
                dst_pixels.fill(0);
                for y in 0..CARD_H as usize {
                    let src_row = (CARD_H as usize - 1 - y) * (CARD_W as usize * 4);
                    let dst_row = y * row_stride;
                    for x in 0..CARD_W as usize {
                        dst_pixels[dst_row + x * 3] = buf[src_row + x * 4]; // B
                        dst_pixels[dst_row + x * 3 + 1] = buf[src_row + x * 4 + 1]; // G
                        dst_pixels[dst_row + x * 3 + 2] = buf[src_row + x * 4 + 2]; // R
                    }
                }
                let _ = GlobalUnlock(hmem);

                if OpenClipboard(None).is_ok() {
                    let _ = EmptyClipboard();
                    if SetClipboardData(CF_DIB.0 as u32, HANDLE(hmem.0)).is_ok() {
                        copied = true; // Clipboard now owns hmem
                    }
                    let _ = CloseClipboard();
                }
            }
        }

        SelectObject(mem_dc, old_bmp);
        let _ = DeleteObject(hbmp);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);
        copied
    }
}

#[cfg(windows)]
unsafe fn draw_tilted_rect(
    hdc: windows::Win32::Graphics::Gdi::HDC,
    cx: f32,
    cy: f32,
    hw: f32,
    hh: f32,
    ca: f32,
    sa: f32,
) {
    use windows::Win32::Graphics::Gdi::{LineTo, MoveToEx};
    let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh), (-hw, -hh)];
    for (i, (lx, ly)) in corners.iter().enumerate() {
        let px = (cx + lx * ca - ly * sa).round() as i32;
        let py = (cy + lx * sa + ly * ca).round() as i32;
        if i == 0 {
            let _ = MoveToEx(hdc, px, py, None);
        } else {
            let _ = LineTo(hdc, px, py);
        }
    }
}

#[cfg(windows)]
fn sample_bilinear_premul(data: &[u8], w: i32, h: i32, fx: f32, fy: f32) -> Option<[u8; 4]> {
    if fx < 0.0 || fy < 0.0 || fx >= (w - 1) as f32 || fy >= (h - 1) as f32 {
        return None;
    }
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;

    let get = |x: i32, y: i32| -> [f32; 4] {
        let idx = ((y * w + x) * 4) as usize;
        [
            data[idx] as f32,
            data[idx + 1] as f32,
            data[idx + 2] as f32,
            data[idx + 3] as f32,
        ]
    };
    let p00 = get(x0, y0);
    let p10 = get(x0 + 1, y0);
    let p01 = get(x0, y0 + 1);
    let p11 = get(x0 + 1, y0 + 1);

    let mut out = [0u8; 4];
    for c in 0..4 {
        let top = p00[c] * (1.0 - tx) + p10[c] * tx;
        let bot = p01[c] * (1.0 - tx) + p11[c] * tx;
        out[c] = (top * (1.0 - ty) + bot * ty).round().clamp(0.0, 255.0) as u8;
    }
    Some(out)
}

#[cfg(not(windows))]
pub fn copy_id_photo_card_to_clipboard(
    _live_pixmap: &Pixmap,
    _stamp_text: &str,
    _is_pass: bool,
    _is_alert_red_bg: bool,
    _stats_line1: &str,
    _stats_line2: &str,
) -> bool {
    false
}
