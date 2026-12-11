use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use mage_cursor::renderer::MageRenderer;
use mage_cursor::skin::{
    decode_png_rgba, LayerRole, LayerSpec, LoadedSkin, PointerMode, SkinManifest,
};
use mage_cursor::state::{BehaviorState, MageEngineState};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::time::Duration;

const DEFAULT_MODEL: &str = "gemini-nano-banana-3";
const API_REVISION: &str = "2026-05-20";
const DEFAULT_BASE_URL: &str = "https://generativelanguage.googleapis.com";

struct CliArgs {
    out_dir: PathBuf,
    skin_name: Option<String>,
    model: String,
    image_size: String,
    theme_hint: String,
    skip_base: bool,
    skip_variants: bool,
    pack_only: bool,
}

fn parse_args() -> CliArgs {
    let mut args = CliArgs {
        out_dir: PathBuf::from("assets/mage"),
        skin_name: None,
        model: DEFAULT_MODEL.to_string(),
        image_size: "1K".to_string(),
        theme_hint: "cute starlight apprentice mage with oversized pointed witch hat, flowing indigo starry cloak, and ornate wooden starlight magic wand".to_string(),
        skip_base: false,
        skip_variants: false,
        pack_only: false,
    };

    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--out" => {
                if let Some(v) = it.next() {
                    args.out_dir = PathBuf::from(v);
                }
            }
            "--name" => {
                if let Some(v) = it.next() {
                    args.skin_name = Some(v);
                }
            }
            "--model" => {
                if let Some(v) = it.next() {
                    args.model = v;
                }
            }
            "--size" => {
                if let Some(v) = it.next() {
                    args.image_size = v;
                }
            }
            "--theme" => {
                if let Some(v) = it.next() {
                    args.theme_hint = v;
                }
            }
            "--skip-base" => args.skip_base = true,
            "--skip-variants" => args.skip_variants = true,
            "--pack-only" => args.pack_only = true,
            "--help" | "-h" => {
                println!(
                    "gen_mage - Generate or pack Nano Banana 3 layered PNG mage assets for mage_cursor\n\
                     Usage:\n\
                       gen_mage --pack-only [--out assets/mage]\n\
                       gen_mage [--out assets/mage] [--model gemini-nano-banana-3] [--size 1K] [--theme \"...\"] [--skip-base] [--skip-variants]\n\n\
                     --pack-only: No API key needed! Cleans alpha < 16, auto-detects wand hotspot & layer pivots\n\
                                  from web-generated PNGs in assets/mage/ and writes manifest.json."
                );
                std::process::exit(0);
            }
            _ => {}
        }
    }
    args
}

fn load_env_value(key: &str) -> Option<String> {
    if let Ok(v) = std::env::var(key) {
        let trimmed = v.trim().to_string();
        if !trimmed.is_empty() && trimmed != "your_gemini_api_key_here" {
            return Some(trimmed);
        }
    }
    // Fallback: parse .env in current working directory
    let env_path = Path::new(".env");
    if let Ok(content) = std::fs::read_to_string(env_path) {
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                if k.trim() == key {
                    let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
                    if !val.is_empty() && val != "your_gemini_api_key_here" {
                        return Some(val);
                    }
                }
            }
        }
    }
    None
}

struct InteractionOutput {
    id: Option<String>,
    images: Vec<Vec<u8>>,
    #[allow(dead_code)]
    texts: Vec<String>,
}

fn call_banana3(
    agent: &ureq::Agent,
    base_url: &str,
    api_key: &str,
    body: Value,
) -> Result<InteractionOutput, String> {
    let url = format!("{}/v1beta/interactions", base_url.trim_end_matches('/'));
    let resp = agent
        .post(&url)
        .set("x-goog-api-key", api_key)
        .set("Content-Type", "application/json")
        .set("Api-Revision", API_REVISION)
        .send_json(body);

    let json: Value = match resp {
        Ok(r) => r
            .into_json()
            .map_err(|e| format!("解析 API JSON 响应失败: {e}"))?,
        Err(ureq::Error::Status(code, r)) => {
            let err_text = r.into_string().unwrap_or_default();
            return Err(format!("Gemini API 返回 HTTP {code}:\n{err_text}"));
        }
        Err(e) => return Err(format!("网络请求失败: {e}")),
    };

    let id = json.get("id").and_then(|v| v.as_str()).map(|s| s.to_string());
    let mut images = Vec::new();
    let mut texts = Vec::new();

    if let Some(steps) = json.get("steps").and_then(|s| s.as_array()) {
        for step in steps {
            let step_type = step.get("type").and_then(|t| t.as_str()).unwrap_or("");
            if step_type != "model_output" {
                continue;
            }
            if let Some(contents) = step.get("content").and_then(|c| c.as_array()) {
                for item in contents {
                    let ctype = item.get("type").and_then(|t| t.as_str()).unwrap_or("");
                    if ctype == "image" {
                        if let Some(b64) = item.get("data").and_then(|d| d.as_str()) {
                            let bytes = B64
                                .decode(b64)
                                .map_err(|e| format!("Base64 解码图片失败: {e}"))?;
                            images.push(bytes);
                        }
                    } else if ctype == "text" {
                        if let Some(t) = item.get("text").and_then(|t| t.as_str()) {
                            texts.push(t.to_string());
                        }
                    }
                }
            }
        }
    }

    // Fallback check for convenience output_image field
    if images.is_empty() {
        if let Some(b64) = json
            .get("output_image")
            .and_then(|o| o.get("data"))
            .and_then(|d| d.as_str())
        {
            let bytes = B64
                .decode(b64)
                .map_err(|e| format!("Base64 解码 output_image 失败: {e}"))?;
            images.push(bytes);
        }
    }

    if images.is_empty() {
        return Err(format!(
            "API 未返回图像数据。文本回复: {:?}\n原始片段: {}",
            texts,
            json.to_string().chars().take(600).collect::<String>()
        ));
    }

    Ok(InteractionOutput { id, images, texts })
}

