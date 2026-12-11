use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Cursor};
use std::path::{Path, PathBuf};
use tiny_skia::{IntSize, Pixmap};

pub const RGB_BOWL_FRAME_COUNT: usize = 12;

/// Built-in skins that can be compiled directly into the standalone `.exe`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltinSkin {
    FatFish,
    Hajimi,
    DragonGirl,
}

impl BuiltinSkin {
    pub fn id(self) -> &'static str {
        match self {
            Self::FatFish => "fat_fish",
            Self::Hajimi => "hajimi",
            Self::DragonGirl => "dragon_girl",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::FatFish => "DeepSeek 大肥鱼",
            Self::Hajimi => "哈基米猫娘",
            Self::DragonGirl => "白紫龙娘",
        }
    }

    pub fn from_id(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "fat_fish" | "fatfish" => Some(Self::FatFish),
            "hajimi" => Some(Self::Hajimi),
            "dragon_girl" | "dragongirl" | "dragon" => Some(Self::DragonGirl),
            _ => None,
        }
    }

    pub fn to_u32(self) -> u32 {
        match self {
            Self::FatFish => 1,
            Self::Hajimi => 2,
            Self::DragonGirl => 3,
        }
    }

    pub fn from_u32(v: u32) -> Option<Self> {
        match v {
            1 => Some(Self::FatFish),
            2 => Some(Self::Hajimi),
            3 => Some(Self::DragonGirl),
            _ => None,
        }
    }

    pub fn is_embedded(self) -> bool {
        match self {
            Self::FatFish => cfg!(feature = "embed-fat-fish"),
            Self::Hajimi => cfg!(feature = "embed-hajimi"),
            Self::DragonGirl => cfg!(feature = "embed-dragon-girl"),
        }
    }

    /// Returns all built-in skins compiled into this binary in display order.
    pub fn available() -> Vec<Self> {
        let mut out = Vec::new();
        for s in [Self::FatFish, Self::Hajimi, Self::DragonGirl] {
            if s.is_embedded() {
                out.push(s);
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayerRole {
    Tail,
    BackHair,
    Cloak,
    Body,
    Head,
    Hat,
    Bowl,
    Spoon,
    Wand,
    Extra,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PointerMode {
    #[default]
    WandTip,
    MiniArrow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerSpec {
    pub id: String,
    pub role: LayerRole,
    pub file: String,
    pub z_order: i32,
    /// Normalized [0.0..1.0] rotation/spring pivot inside the source canvas
    pub pivot: [f32; 2],
    /// Optional fine-tuning offset in normalized canvas coordinates
    #[serde(default)]
    pub offset: [f32; 2],
    /// 2nd-order spring stiffness (0 = no independent spring)
    pub spring_stiffness: f32,
    /// 2nd-order spring damping
    pub spring_damping: f32,
    /// Motion responsiveness multiplier
    pub motion_scale: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkinManifest {
    pub name: String,
    pub source_model: String,
    pub canvas_size: u32,
    pub display_size: u32,
    /// Normalized [0.0..1.0] click hotspot inside the source canvas
    pub hotspot: [f32; 2],
    #[serde(default)]
    pub pointer_mode: PointerMode,
    pub layers: Vec<LayerSpec>,
    /// Expression overrides for the Head layer:
    /// e.g. "idle", "laugh", "blink", "smug", "loading", "panic", "bonk", "angry"
    #[serde(default)]
    pub head_variants: HashMap<String, String>,
    /// Pose overrides for the Body layer:
    /// e.g. "eat" (holding rice bowl), "sleep" (lying down), "hold_bowl" (hoisting steel bowl)
    #[serde(default)]
    pub body_variants: HashMap<String, String>,
    /// Full-character directional peeking & easter-egg poses
    #[serde(default)]
    pub peek_poses: HashMap<String, String>,
}

pub struct LoadedLayer {
    pub spec: LayerSpec,
    pub pixmap: Pixmap,
}

pub struct LoadedSkin {
    pub manifest: SkinManifest,
    pub root_dir: PathBuf,
    pub layers: Vec<LoadedLayer>,
    pub head_variants: HashMap<String, Pixmap>,
    pub body_variants: HashMap<String, Pixmap>,
    pub peek_poses: HashMap<String, Pixmap>,
    /// 24K Gold metallic recolor of the Banana 3 steel bowl (unlocked at 100 bonks!)
    pub golden_bowl_pixmap: Option<Pixmap>,
    /// 12 pre-rendered Cyber RGB Neon metallic hue frames (unlocked at 500 bonks, 0ms runtime tint cost!)
    pub rgb_bowl_pixmaps: Vec<Pixmap>,
    /// Logical display-space (px at 96 DPI) click hotspot relative to character image top-left
    pub hotspot_px: [f32; 2],
    /// Logical display size (px at 96 DPI)
    pub display_size: u32,
    /// Effective monitor DPI scale factor (1.0 ..= 2.25) used when rasterizing textures
    pub dpi_scale: f32,
}

impl LoadedSkin {
    pub fn load(dir: &Path, display_override: Option<u32>) -> Result<Self, String> {
        Self::load_with_dpi(dir, display_override, 1.0)
    }

    pub fn load_with_dpi(
        dir: &Path,
        display_override: Option<u32>,
        dpi_scale: f32,
    ) -> Result<Self, String> {
        let dpi_scale = dpi_scale.clamp(1.0, 2.25);
        let manifest_path = dir.join("manifest.json");
        if !manifest_path.exists() {
            return Err(format!(
                "未找到 Banana 3 角色皮肤清单: {}\n请先运行 `gen_mage.exe --pack-only --out {}` 生成清单。",
                manifest_path.display(),
                dir.display()
            ));
        }

        let raw = std::fs::read_to_string(&manifest_path)
            .map_err(|e| format!("读取 {} 失败: {e}", manifest_path.display()))?;
        let manifest: SkinManifest = serde_json::from_str(raw.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("解析 manifest.json 失败: {e}"))?;

        let display_size = display_override
            .unwrap_or(manifest.display_size)
            .clamp(48, 256);
        let phys_char_tex = ((display_size as f32 * dpi_scale).round() as u32).clamp(48, 512);
        let phys_bowl_tex = ((display_size as f32 * 3.0 * dpi_scale).round() as u32).clamp(144, 512);

        let mut specs = manifest.layers.clone();
        specs.sort_by_key(|l| l.z_order);

        let mut golden_bowl_pixmap = None;
        let mut rgb_bowl_pixmaps = Vec::new();
        let mut layers = Vec::with_capacity(specs.len());
        for spec in specs {
            let p = dir.join(&spec.file);
            if !p.exists() {
                return Err(format!(
                    "缺少图层 PNG 文件: {}（请检查文件名或重新运行 gen_mage --pack-only）",
                    p.display()
                ));
            }
            let tex_size = if spec.role == LayerRole::Bowl {
                phys_bowl_tex
            } else {
                phys_char_tex
            };
            let pixmap = load_png_scaled(&p, tex_size)?;
            if spec.role == LayerRole::Bowl {
                golden_bowl_pixmap = tint_pixmap_24k_gold(&pixmap);
                rgb_bowl_pixmaps = build_rgb_neon_bowl_frames(&pixmap);
            }
            layers.push(LoadedLayer { spec, pixmap });
        }

        let mut head_variants = HashMap::new();
        for (key, file_name) in &manifest.head_variants {
            let p = dir.join(file_name);
            if p.exists() {
                if let Ok(pm) = load_png_scaled(&p, phys_char_tex) {
                    head_variants.insert(key.clone(), pm);
                }
            }
        }

        let mut body_variants = HashMap::new();
        for (key, file_name) in &manifest.body_variants {
            let p = dir.join(file_name);
            if p.exists() {
                if let Ok(pm) = load_png_scaled(&p, phys_char_tex) {
                    body_variants.insert(key.clone(), pm);
                }
            }
        }

        let mut peek_poses = HashMap::new();
        for (key, file_name) in &manifest.peek_poses {
            let p = dir.join(file_name);
            if p.exists() {
                if let Ok(pm) = load_png_scaled(&p, phys_char_tex) {
                    peek_poses.insert(key.clone(), pm);
                }
            }
        }

        let hotspot_px = [
            manifest.hotspot[0] * display_size as f32,
            manifest.hotspot[1] * display_size as f32,
        ];

        Ok(Self {
            manifest,
            root_dir: dir.to_path_buf(),
            layers,
            head_variants,
            body_variants,
            peek_poses,
            golden_bowl_pixmap,
            rgb_bowl_pixmaps,
            hotspot_px,
            display_size,
            dpi_scale,
        })
    }

    #[cfg(feature = "embed-fat-fish")]
    pub fn load_embedded_fat_fish(display_override: Option<u32>) -> Result<Self, String> {
        Self::load_builtin_with_dpi(BuiltinSkin::FatFish, display_override, 1.0)
    }

    #[cfg(feature = "embed-fat-fish")]
    pub fn load_embedded_fat_fish_with_dpi(
        display_override: Option<u32>,
        dpi_scale: f32,
    ) -> Result<Self, String> {
        Self::load_builtin_with_dpi(BuiltinSkin::FatFish, display_override, dpi_scale)
    }

    pub fn load_builtin(
        builtin: BuiltinSkin,
        display_override: Option<u32>,
    ) -> Result<Self, String> {
        Self::load_builtin_with_dpi(builtin, display_override, 1.0)
    }

    pub fn load_builtin_with_dpi(
        builtin: BuiltinSkin,
        display_override: Option<u32>,
        dpi_scale: f32,
    ) -> Result<Self, String> {
        macro_rules! embed_skin_bundle {
            ($dir:literal) => {{
                const MANIFEST_JSON: &str =
                    include_str!(concat!("../assets/", $dir, "/manifest.json"));
                const FILES: &[(&str, &[u8])] = &[
                    ("tail.png", include_bytes!(concat!("../assets/", $dir, "/tail.png"))),
                    ("back_hair.png", include_bytes!(concat!("../assets/", $dir, "/back_hair.png"))),
                    ("body.png", include_bytes!(concat!("../assets/", $dir, "/body.png"))),
                    ("bowl.png", include_bytes!(concat!("../assets/", $dir, "/bowl.png"))),
                    ("spoon.png", include_bytes!(concat!("../assets/", $dir, "/spoon.png"))),
                    ("head_idle.png", include_bytes!(concat!("../assets/", $dir, "/head_idle.png"))),
                    ("head_laugh.png", include_bytes!(concat!("../assets/", $dir, "/head_laugh.png"))),
                    ("head_blink.png", include_bytes!(concat!("../assets/", $dir, "/head_blink.png"))),
                    ("head_smug.png", include_bytes!(concat!("../assets/", $dir, "/head_smug.png"))),
                    ("head_loading.png", include_bytes!(concat!("../assets/", $dir, "/head_loading.png"))),
                    ("head_panic.png", include_bytes!(concat!("../assets/", $dir, "/head_panic.png"))),
                    ("head_bonk.png", include_bytes!(concat!("../assets/", $dir, "/head_bonk.png"))),
                    ("head_angry.png", include_bytes!(concat!("../assets/", $dir, "/head_angry.png"))),
                    ("body_eat.png", include_bytes!(concat!("../assets/", $dir, "/body_eat.png"))),
                    ("body_hold_bowl.png", include_bytes!(concat!("../assets/", $dir, "/body_hold_bowl.png"))),
                    ("body_sleep.png", include_bytes!(concat!("../assets/", $dir, "/body_sleep.png"))),
                    ("peek_down.png", include_bytes!(concat!("../assets/", $dir, "/peek_down.png"))),
                    ("peek_side.png", include_bytes!(concat!("../assets/", $dir, "/peek_side.png"))),
                    ("peek_up.png", include_bytes!(concat!("../assets/", $dir, "/peek_up.png"))),
                    ("sleep_flat.png", include_bytes!(concat!("../assets/", $dir, "/sleep_flat.png"))),
                    ("baby_whale.png", include_bytes!(concat!("../assets/", $dir, "/baby_whale.png"))),
                    ("sulk_back.png", include_bytes!(concat!("../assets/", $dir, "/sulk_back.png"))),
                    ("tease_tongue.png", include_bytes!(concat!("../assets/", $dir, "/tease_tongue.png"))),
                    ("idle_yawn.png", include_bytes!(concat!("../assets/", $dir, "/idle_yawn.png"))),
                    ("idle_comb.png", include_bytes!(concat!("../assets/", $dir, "/idle_comb.png"))),
                    ("walk_side_1.png", include_bytes!(concat!("../assets/", $dir, "/walk_side_1.png"))),
                    ("walk_side_2.png", include_bytes!(concat!("../assets/", $dir, "/walk_side_2.png"))),
                    ("walk_side_3.png", include_bytes!(concat!("../assets/", $dir, "/walk_side_3.png"))),
                    ("walk_side_4.png", include_bytes!(concat!("../assets/", $dir, "/walk_side_4.png"))),
                ];
                Self::load_embedded_bundle_with_dpi(
                    MANIFEST_JSON,
                    FILES,
                    builtin.id(),
                    display_override,
                    dpi_scale,
                )
            }};
        }

        match builtin {
            BuiltinSkin::FatFish => {
                #[cfg(feature = "embed-fat-fish")]
                {
                    embed_skin_bundle!("fat_fish_embedded")
                }
                #[cfg(not(feature = "embed-fat-fish"))]
                {
                    let _ = (display_override, dpi_scale);
                    Err("当前可执行文件未编译内嵌 fat_fish 皮肤".to_string())
                }
            }
            BuiltinSkin::Hajimi => {
                #[cfg(feature = "embed-hajimi")]
                {
                    embed_skin_bundle!("hajimi_embedded")
                }
                #[cfg(not(feature = "embed-hajimi"))]
                {
                    let _ = (display_override, dpi_scale);
                    Err("当前可执行文件未编译内嵌 hajimi 皮肤".to_string())
                }
            }
            BuiltinSkin::DragonGirl => {
                #[cfg(feature = "embed-dragon-girl")]
                {
                    embed_skin_bundle!("dragon_girl_embedded")
                }
                #[cfg(not(feature = "embed-dragon-girl"))]
                {
                    let _ = (display_override, dpi_scale);
                    Err("当前可执行文件未编译内嵌 dragon_girl 皮肤".to_string())
                }
            }
        }
    }

    fn load_embedded_bundle_with_dpi(
        manifest_json: &str,
        files: &[(&str, &'static [u8])],
        builtin_id: &str,
        display_override: Option<u32>,
        dpi_scale: f32,
    ) -> Result<Self, String> {
        let dpi_scale = dpi_scale.clamp(1.0, 2.25);

        let find_bytes = |name: &str| -> Result<&'static [u8], String> {
            files
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| *v)
                .ok_or_else(|| format!("内嵌皮肤 {builtin_id} 缺少文件: {name}"))
        };

        let manifest: SkinManifest =
            serde_json::from_str(manifest_json.trim_start_matches('\u{feff}'))
                .map_err(|e| format!("解析内嵌 {builtin_id} manifest.json 失败: {e}"))?;

        let display_size = display_override
            .unwrap_or(manifest.display_size)
            .clamp(48, 256);
        let phys_char_tex = ((display_size as f32 * dpi_scale).round() as u32).clamp(48, 512);
        let phys_bowl_tex = ((display_size as f32 * 3.0 * dpi_scale).round() as u32).clamp(144, 512);

        let mut specs = manifest.layers.clone();
        specs.sort_by_key(|l| l.z_order);

        let mut golden_bowl_pixmap = None;
        let mut rgb_bowl_pixmaps = Vec::new();
        let mut layers = Vec::with_capacity(specs.len());
        for spec in specs {
            let tex_size = if spec.role == LayerRole::Bowl {
                phys_bowl_tex
            } else {
                phys_char_tex
            };
            let raw = find_bytes(&spec.file)?;
            let pixmap = load_png_scaled_bytes(raw, tex_size, &spec.file)?;
            if spec.role == LayerRole::Bowl {
                golden_bowl_pixmap = tint_pixmap_24k_gold(&pixmap);
                rgb_bowl_pixmaps = build_rgb_neon_bowl_frames(&pixmap);
            }
            layers.push(LoadedLayer { spec, pixmap });
        }

        let mut head_variants = HashMap::new();
        for (key, file_name) in &manifest.head_variants {
            if let Ok(raw) = find_bytes(file_name) {
                if let Ok(pm) = load_png_scaled_bytes(raw, phys_char_tex, file_name) {
                    head_variants.insert(key.clone(), pm);
                }
            }
        }

        let mut body_variants = HashMap::new();
        for (key, file_name) in &manifest.body_variants {
            if let Ok(raw) = find_bytes(file_name) {
                if let Ok(pm) = load_png_scaled_bytes(raw, phys_char_tex, file_name) {
                    body_variants.insert(key.clone(), pm);
                }
            }
        }

        let mut peek_poses = HashMap::new();
        for (key, file_name) in &manifest.peek_poses {
            if let Ok(raw) = find_bytes(file_name) {
                if let Ok(pm) = load_png_scaled_bytes(raw, phys_char_tex, file_name) {
                    peek_poses.insert(key.clone(), pm);
                }
            }
        }

        let hotspot_px = [
            manifest.hotspot[0] * display_size as f32,
            manifest.hotspot[1] * display_size as f32,
        ];

        Ok(Self {
            manifest,
            root_dir: PathBuf::from(format!("<embedded:{builtin_id}>")),
            layers,
            head_variants,
            body_variants,
            peek_poses,
            golden_bowl_pixmap,
            rgb_bowl_pixmaps,
            hotspot_px,
            display_size,
            dpi_scale,
        })
    }
}

pub fn load_png_scaled_bytes(
    bytes: &[u8],
    target_size: u32,
    label: &str,
) -> Result<Pixmap, String> {
    let (w, h, rgba) = decode_png_rgba_reader(Cursor::new(bytes), label)?;
    rgba_to_scaled_pixmap(&rgba, w, h, target_size)
}

/// Decode a PNG to RGBA8 and smoothly area-average downscale to target_size x target_size,
/// premultiplying alpha for tiny-skia compositing.
pub fn load_png_scaled(path: &Path, target_size: u32) -> Result<Pixmap, String> {
    let (w, h, rgba) = decode_png_rgba(path)?;
    rgba_to_scaled_pixmap(&rgba, w, h, target_size)
}

fn rgba_to_scaled_pixmap(rgba: &[u8], w: u32, h: u32, target_size: u32) -> Result<Pixmap, String> {
    let scaled = if w == target_size && h == target_size {
        rgba.to_vec()
    } else {
        area_resize_rgba(rgba, w, h, target_size, target_size)
    };

    let size = IntSize::from_wh(target_size, target_size)
        .ok_or_else(|| "无效的目标贴图尺寸".to_string())?;
    let mut pixmap = Pixmap::new(size.width(), size.height())
        .ok_or_else(|| "分配 Pixmap 内存失败".to_string())?;

    let dst = pixmap.data_mut();
    for i in 0..(target_size * target_size) as usize {
        let r = scaled[i * 4] as u32;
        let g = scaled[i * 4 + 1] as u32;
        let b = scaled[i * 4 + 2] as u32;
        let a = scaled[i * 4 + 3] as u32;
        dst[i * 4] = ((r * a + 127) / 255) as u8;
        dst[i * 4 + 1] = ((g * a + 127) / 255) as u8;
        dst[i * 4 + 2] = ((b * a + 127) / 255) as u8;
        dst[i * 4 + 3] = a as u8;
    }

    Ok(pixmap)
}

pub fn decode_png_rgba(path: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let file = File::open(path).map_err(|e| format!("打开 {} 失败: {e}", path.display()))?;
    decode_png_rgba_reader(BufReader::new(file), &path.display().to_string())
}

fn decode_png_rgba_reader<R: std::io::Read>(
    reader_in: R,
    label: &str,
) -> Result<(u32, u32, Vec<u8>), String> {
    let mut decoder = png::Decoder::new(reader_in);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("读取 PNG 头失败 ({label}): {e}"))?;

    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("解码 PNG 像素失败 ({label}): {e}"))?;
    let bytes = &buf[..info.buffer_size()];

    let rgba = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in bytes.chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in bytes.chunks_exact(2) {
                out.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for &g in bytes {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        other => {
            return Err(format!("不支持的 PNG 颜色类型 {:?}: {label}", other));
        }
    };

    Ok((info.width, info.height, rgba))
}

/// High-quality box/bilinear resampling in premultiplied space to prevent dark halos on transparent edges.
fn area_resize_rgba(src: &[u8], sw: u32, sh: u32, dw: u32, dh: u32) -> Vec<u8> {
    let mut out = vec![0u8; (dw * dh * 4) as usize];
    let sx_ratio = sw as f32 / dw as f32;
    let sy_ratio = sh as f32 / dh as f32;

    for dy in 0..dh {
        let y0 = dy as f32 * sy_ratio;
        let y1 = ((dy + 1) as f32 * sy_ratio).min(sh as f32);
        let iy0 = y0.floor() as u32;
        let iy1 = (y1.ceil() as u32).min(sh);

        for dx in 0..dw {
            let x0 = dx as f32 * sx_ratio;
            let x1 = ((dx + 1) as f32 * sx_ratio).min(sw as f32);
            let ix0 = x0.floor() as u32;
            let ix1 = (x1.ceil() as u32).min(sw);

            let mut pr = 0.0f32;
            let mut pg = 0.0f32;
            let mut pb = 0.0f32;
            let mut pa = 0.0f32;
            let mut w_sum = 0.0f32;

            for sy in iy0..iy1 {
                let wy = (y1.min((sy + 1) as f32) - y0.max(sy as f32)).max(0.0);
                for sx in ix0..ix1 {
                    let wx = (x1.min((sx + 1) as f32) - x0.max(sx as f32)).max(0.0);
                    let weight = wx * wy;
                    if weight <= 0.0 {
                        continue;
                    }
                    let idx = ((sy * sw + sx) * 4) as usize;
                    let a = src[idx + 3] as f32 / 255.0;
                    pr += (src[idx] as f32) * a * weight;
                    pg += (src[idx + 1] as f32) * a * weight;
                    pb += (src[idx + 2] as f32) * a * weight;
                    pa += a * weight;
                    w_sum += weight;
                }
            }

            let oidx = ((dy * dw + dx) * 4) as usize;
            if w_sum > 0.0 && pa > 1e-4 {
                let avg_a = (pa / w_sum).clamp(0.0, 1.0);
                out[oidx] = (pr / pa).clamp(0.0, 255.0) as u8;
                out[oidx + 1] = (pg / pa).clamp(0.0, 255.0) as u8;
                out[oidx + 2] = (pb / pa).clamp(0.0, 255.0) as u8;
                out[oidx + 3] = (avg_a * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }

    out
}

/// Transform a stainless-steel Banana 3 bowl Pixmap into a rich 24K Gold metallic Pixmap
/// while preserving dark anime outlines and bright specular reflections.
fn tint_pixmap_24k_gold(src: &Pixmap) -> Option<Pixmap> {
    let mut out = Pixmap::new(src.width(), src.height())?;
    let sdata = src.data();
    let ddata = out.data_mut();

    for (dst_px, src_px) in ddata.chunks_exact_mut(4).zip(sdata.chunks_exact(4)) {
        let a = src_px[3];
        if a == 0 {
            continue;
        }
        let af = a as f32 / 255.0;
        let r = (src_px[0] as f32 / af).clamp(0.0, 255.0) / 255.0;
        let g = (src_px[1] as f32 / af).clamp(0.0, 255.0) / 255.0;
        let b = (src_px[2] as f32 / af).clamp(0.0, 255.0) / 255.0;
        let lum = (0.299 * r + 0.587 * g + 0.114 * b).clamp(0.0, 1.0);

        let (gr, gg, gb) = if lum < 0.20 {
            (lum * 1.15, lum * 0.72, lum * 0.20)
        } else if lum > 0.90 {
            let t = (lum - 0.90) / 0.10;
            (1.0, 0.88 + t * 0.12, 0.42 + t * 0.52)
        } else {
            let t = ((lum - 0.20) / 0.70).clamp(0.0, 1.0);
            (
                (0.42 + t * 0.60).clamp(0.0, 1.0),
                (0.24 + t * 0.64).clamp(0.0, 1.0),
                (0.04 + t * 0.30).clamp(0.0, 1.0),
            )
        };

        dst_px[0] = (gr * 255.0 * af).round().clamp(0.0, 255.0) as u8;
        dst_px[1] = (gg * 255.0 * af).round().clamp(0.0, 255.0) as u8;
        dst_px[2] = (gb * 255.0 * af).round().clamp(0.0, 255.0) as u8;
        dst_px[3] = a;
    }

    Some(out)
}

fn hsl_to_rgb(h_deg: f32, s: f32, l: f32) -> (f32, f32, f32) {
    let h = (h_deg.rem_euclid(360.0)) / 60.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
    let (r1, g1, b1) = if h < 1.0 {
        (c, x, 0.0)
    } else if h < 2.0 {
        (x, c, 0.0)
    } else if h < 3.0 {
        (0.0, c, x)
    } else if h < 4.0 {
        (0.0, x, c)
    } else if h < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    let m = l - c * 0.5;
    (
        (r1 + m).clamp(0.0, 1.0),
        (g1 + m).clamp(0.0, 1.0),
        (b1 + m).clamp(0.0, 1.0),
    )
}

/// Pre-compute 12 Cyber RGB Neon metallic frames across the 360° hue wheel (with diagonal iridescent gradient!)
/// while keeping dark outlines and bright anime highlights intact.
fn build_rgb_neon_bowl_frames(src: &Pixmap) -> Vec<Pixmap> {
    let w = src.width().max(1);
    let h = src.height().max(1);
    let sdata = src.data();
    let mut frames = Vec::with_capacity(RGB_BOWL_FRAME_COUNT);

    for f in 0..RGB_BOWL_FRAME_COUNT {
        let base_hue = (f as f32 / RGB_BOWL_FRAME_COUNT as f32) * 360.0;
        let Some(mut out) = Pixmap::new(w, h) else {
            break;
        };
        let ddata = out.data_mut();
        for y in 0..h {
            for x in 0..w {
                let idx = ((y * w + x) * 4) as usize;
                let a = sdata[idx + 3];
                if a == 0 {
                    continue;
                }
                let af = a as f32 / 255.0;
                let r = (sdata[idx] as f32 / af).clamp(0.0, 255.0) / 255.0;
                let g = (sdata[idx + 1] as f32 / af).clamp(0.0, 255.0) / 255.0;
                let b = (sdata[idx + 2] as f32 / af).clamp(0.0, 255.0) / 255.0;
                let lum = (0.299 * r + 0.587 * g + 0.114 * b).clamp(0.0, 1.0);

                // Subtle iridescent spatial gradient across the bowl surface (+85° diagonal sweep)
                let grad = ((x as f32 / w as f32) * 0.65 + (y as f32 / h as f32) * 0.35) * 95.0;
                let hue = base_hue + grad;

                let (nr, ng, nb) = if lum < 0.20 {
                    let (hr, hg, hb) = hsl_to_rgb(hue, 0.70, 0.14);
                    let k = lum / 0.20;
                    (hr * k, hg * k, hb * k)
                } else if lum > 0.88 {
                    let t = (lum - 0.88) / 0.12;
                    let (hr, hg, hb) = hsl_to_rgb(hue, 0.90, 0.76);
                    (
                        hr + (1.0 - hr) * t,
                        hg + (1.0 - hg) * t,
                        hb + (1.0 - hb) * t,
                    )
                } else {
                    let t = ((lum - 0.20) / 0.68).clamp(0.0, 1.0);
                    hsl_to_rgb(hue, 0.92, 0.32 + t * 0.44)
                };

                ddata[idx] = (nr * 255.0 * af).round().clamp(0.0, 255.0) as u8;
                ddata[idx + 1] = (ng * 255.0 * af).round().clamp(0.0, 255.0) as u8;
                ddata[idx + 2] = (nb * 255.0 * af).round().clamp(0.0, 255.0) as u8;
                ddata[idx + 3] = a;
            }
        }
        frames.push(out);
    }

    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_full_skin_integrity(skin: &LoadedSkin, label: &str) {
        assert_eq!(skin.layers.len(), 6, "{label} 应包含 6 个主体图层");
        assert_eq!(skin.head_variants.len(), 8, "{label} 应包含 8 套表情差分");
        assert_eq!(skin.body_variants.len(), 3, "{label} 应包含 3 套身体姿态差分");
        assert_eq!(
            skin.peek_poses.len(),
            13,
            "{label} 应包含 13 套姿态（含 4 帧侧身行走循环、方位偷看、躺平、幼态变身与闲置/静默姿态）"
        );
        assert_eq!(
            skin.rgb_bowl_pixmaps.len(),
            RGB_BOWL_FRAME_COUNT,
            "{label} 应预生成 12 帧 RGB 霓虹幻彩铁盆贴图"
        );
    }

    #[cfg(feature = "embed-fat-fish")]
    #[test]
    fn embedded_fat_fish_loads_cleanly() {
        let skin = LoadedSkin::load_embedded_fat_fish(None).expect("内嵌大肥鱼皮肤加载失败");
        assert_full_skin_integrity(&skin, "fat_fish");
    }

    #[cfg(feature = "embed-hajimi")]
    #[test]
    fn embedded_hajimi_loads_cleanly() {
        let skin =
            LoadedSkin::load_builtin(BuiltinSkin::Hajimi, None).expect("内嵌哈基米皮肤加载失败");
        assert_full_skin_integrity(&skin, "hajimi");
    }

    #[cfg(feature = "embed-dragon-girl")]
    #[test]
    fn embedded_dragon_girl_loads_cleanly() {
        let skin = LoadedSkin::load_builtin(BuiltinSkin::DragonGirl, None)
            .expect("内嵌白紫龙娘皮肤加载失败");
        assert_full_skin_integrity(&skin, "dragon_girl");
    }
}