/// Clean sparse near-transparent alpha artifacts (< 16) as recommended in Nano Banana 3 docs,
/// and write lossless RGBA PNG.
fn save_clean_rgba_png(raw_png_bytes: &[u8], out_path: &Path) -> Result<(u32, u32), String> {
    let temp_path = out_path.with_extension("tmp.png");
    std::fs::write(&temp_path, raw_png_bytes)
        .map_err(|e| format!("写入临时 PNG 失败: {e}"))?;
    let (w, h, mut rgba) = decode_png_rgba(&temp_path)?;
    let _ = std::fs::remove_file(&temp_path);

    for px in rgba.chunks_exact_mut(4) {
        if px[3] < 16 {
            px[0] = 0;
            px[1] = 0;
            px[2] = 0;
            px[3] = 0;
        }
    }

    let file = File::create(out_path)
        .map_err(|e| format!("创建 {} 失败: {e}", out_path.display()))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("写入 PNG 头失败: {e}"))?;
    writer
        .write_image_data(&rgba)
        .map_err(|e| format!("写入 PNG 像素失败: {e}"))?;

    Ok((w, h))
}

struct AlphaBounds {
    min_x: u32,
    min_y: u32,
    max_x: u32,
    max_y: u32,
    top_left_x: u32,
    top_left_y: u32,
    width: u32,
    height: u32,
}

fn analyze_alpha(path: &Path) -> Result<AlphaBounds, String> {
    let (w, h, rgba) = decode_png_rgba(path)?;
    let mut min_x = w;
    let mut min_y = h;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut best_tl_score = u32::MAX;
    let mut top_left_x = w / 4;
    let mut top_left_y = h / 4;

    for y in 0..h {
        for x in 0..w {
            let a = rgba[((y * w + x) * 4 + 3) as usize];
            if a >= 40 {
                if x < min_x {
                    min_x = x;
                }
                if y < min_y {
                    min_y = y;
                }
                if x > max_x {
                    max_x = x;
                }
                if y > max_y {
                    max_y = y;
                }
                let score = x + y;
                if score < best_tl_score {
                    best_tl_score = score;
                    top_left_x = x;
                    top_left_y = y;
                }
            }
        }
    }

    if min_x > max_x {
        min_x = 0;
        min_y = 0;
        max_x = w.saturating_sub(1);
        max_y = h.saturating_sub(1);
    }

    Ok(AlphaBounds {
        min_x,
        min_y,
        max_x,
        max_y,
        top_left_x,
        top_left_y,
        width: w,
        height: h,
    })
}

/// Clean sparse near-transparent alpha artifacts (< 16) on an existing PNG file in-place.
/// Returns (width, height, transparent_ratio).
fn clean_existing_png_in_place(path: &Path) -> Result<(u32, u32, f32), String> {
    let (w, h, mut rgba) = decode_png_rgba(path)?;
    let mut transparent_px = 0u64;
    let total_px = (w as u64) * (h as u64);

    for px in rgba.chunks_exact_mut(4) {
        if px[3] < 16 {
            px[0] = 0;
            px[1] = 0;
            px[2] = 0;
            px[3] = 0;
            transparent_px += 1;
        }
    }

    let file = File::create(path)
        .map_err(|e| format!("写回清理后的 {} 失败: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("写入 PNG 头失败: {e}"))?;
    writer
        .write_image_data(&rgba)
        .map_err(|e| format!("写入 PNG 像素失败: {e}"))?;

    let ratio = if total_px > 0 {
        transparent_px as f32 / total_px as f32
    } else {
        0.0
    };
    Ok((w, h, ratio))
}

fn pack_local_assets(
    out_dir: &Path,
    source_model: &str,
    skin_name_override: Option<&str>,
) -> Result<(), String> {
    if !out_dir.exists() {
        return Err(format!("目录不存在: {}", out_dir.display()));
    }

    let norm = |x: u32, y: u32, w: u32, h: u32| -> [f32; 2] {
        [x as f32 / w.max(1) as f32, y as f32 / h.max(1) as f32]
    };

    let five_names = ["cloak.png", "body.png", "head.png", "hat.png", "wand.png"];
    let has_all_five = five_names.iter().all(|f| out_dir.join(f).exists());
    let base_path = out_dir.join("base_mage.png");

    let mut head_variants = HashMap::new();
    for (key, fname) in [
        ("idle", "head_idle.png"),
        ("laugh", "head_laugh.png"),
        ("blink", "head_blink.png"),
        ("smug", "head_smug.png"),
        ("loading", "head_loading.png"),
        ("panic", "head_panic.png"),
        ("bonk", "head_bonk.png"),
        ("angry", "head_angry.png"),
        ("happy", "head_happy.png"),
        ("cast", "head_cast.png"),
        ("sleep", "head_sleep.png"),
    ] {
        let p = out_dir.join(fname);
        if p.exists() {
            let (w, h, tr) = clean_existing_png_in_place(&p)?;
            if tr < 0.05 {
                eprintln!(
                    "警告: {} 几乎没有透明像素（透明占比 {:.1}%），可能导出成了不透明底图！",
                    fname,
                    tr * 100.0
                );
            } else {
                println!("      已清理表情差分: {} ({}x{}, 透明区 {:.1}%)", fname, w, h, tr * 100.0);
            }
            head_variants.insert(key.to_string(), fname.to_string());
        }
    }

    let mut body_variants = HashMap::new();
    for (key, fname) in [
        ("eat", "body_eat.png"),
        ("sleep", "body_sleep.png"),
        ("hold_bowl", "body_hold_bowl.png"),
    ] {
        let p = out_dir.join(fname);
        if p.exists() {
            let (w, h, tr) = clean_existing_png_in_place(&p)?;
            println!("      已清理身体姿态差分: {} ({}x{}, 透明区 {:.1}%)", fname, w, h, tr * 100.0);
            body_variants.insert(key.to_string(), fname.to_string());
        }
    }

    let mut peek_poses = HashMap::new();
    for (key, fname) in [
        ("down", "peek_down.png"),
        ("side", "peek_side.png"),
        ("up", "peek_up.png"),
        ("sleep_flat", "sleep_flat.png"),
        ("baby_whale", "baby_whale.png"),
        ("sulk_back", "sulk_back.png"),
        ("tease_tongue", "tease_tongue.png"),
        ("idle_yawn", "idle_yawn.png"),
        ("idle_comb", "idle_comb.png"),
        ("walk_1", "walk_side_1.png"),
        ("walk_2", "walk_side_2.png"),
        ("walk_3", "walk_side_3.png"),
        ("walk_4", "walk_side_4.png"),
    ] {
        let p = out_dir.join(fname);
        if p.exists() {
            let (w, h, tr) = clean_existing_png_in_place(&p)?;
            println!("      已清理方位偷看姿态: {} ({}x{}, 透明区 {:.1}%)", fname, w, h, tr * 100.0);
            peek_poses.insert(key.to_string(), fname.to_string());
        }
    }

    // Mode A: DeepSeek Fat Fish / Whale-Girl 5+1 Layer Pack (tail, back_hair, body, head_*, optional bowl)
    let fat_fish_core = ["tail.png", "back_hair.png", "body.png"];
    let default_head_file = if out_dir.join("head_idle.png").exists() {
        Some("head_idle.png")
    } else if out_dir.join("head_laugh.png").exists() {
        Some("head_laugh.png")
    } else if out_dir.join("head.png").exists() {
        Some("head.png")
    } else {
        None
    };

    if fat_fish_core.iter().all(|f| out_dir.join(f).exists()) && default_head_file.is_some() {
        let head_file = default_head_file.unwrap();
        println!("[Pack] 检测到 DeepSeek 大肥鱼完整拆层素材（含独立鲸尾/后发/身体/多表情/铁盆专武）...");
        for fname in &fat_fish_core {
            let p = out_dir.join(fname);
            let (w, h, tr) = clean_existing_png_in_place(&p)?;
            println!("      已清理图层: {} ({}x{}, 透明区 {:.1}%)", fname, w, h, tr * 100.0);
        }
        let has_bowl = out_dir.join("bowl.png").exists();
        if has_bowl {
            let (w, h, tr) = clean_existing_png_in_place(&out_dir.join("bowl.png"))?;
            println!("      已清理铁盆专武: bowl.png ({}x{}, 透明区 {:.1}%)", w, h, tr * 100.0);
        }
        let has_spoon = out_dir.join("spoon.png").exists();
        if has_spoon {
            let (w, h, tr) = clean_existing_png_in_place(&out_dir.join("spoon.png"))?;
            println!("      已清理饭勺木鱼棒: spoon.png ({}x{}, 透明区 {:.1}%)", w, h, tr * 100.0);
        }

        let tail_b = analyze_alpha(&out_dir.join("tail.png"))?;
        let hair_b = analyze_alpha(&out_dir.join("back_hair.png"))?;
        let body_b = analyze_alpha(&out_dir.join("body.png"))?;
        let head_b = analyze_alpha(&out_dir.join(head_file))?;

        // Tail attaches at its left-middle behind the skirt
        let tail_pivot = norm(
            tail_b.min_x + (tail_b.max_x - tail_b.min_x) / 6,
            (tail_b.min_y + tail_b.max_y) / 2,
            tail_b.width,
            tail_b.height,
        );
        let hair_pivot = norm(
            (hair_b.min_x + hair_b.max_x) / 2,
            hair_b.min_y + (hair_b.max_y - hair_b.min_y) / 8,
            hair_b.width,
            hair_b.height,
        );
        let body_pivot = norm(
            (body_b.min_x + body_b.max_x) / 2,
            body_b.max_y.saturating_sub((body_b.max_y - body_b.min_y) / 6),
            body_b.width,
            body_b.height,
        );
        let head_pivot = norm(
            (head_b.min_x + head_b.max_x) / 2,
            head_b.max_y.saturating_sub((head_b.max_y - head_b.min_y) / 10),
            head_b.width,
            head_b.height,
        );

        let mut layers = vec![
            LayerSpec {
                id: "tail".into(),
                role: LayerRole::Tail,
                file: "tail.png".into(),
                z_order: 10,
                pivot: tail_pivot,
                offset: [0.0, 0.0],
                spring_stiffness: 115.0,
                spring_damping: 9.0,
                motion_scale: 1.45,
            },
            LayerSpec {
                id: "back_hair".into(),
                role: LayerRole::BackHair,
                file: "back_hair.png".into(),
                z_order: 15,
                pivot: hair_pivot,
                offset: [0.0, 0.0],
                spring_stiffness: 120.0,
                spring_damping: 10.5,
                motion_scale: 1.25,
            },
            LayerSpec {
                id: "body".into(),
                role: LayerRole::Body,
                file: "body.png".into(),
                z_order: 20,
                pivot: body_pivot,
                offset: [0.0, 0.0],
                spring_stiffness: 195.0,
                spring_damping: 16.0,
                motion_scale: 0.70,
            },
            LayerSpec {
                id: "head".into(),
                role: LayerRole::Head,
                file: head_file.into(),
                z_order: 30,
                pivot: head_pivot,
                offset: [0.0, 0.0],
                spring_stiffness: 175.0,
                spring_damping: 14.0,
                motion_scale: 0.85,
            },
        ];

        if has_bowl {
            let bowl_b = analyze_alpha(&out_dir.join("bowl.png"))?;
            let bowl_pivot = norm(
                (bowl_b.min_x + bowl_b.max_x) / 2,
                bowl_b.max_y.saturating_sub((bowl_b.max_y - bowl_b.min_y) / 5),
                bowl_b.width,
                bowl_b.height,
            );
            layers.push(LayerSpec {
                id: "bowl".into(),
                role: LayerRole::Bowl,
                file: "bowl.png".into(),
                z_order: 50,
                pivot: bowl_pivot,
                offset: [0.0, 0.0],
                spring_stiffness: 150.0,
                spring_damping: 10.0,
                motion_scale: 1.20,
            });
        }

        if has_spoon {
            let spoon_b = analyze_alpha(&out_dir.join("spoon.png"))?;
            // Rice spoon handle sits at lower-right corner; swinging counter-clockwise bonks the bowl top
            let spoon_pivot = norm(
                spoon_b.max_x.saturating_sub((spoon_b.max_x - spoon_b.min_x) / 6),
                spoon_b.max_y.saturating_sub((spoon_b.max_y - spoon_b.min_y) / 6),
                spoon_b.width,
                spoon_b.height,
            );
            layers.push(LayerSpec {
                id: "spoon".into(),
                role: LayerRole::Spoon,
                file: "spoon.png".into(),
                z_order: 60,
                pivot: spoon_pivot,
                offset: [0.0, 0.0],
                spring_stiffness: 320.0,
                spring_damping: 16.0,
                motion_scale: 0.60,
            });
        }

        // Place MiniArrow pointer cleanly at upper-left corner of character margin
        let hotspot = [0.16, 0.14];
        let dir_label = out_dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("custom_skin");
        let resolved_name = skin_name_override
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                if dir_label == "fat_fish" {
                    "DeepSeek 大肥鱼 (Banana 3 完整拆层 + 铁盆专武)".to_string()
                } else {
                    format!("{dir_label} (Banana 3 完整拆层 + 铁盆专武)")
                }
            });
        let manifest = SkinManifest {
            name: resolved_name,
            source_model: source_model.to_string(),
            canvas_size: body_b.width,
            display_size: 152,
            hotspot,
            pointer_mode: PointerMode::MiniArrow,
            layers,
            head_variants,
            body_variants,
            peek_poses,
        };

        let manifest_path = out_dir.join("manifest.json");
        let manifest_json = serde_json::to_string_pretty(&manifest)
            .map_err(|e| format!("序列化 manifest.json 失败: {e}"))?;
        std::fs::write(&manifest_path, manifest_json)
            .map_err(|e| format!("写入 manifest.json 失败: {e}"))?;

        // Render 2 verification composite previews right next to manifest for visual alignment check
        render_alignment_previews(out_dir)?;

        println!(
            "\n打包完成（DeepSeek 大肥鱼完整模式）！\n\
             - 清单路径: {}\n\
             - 主体图层: {} 层 (铁盆专武: {}, 饭勺木鱼棒: {})\n\
             - 表情差分: {} 套\n\
             - 立即运行: .\\target\\release\\mage_cursor.exe --skin {}",
            manifest_path.display(),
            manifest.layers.len(),
            has_bowl,
            has_spoon,
            manifest.head_variants.len(),
            out_dir.display()
        );
        return Ok(());
    }

    if has_all_five {
        println!("[Pack] 检测到完整 5 层 Banana 3 魔法师素材，正在清理边缘并自动测算锚点...");
        for fname in &five_names {
            let p = out_dir.join(fname);
            let (w, h, tr) = clean_existing_png_in_place(&p)?;
            if tr < 0.05 {
                eprintln!(
                    "警告: {} 透明像素仅占 {:.1}%，请确认网页端导出的是透明底 PNG！",
                    fname,
                    tr * 100.0
                );
            } else {
                println!("      已清理图层: {} ({}x{}, 透明区 {:.1}%)", fname, w, h, tr * 100.0);
            }
        }

        let cloak_b = analyze_alpha(&out_dir.join("cloak.png"))?;
        let body_b = analyze_alpha(&out_dir.join("body.png"))?;
        let head_b = analyze_alpha(&out_dir.join("head.png"))?;
        let hat_b = analyze_alpha(&out_dir.join("hat.png"))?;
        let wand_b = analyze_alpha(&out_dir.join("wand.png"))?;

        let hotspot = norm(wand_b.top_left_x, wand_b.top_left_y, wand_b.width, wand_b.height);
        let cloak_pivot = norm(
            (cloak_b.min_x + cloak_b.max_x) / 2,
            cloak_b.min_y + (cloak_b.max_y - cloak_b.min_y) / 6,
            cloak_b.width,
            cloak_b.height,
        );
        let body_pivot = norm(
            (body_b.min_x + body_b.max_x) / 2,
            (body_b.min_y + body_b.max_y) / 2,
            body_b.width,
            body_b.height,
        );
        let head_pivot = norm(
            (head_b.min_x + head_b.max_x) / 2,
            head_b.max_y.saturating_sub((head_b.max_y - head_b.min_y) / 8),
            head_b.width,
            head_b.height,
        );
        let hat_pivot = norm(
            (hat_b.min_x + hat_b.max_x) / 2,
            hat_b.max_y.saturating_sub((hat_b.max_y - hat_b.min_y) / 6),
            hat_b.width,
            hat_b.height,
        );
        let wand_pivot = norm(
            wand_b.max_x.saturating_sub((wand_b.max_x - wand_b.min_x) / 5),
            wand_b.max_y.saturating_sub((wand_b.max_y - wand_b.min_y) / 5),
            wand_b.width,
            wand_b.height,
        );

        let manifest = SkinManifest {
            name: "Nano Banana 3 Chibi Mage (5-Layer)".to_string(),
            source_model: source_model.to_string(),
            canvas_size: body_b.width,
            display_size: 136,
            hotspot,
            pointer_mode: PointerMode::WandTip,
            layers: vec![
                LayerSpec {
                    id: "cloak".into(),
                    role: LayerRole::Cloak,
                    file: "cloak.png".into(),
                    z_order: 10,
                    pivot: cloak_pivot,
                    offset: [0.0, 0.0],
                    spring_stiffness: 110.0,
                    spring_damping: 10.5,
                    motion_scale: 1.35,
                },
                LayerSpec {
                    id: "body".into(),
                    role: LayerRole::Body,
                    file: "body.png".into(),
                    z_order: 20,
                    pivot: body_pivot,
                    offset: [0.0, 0.0],
                    spring_stiffness: 190.0,
                    spring_damping: 16.0,
                    motion_scale: 0.75,
                },
                LayerSpec {
                    id: "head".into(),
                    role: LayerRole::Head,
                    file: "head.png".into(),
                    z_order: 30,
                    pivot: head_pivot,
                    offset: [0.0, 0.0],
                    spring_stiffness: 170.0,
                    spring_damping: 14.0,
                    motion_scale: 0.90,
                },
                LayerSpec {
                    id: "hat".into(),
                    role: LayerRole::Hat,
                    file: "hat.png".into(),
                    z_order: 40,
                    pivot: hat_pivot,
                    offset: [0.0, 0.0],
                    spring_stiffness: 130.0,
                    spring_damping: 9.5,
                    motion_scale: 1.50,
                },
                LayerSpec {
                    id: "wand".into(),
                    role: LayerRole::Wand,
                    file: "wand.png".into(),
                    z_order: 50,
                    pivot: wand_pivot,
                    offset: [0.0, 0.0],
                    spring_stiffness: 260.0,
                    spring_damping: 18.0,
                    motion_scale: 0.55,
                },
            ],
            head_variants,
            body_variants: HashMap::new(),
            peek_poses: HashMap::new(),
        };

        let manifest_path = out_dir.join("manifest.json");
        let manifest_json = serde_json::to_string_pretty(&manifest)
            .map_err(|e| format!("序列化 manifest.json 失败: {e}"))?;
        std::fs::write(&manifest_path, manifest_json)
            .map_err(|e| format!("写入 manifest.json 失败: {e}"))?;

        println!(
            "\n打包完成（完整 5 层模式）！\n\
             - 清单路径: {}\n\
             - 自动测算魔杖热点: ({:.3}, {:.3})\n\
             - 表情差分数量: {}\n\
             - 立即运行: .\\target\\release\\mage_cursor.exe",
            manifest_path.display(),
            hotspot[0],
            hotspot[1],
            manifest.head_variants.len()
        );
        return Ok(());
    }

    if base_path.exists() {
        println!("[Pack] 未凑齐全部 5 层，但检测到 base_mage.png，将以单层快速预览模式打包...");
        let (w, h, tr) = clean_existing_png_in_place(&base_path)?;
        if tr < 0.05 {
            eprintln!(
                "警告: base_mage.png 透明像素仅占 {:.1}%，请确认导出的是透明底 PNG！",
                tr * 100.0
            );
        }
        let b = analyze_alpha(&base_path)?;
        let hotspot = norm(b.top_left_x, b.top_left_y, b.width, b.height);
        let pivot = norm(
            (b.min_x + b.max_x) / 2,
            (b.min_y + b.max_y) / 2,
            b.width,
            b.height,
        );

        let manifest = SkinManifest {
            name: "Nano Banana 3 Chibi Mage (Single-Layer Preview)".to_string(),
            source_model: source_model.to_string(),
            canvas_size: w.max(h),
            display_size: 136,
            hotspot,
            pointer_mode: PointerMode::WandTip,
            layers: vec![LayerSpec {
                id: "base_mage".into(),
                role: LayerRole::Body,
                file: "base_mage.png".into(),
                z_order: 20,
                pivot,
                offset: [0.0, 0.0],
                spring_stiffness: 180.0,
                spring_damping: 14.0,
                motion_scale: 1.0,
            }],
            head_variants: HashMap::new(),
            body_variants: HashMap::new(),
            peek_poses: HashMap::new(),
        };

        let manifest_path = out_dir.join("manifest.json");
        let manifest_json = serde_json::to_string_pretty(&manifest)
            .map_err(|e| format!("序列化 manifest.json 失败: {e}"))?;
        std::fs::write(&manifest_path, manifest_json)
            .map_err(|e| format!("写入 manifest.json 失败: {e}"))?;

        println!(
            "\n打包完成（单层预览模式）！\n\
             - 清单路径: {}\n\
             - 自动测算热点: ({:.3}, {:.3})\n\
             - 立即运行: .\\target\\release\\mage_cursor.exe",
            manifest_path.display(),
            hotspot[0],
            hotspot[1]
        );
        return Ok(());
    }

    Err(format!(
        "在 {} 中未找到素材文件。\n请放入以下文件之一后重试：\n  - 完整 5 层: cloak.png, body.png, head.png, hat.png, wand.png（可选 head_blink.png / head_happy.png / head_cast.png）\n  - 或单层抢先预览: base_mage.png",
        out_dir.display()
    ))
}

fn render_alignment_previews(out_dir: &Path) -> Result<(), String> {
    let skin = LoadedSkin::load(out_dir, None)?;
    let mut renderer = MageRenderer::new();

    // Preview 1: Everyday Idle
    let mut st_idle = MageEngineState::new(skin.layers.len());
    st_idle.behavior = BehaviorState::Idle;
    renderer.render(&skin, &st_idle);
    let p1 = out_dir.join("_preview_idle.png");
    renderer
        .pixmap()
        .save_png(&p1)
        .map_err(|e| format!("保存预览图失败: {e}"))?;

    // Preview 2: Panic + Metal Bowl Helmet Slammed On
    let mut st_bowl = MageEngineState::new(skin.layers.len());
    st_bowl.behavior = BehaviorState::Drag;
    st_bowl.force_bowl_preview = true;
    st_bowl.bowl_drop_spring.value = 1.0;
    st_bowl.bowl_opacity = 1.0;
    renderer.render(&skin, &st_bowl);
    let p2 = out_dir.join("_preview_bowl_panic.png");
    renderer
        .pixmap()
        .save_png(&p2)
        .map_err(|e| format!("保存铁盆预览图失败: {e}"))?;

    // Preview 3: Cyber Wooden-Fish Bonk ("功德 +1" + shockwave + bowl + optional spoon)
    let mut st_muyu = MageEngineState::new(skin.layers.len());
    st_muyu.muyu_mode = true;
    st_muyu.force_bowl_preview = true;
    st_muyu.force_spoon_preview = true;
    st_muyu.bowl_drop_spring.value = 1.0;
    st_muyu.bowl_opacity = 1.0;
    st_muyu.spoon_opacity = 1.0;
    if let Some(bowl_spec) = skin.layers.iter().find(|l| l.spec.role == LayerRole::Bowl) {
        let bx = (bowl_spec.spec.pivot[0] - skin.manifest.hotspot[0]) * skin.display_size as f32;
        let by = ((bowl_spec.spec.pivot[1] - 0.14) - skin.manifest.hotspot[1])
            * skin.display_size as f32;
        st_muyu.bowl_top_offset = [bx, by];
    }
    st_muyu.trigger_muyu_bonk();
    // Advance 90ms so "功德 +1" floats nicely above the steel bowl and wave expands
    let layer_specs: Vec<_> = skin.layers.iter().map(|l| l.spec.clone()).collect();
    for _ in 0..6 {
        st_muyu.update(
            &mage_cursor::state::InputSnapshot {
                cursor_x: 0,
                cursor_y: 0,
                left_down: false,
                right_down: false,
                middle_down: false,
                scroll_delta: 0.0,
                os_cursor: mage_cursor::state::OsCursorKind::Arrow,
                keystrokes: 0,
                app_context: mage_cursor::context::AppContext::Normal,
                is_late_night: false,
                schedule_alert: mage_cursor::context::ScheduleAlert::None,
                focus_pos: None,
            },
            &layer_specs,
            0.016,
        );
    }
    renderer.render(&skin, &st_muyu);
    let p3 = out_dir.join("_preview_muyu_bonk.png");
    renderer
        .pixmap()
        .save_png(&p3)
        .map_err(|e| format!("保存赛博敲木鱼预览图失败: {e}"))?;

    // Preview 4: 10-hit Giant Bowl Screen-Slam Hit-Stop (t = 0.44s, 4.4x unclipped!)
    let mut st_throw = MageEngineState::new(skin.layers.len());
    st_throw.muyu_mode = true;
    st_throw.rage_phase = mage_cursor::state::RagePhase::ThrowingBowl;
    st_throw.rage_phase_timer = 0.44;
    st_throw.screen_impact_flash = 0.92;
    st_throw.bowl_opacity = 1.0;
    renderer.render(&skin, &st_throw);
    let p4 = out_dir.join("_preview_bowl_throw.png");
    renderer
        .pixmap()
        .save_png(&p4)
        .map_err(|e| format!("保存铁盆砸屏预览图失败: {e}"))?;

    println!(
        "      已生成合成校验预览图: {}, {}, {}, {}",
        p1.display(),
        p2.display(),
        p3.display(),
        p4.display()
    );
    Ok(())
}

fn main() {
    let args = parse_args();

    if args.pack_only {
        if let Err(e) = pack_local_assets(
            &args.out_dir,
            "gemini-nano-banana-3-web",
            args.skin_name.as_deref(),
        ) {
            eprintln!("打包失败: {e}");
            std::process::exit(1);
        }
        return;
    }

    let api_key = match load_env_value("GEMINI_API_KEY") {
        Some(k) => k,
        None => {
            eprintln!(
                "错误: 未找到有效的 GEMINI_API_KEY。\n\
                 请任选一种方式配置（需 Paid Tier Key 才能调用 gemini-nano-banana-3）：\n\
                 1. 在当前目录创建 .env 文件并写入: GEMINI_API_KEY=你的密钥\n\
                 2. 在 PowerShell 运行: $env:GEMINI_API_KEY=\"你的密钥\"\n\
                 配置完成后重新运行: cargo run --release --bin gen_mage"
            );
            std::process::exit(1);
        }
    };

    let base_url =
        load_env_value("GEMINI_API_BASE").unwrap_or_else(|| DEFAULT_BASE_URL.to_string());
    if let Err(e) = std::fs::create_dir_all(&args.out_dir) {
        eprintln!("创建输出目录 {} 失败: {e}", args.out_dir.display());
        std::process::exit(1);
    }

    // Nano Banana 3 skill requires >= 300s timeout for multi-layer decomposition
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(360))
        .build();

    let base_path = args.out_dir.join("base_mage.png");
    let mut last_interaction_id: Option<String> = None;

    // -------------------------------------------------------------------------
    // Stage 1: Generate master transparent 2D chibi mage illustration
    // -------------------------------------------------------------------------
    let (canvas_w, _canvas_h) = if args.skip_base && base_path.exists() {
        println!("[1/4] 复用已有原画: {}", base_path.display());
        let (w, h, _) = decode_png_rgba(&base_path).expect("读取已有 base_mage.png 失败");
        (w, h)
    } else {
        println!(
            "[1/4] 正在调用 {} 生成透明底 2D Q版魔法师主立绘 ({})...",
            args.model, args.image_size
        );
        let base_prompt = format!(
            "2D anime cel-shaded chibi game sprite of a {}, designed specifically as an interactive Live2D desktop mouse cursor. \
             STRICT COMPOSITION: Full-body 2-head-tall chibi character floating cleanly in the lower-right 65% of the 1:1 square canvas, \
             holding a sleek magic wand pointing diagonally toward the upper-left corner so the glowing golden star crystal at the wand tip sits clearly around 18%-22% from top and 18%-22% from left. \
             Clear silhouette with crisp dark-colored anime lineart, vibrant high-contrast flat/cel shading readable at 128px size, big expressive bright eyes looking slightly toward the wand tip, \
             completely transparent background, ZERO drop shadow, ZERO ground floor, ZERO border, ZERO text, ZERO watermark.",
            args.theme_hint
        );

        let body = json!({
            "model": args.model,
            "input": base_prompt,
            "response_modalities": ["text", "image"],
            "generation_config": { "thinking_level": "high" },
            "response_format": {
                "type": "image",
                "background": "transparent",
                "mime_type": "image/png",
                "aspect_ratio": "1:1",
                "image_size": args.image_size
            }
        });

        let out = match call_banana3(&agent, &base_url, &api_key, body) {
            Ok(o) => o,
            Err(e) => {
                eprintln!("生成主立绘失败: {e}");
                std::process::exit(1);
            }
        };
        last_interaction_id = out.id;
        let (w, h) = save_clean_rgba_png(&out.images[0], &base_path)
            .expect("保存 base_mage.png 失败");
        println!("      已保存主立绘: {} ({}x{})", base_path.display(), w, h);
        (w, h)
    };

    let base_bytes = std::fs::read(&base_path).expect("读取 base_mage.png 失败");
    let base_b64 = B64.encode(&base_bytes);

    // -------------------------------------------------------------------------
    // Stage 2: Native Banana 3 registered layer decomposition (with per-part fallback)
    // -------------------------------------------------------------------------
    println!("[2/4] 正在调用 {} 进行 Live2D 对齐图层分解 (5层: 披风/身体/头部/魔法帽/魔杖)...", args.model);
    let layer_targets = [
        (
            "cloak",
            LayerRole::Cloak,
            "ONLY the flowing back cloak / cape and back hair layer behind the character. Keep exact same 1:1 pixel coordinates as the reference image without cropping, scaling, or re-centering. Cleanly inpaint occluded areas behind the torso. Transparent background.",
        ),
        (
            "body",
            LayerRole::Body,
            "ONLY the chibi mage robe torso, collar, sleeves, and hands/arms (WITHOUT the head, WITHOUT the hat, WITHOUT the back cloak, and WITHOUT the wand). Keep exact same 1:1 pixel coordinates as the reference image without cropping, scaling, or re-centering. Cleanly inpaint the neck/shoulder area hidden behind the head and wand. Transparent background.",
        ),
        (
            "head",
            LayerRole::Head,
            "ONLY the chibi mage head, face, open anime eyes, mouth, and front hair bangs (WITHOUT the wizard hat, WITHOUT the body, WITHOUT the wand). Keep exact same 1:1 pixel coordinates as the reference image without cropping, scaling, or re-centering. Cleanly inpaint the top forehead/hair hidden beneath the hat brim. Transparent background.",
        ),
        (
            "hat",
            LayerRole::Hat,
            "ONLY the oversized pointed wizard/mage hat with its decorative band and star ornaments (WITHOUT the head, face, body, or wand). Keep exact same 1:1 pixel coordinates as the reference image without cropping, scaling, or re-centering. Transparent background.",
        ),
        (
            "wand",
            LayerRole::Wand,
            "ONLY the magic wand with its glowing star crystal tip pointing upper-left (WITHOUT the hands, body, head, cloak, or hat). Keep exact same 1:1 pixel coordinates as the reference image without cropping, scaling, or re-centering. Cleanly inpaint the grip section hidden behind the hand. Transparent background.",
        ),
    ];

    let decomp_prompt = "Decompose this 2D chibi mage sprite into 5 separate full-canvas registered transparent PNG layers for Live2D rigging. \
        DO NOT re-center, crop, or scale ANY layer; every single output image MUST preserve exact 1:1 pixel alignment with the input image and cleanly inpaint occluded regions behind overlapping parts. \
        Output the 5 PNG layers in this exact order: \
        1) Back cloak and back hair only, \
        2) Robe body torso and hands only (inpainted neck), \
        3) Head, face with open eyes, and front hair only (inpainted top hair under hat), \
        4) Pointed wizard hat only, \
        5) Magic wand with glowing star tip only (inpainted handle).";

    let mut decomp_body = json!({
        "model": args.model,
        "input": [
            { "type": "image", "mime_type": "image/png", "data": base_b64 },
            { "type": "text", "text": decomp_prompt }
        ],
        "response_modalities": ["text", "image"],
        "generation_config": { "thinking_level": "high" },
        "response_format": {
            "type": "image",
            "background": "transparent",
            "mime_type": "image/png",
            "aspect_ratio": "1:1",
            "image_size": args.image_size
        }
    });
    if let Some(ref prev) = last_interaction_id {
        decomp_body["previous_interaction_id"] = json!(prev);
    }

    let mut extracted_count = 0usize;
    match call_banana3(&agent, &base_url, &api_key, decomp_body) {
        Ok(out) if out.images.len() >= 5 => {
            println!("      原生单次调用直接返回 {} 个对齐图层！", out.images.len());
            for (idx, (name, _, _)) in layer_targets.iter().enumerate() {
                let p = args.out_dir.join(format!("{name}.png"));
                save_clean_rgba_png(&out.images[idx], &p).expect("保存拆层 PNG 失败");
                println!("      已保存图层: {}", p.display());
                extracted_count += 1;
            }
        }
        Ok(out) => {
            println!(
                "      单次调用返回 {} 张图（不足 5 层），自动切换为逐部件像素锁位提取模式...",
                out.images.len()
            );
        }
        Err(e) => {
            println!("      单次多图层拆解未成功 ({e})，自动切换为逐部件像素锁位提取模式...");
        }
    }

    if extracted_count < 5 {
        for (name, _, part_prompt) in &layer_targets {
            println!("      正在提取对齐透明图层: {name}.png ...");
            let body = json!({
                "model": args.model,
                "input": [
                    { "type": "image", "mime_type": "image/png", "data": base_b64 },
                    { "type": "text", "text": part_prompt }
                ],
                "response_modalities": ["text", "image"],
                "generation_config": { "thinking_level": "high" },
                "response_format": {
                    "type": "image",
                    "background": "transparent",
                    "mime_type": "image/png",
                    "aspect_ratio": "1:1",
                    "image_size": args.image_size
                }
            });
            let out = call_banana3(&agent, &base_url, &api_key, body)
                .unwrap_or_else(|e| panic!("提取图层 {name} 失败: {e}"));
            let p = args.out_dir.join(format!("{name}.png"));
            save_clean_rgba_png(&out.images[0], &p).expect("保存图层 PNG 失败");
            println!("      已保存: {}", p.display());
        }
    }

    // -------------------------------------------------------------------------
    // Stage 3: Expression variants for the Head layer (blink, happy, cast)
    // -------------------------------------------------------------------------
    let mut head_variants = HashMap::new();
    if !args.skip_variants {
        println!("[3/4] 正在生成头部表情差分 (眨眼/打盹, 冲刺星星眼, 施法专注)...");
        let head_path = args.out_dir.join("head.png");
        let head_b64 = B64.encode(std::fs::read(&head_path).expect("读取 head.png 失败"));
        let variant_specs = [
            (
                "blink",
                "head_blink.png",
                "Edit ONLY the eyes on this isolated chibi mage head so both eyes are gently closed in a peaceful blink/sleep expression with a soft calm smile. Keep the EXACT same head silhouette, hair strands, shading, and 1:1 pixel position on the transparent canvas. DO NOT crop, scale, or shift anything.",
            ),
            (
                "happy",
                "head_happy.png",
                "Edit ONLY the face expression on this isolated chibi mage head to excited sparkling starry eyes and a cheerful open smile. Keep the EXACT same head silhouette, hair strands, shading, and 1:1 pixel position on the transparent canvas. DO NOT crop, scale, or shift anything.",
            ),
            (
                "cast",
                "head_cast.png",
                "Edit ONLY the face expression on this isolated chibi mage head to a focused spell-casting look with determined bright eyes and a small surprised/chanting 'o' mouth. Keep the EXACT same head silhouette, hair strands, shading, and 1:1 pixel position on the transparent canvas. DO NOT crop, scale, or shift anything.",
            ),
        ];

        for (key, fname, prompt) in &variant_specs {
            println!("      正在生成表情差分: {fname} ...");
            let body = json!({
                "model": args.model,
                "input": [
                    { "type": "image", "mime_type": "image/png", "data": head_b64 },
                    { "type": "text", "text": prompt }
                ],
                "response_modalities": ["text", "image"],
                "generation_config": { "thinking_level": "medium" },
                "response_format": {
                    "type": "image",
                    "background": "transparent",
                    "mime_type": "image/png",
                    "aspect_ratio": "1:1",
                    "image_size": args.image_size
                }
            });
            match call_banana3(&agent, &base_url, &api_key, body) {
                Ok(out) => {
                    let p = args.out_dir.join(fname);
                    save_clean_rgba_png(&out.images[0], &p).expect("保存表情差分 PNG 失败");
                    head_variants.insert((*key).to_string(), (*fname).to_string());
                    println!("      已保存: {}", p.display());
                }
                Err(e) => {
                    eprintln!("      警告: 表情差分 {fname} 生成失败 ({e})，将跳过该差分。");
                }
            }
        }
    } else {
        println!("[3/4] 已跳过表情差分生成 (--skip-variants)。");
    }

    // -------------------------------------------------------------------------
    // Stage 4: Auto-detect wand tip hotspot & per-layer rotation pivots -> manifest.json
    // -------------------------------------------------------------------------
    println!("[4/4] 正在自动测算魔杖尖端热点坐标与各图层弹簧锚点...");
    let cloak_b = analyze_alpha(&args.out_dir.join("cloak.png")).expect("分析 cloak.png 失败");
    let body_b = analyze_alpha(&args.out_dir.join("body.png")).expect("分析 body.png 失败");
    let head_b = analyze_alpha(&args.out_dir.join("head.png")).expect("分析 head.png 失败");
    let hat_b = analyze_alpha(&args.out_dir.join("hat.png")).expect("分析 hat.png 失败");
    let wand_b = analyze_alpha(&args.out_dir.join("wand.png")).expect("分析 wand.png 失败");

    let norm = |x: u32, y: u32, w: u32, h: u32| -> [f32; 2] {
        [x as f32 / w.max(1) as f32, y as f32 / h.max(1) as f32]
    };

    // Wand tip is the upper-leftmost opaque pixel of wand.png
    let hotspot = norm(wand_b.top_left_x, wand_b.top_left_y, wand_b.width, wand_b.height);

    // Intuitive Live2D-style pivot points derived from bounding boxes
    let cloak_pivot = norm(
        (cloak_b.min_x + cloak_b.max_x) / 2,
        cloak_b.min_y + (cloak_b.max_y - cloak_b.min_y) / 6,
        cloak_b.width,
        cloak_b.height,
    );
    let body_pivot = norm(
        (body_b.min_x + body_b.max_x) / 2,
        (body_b.min_y + body_b.max_y) / 2,
        body_b.width,
        body_b.height,
    );
    let head_pivot = norm(
        (head_b.min_x + head_b.max_x) / 2,
        head_b.max_y.saturating_sub((head_b.max_y - head_b.min_y) / 8),
        head_b.width,
        head_b.height,
    );
    let hat_pivot = norm(
        (hat_b.min_x + hat_b.max_x) / 2,
        hat_b.max_y.saturating_sub((hat_b.max_y - hat_b.min_y) / 6),
        hat_b.width,
        hat_b.height,
    );
    // Wand pivots around its lower-right grip
    let wand_pivot = norm(
        wand_b.max_x.saturating_sub((wand_b.max_x - wand_b.min_x) / 5),
        wand_b.max_y.saturating_sub((wand_b.max_y - wand_b.min_y) / 5),
        wand_b.width,
        wand_b.height,
    );

    let manifest = SkinManifest {
        name: "Nano Banana 3 Chibi Mage".to_string(),
        source_model: args.model,
        canvas_size: canvas_w,
        display_size: 136,
        hotspot,
        pointer_mode: PointerMode::WandTip,
        layers: vec![
            LayerSpec {
                id: "cloak".into(),
                role: LayerRole::Cloak,
                file: "cloak.png".into(),
                z_order: 10,
                pivot: cloak_pivot,
                offset: [0.0, 0.0],
                spring_stiffness: 110.0,
                spring_damping: 10.5,
                motion_scale: 1.35,
            },
            LayerSpec {
                id: "body".into(),
                role: LayerRole::Body,
                file: "body.png".into(),
                z_order: 20,
                pivot: body_pivot,
                offset: [0.0, 0.0],
                spring_stiffness: 190.0,
                spring_damping: 16.0,
                motion_scale: 0.75,
            },
            LayerSpec {
                id: "head".into(),
                role: LayerRole::Head,
                file: "head.png".into(),
                z_order: 30,
                pivot: head_pivot,
                offset: [0.0, 0.0],
                spring_stiffness: 170.0,
                spring_damping: 14.0,
                motion_scale: 0.90,
            },
            LayerSpec {
                id: "hat".into(),
                role: LayerRole::Hat,
                file: "hat.png".into(),
                z_order: 40,
                pivot: hat_pivot,
                offset: [0.0, 0.0],
                spring_stiffness: 130.0,
                spring_damping: 9.5,
                motion_scale: 1.50,
            },
            LayerSpec {
                id: "wand".into(),
                role: LayerRole::Wand,
                file: "wand.png".into(),
                z_order: 50,
                pivot: wand_pivot,
                offset: [0.0, 0.0],
                spring_stiffness: 260.0,
                spring_damping: 18.0,
                motion_scale: 0.55,
            },
        ],
        head_variants,
        body_variants: HashMap::new(),
        peek_poses: HashMap::new(),
    };

    let manifest_path = args.out_dir.join("manifest.json");
    let manifest_json =
        serde_json::to_string_pretty(&manifest).expect("序列化 manifest.json 失败");
    std::fs::write(&manifest_path, manifest_json).expect("写入 manifest.json 失败");

    println!(
        "\n完成！魔法师分层皮肤包已生成至: {}\n\
         - 自动测算魔杖热点: ({:.3}, {:.3})\n\
         - 立即运行替代光标: cargo run --release --bin mage_cursor",
        manifest_path.display(),
        hotspot[0],
        hotspot[1]
    );
}
