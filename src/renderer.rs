use crate::bonk::{render_banner_pixmap_scaled, MeritSprites};
use crate::profile::BowlStyle;
use crate::skin::{LayerRole, LoadedSkin, PointerMode};
use crate::state::{BehaviorState, MageEngineState, OsCursorKind, ParticleKind};
use tiny_skia::{
    Color, FilterQuality, LineCap, Paint, PathBuilder, Pixmap, PixmapPaint, Stroke, Transform,
};

pub const OVERLAY_SIZE: u32 = 384;
/// Logical click hotspot (0,0) inside the logical 384x384 overlay window (automatically scaled by DPI!).
pub const ANCHOR_X: f32 = 104.0;
pub const ANCHOR_Y: f32 = 112.0;

pub struct MageRenderer {
    pixmap: Pixmap,
    merit_sprites: MeritSprites,
    custom_texts: Vec<String>,
    dpi_scale: f32,
    phys_size: u32,
    cached_banner_text: String,
    cached_banner_pixmap: Option<Pixmap>,
    /// Reusable BGRA premultiplied buffer for Win32 UpdateLayeredWindow (zero per-frame heap alloc)
    bgra_buf: Vec<u8>,
}

impl MageRenderer {
    pub fn new() -> Self {
        Self::new_with_custom_texts(&[])
    }

    pub fn new_with_custom_texts(custom_texts: &[String]) -> Self {
        Self::new_with_custom_texts_and_dpi(custom_texts, 1.0)
    }

    pub fn new_with_custom_texts_and_dpi(custom_texts: &[String], dpi_scale: f32) -> Self {
        let dpi_scale = dpi_scale.clamp(1.0, 2.25);
        let phys_size = ((OVERLAY_SIZE as f32 * dpi_scale).round() as u32).clamp(384, 864);
        let pixmap = Pixmap::new(phys_size, phys_size).expect("创建 tiny-skia Pixmap 失败");
        let bgra_buf = vec![0u8; (phys_size * phys_size * 4) as usize];
        let merit_sprites = MeritSprites::build_with_dpi(custom_texts, dpi_scale);
        Self {
            pixmap,
            merit_sprites,
            custom_texts: custom_texts.to_vec(),
            dpi_scale,
            phys_size,
            cached_banner_text: String::new(),
            cached_banner_pixmap: None,
            bgra_buf,
        }
    }

    /// Dynamically adjust physical backing Pixmap & GDI text sprites when crossing monitors with different DPI!
    /// Returns `true` if physical dimensions changed (signaling the caller to recreate its GDI DIBSection).
    pub fn set_dpi_scale(&mut self, new_dpi_scale: f32) -> bool {
        let clamped = new_dpi_scale.clamp(1.0, 2.25);
        let new_phys = ((OVERLAY_SIZE as f32 * clamped).round() as u32).clamp(384, 864);
        if new_phys == self.phys_size && (clamped - self.dpi_scale).abs() < 0.02 {
            return false;
        }
        if let Some(pm) = Pixmap::new(new_phys, new_phys) {
            self.pixmap = pm;
            self.phys_size = new_phys;
            self.dpi_scale = clamped;
            self.bgra_buf.resize((new_phys * new_phys * 4) as usize, 0);
            self.merit_sprites = MeritSprites::build_with_dpi(&self.custom_texts, clamped);
            self.cached_banner_text.clear();
            self.cached_banner_pixmap = None;
            true
        } else {
            false
        }
    }

    pub fn physical_size(&self) -> u32 {
        self.phys_size
    }

    pub fn physical_anchor(&self) -> (i32, i32) {
        (
            (ANCHOR_X * self.dpi_scale).round() as i32,
            (ANCHOR_Y * self.dpi_scale).round() as i32,
        )
    }

    pub fn custom_text_count(&self) -> usize {
        self.merit_sprites.custom_count()
    }

    pub fn pixmap(&self) -> &Pixmap {
        &self.pixmap
    }

    pub fn render(&mut self, skin: &LoadedSkin, state: &MageEngineState) -> &[u8] {
        self.pixmap.fill(Color::TRANSPARENT);
        let s = self.dpi_scale;

        let img_origin_x = ANCHOR_X - skin.hotspot_px[0];
        let img_origin_y = ANCHOR_Y - skin.hotspot_px[1];
        let root = state.compute_root_pose_iter(skin.layers.iter().map(|l| &l.spec));
        let root_px = img_origin_x + root.pivot_norm[0] * skin.display_size as f32;
        let root_py = img_origin_y + root.pivot_norm[1] * skin.display_size as f32;
        let neck_px = img_origin_x + root.neck_pivot_norm[0] * skin.display_size as f32;
        let neck_py = img_origin_y + root.neck_pivot_norm[1] * skin.display_size as f32;

        // -1. 1000-Bonk Golden Merit Halo ("功德圆满·旋转金光佛轮") radiating behind her head!
        if state.use_merit_halo {
            self.draw_merit_halo(state);
        }

        // 0. Full-character special poses (Baby Whale, 3s Sulk/Tease, FlatSleep, Comb/Yawn, 5-zone Peek)
        let mut drew_peek = false;
        if let Some((peek_key, flip_x)) = state.active_peek_spec() {
            if let Some(peek_pm) = skin.peek_poses.get(peek_key) {
                let pose = state.peek_render_pose();
                let base_scale = skin.display_size as f32 / peek_pm.width().max(1) as f32;
                let sx = if flip_x { -pose.scale_x } else { pose.scale_x };
                let xform = Transform::from_scale(base_scale, base_scale)
                    .post_translate(img_origin_x, img_origin_y)
                    .post_translate(-root_px, -root_py)
                    .post_scale(sx, pose.scale_y)
                    .post_rotate(pose.angle_deg)
                    .post_translate(root_px + pose.dx, root_py + pose.dy)
                    .post_scale(s, s);
                let paint = PixmapPaint {
                    opacity: 1.0,
                    blend_mode: tiny_skia::BlendMode::SourceOver,
                    quality: FilterQuality::Bilinear,
                };
                self.pixmap
                    .draw_pixmap(0, 0, peek_pm.as_ref(), &paint, xform, None);
                drew_peek = true;
            }
        }

        if !drew_peek {
            let head_candidates = state.preferred_head_variants();
            let body_candidates = state.preferred_body_variants();

            // 1. Composite all Banana 3 layered PNGs in z-order using strict 2-level hierarchy:
            //    Local Joint -> Shared Neck Pivot (for Head/BackHair/Hat/Bowl/Spoon) -> Unified Root Pivot -> HiDPI!
            for (idx, layer) in skin.layers.iter().enumerate() {
                let pose = state.compute_layer_pose(idx, &layer.spec);
                if pose.opacity < 0.02 {
                    continue;
                }

                let off_x = layer.spec.offset[0] * skin.display_size as f32;
                let off_y = layer.spec.offset[1] * skin.display_size as f32;
                let px = img_origin_x + off_x + layer.spec.pivot[0] * skin.display_size as f32;
                let py = img_origin_y + off_y + layer.spec.pivot[1] * skin.display_size as f32;

                let src_pixmap = match layer.spec.role {
                    LayerRole::Head => head_candidates
                        .iter()
                        .find_map(|k| skin.head_variants.get(*k))
                        .unwrap_or(&layer.pixmap),
                    LayerRole::Body => body_candidates
                        .iter()
                        .find_map(|k| skin.body_variants.get(*k))
                        .unwrap_or(&layer.pixmap),
                    LayerRole::Bowl => match state.bowl_style {
                        BowlStyle::CyberRgb if !skin.rgb_bowl_pixmaps.is_empty() => {
                            let fidx = ((state.time * 5.5) as usize) % skin.rgb_bowl_pixmaps.len();
                            &skin.rgb_bowl_pixmaps[fidx]
                        }
                        BowlStyle::Gold24k => {
                            skin.golden_bowl_pixmap.as_ref().unwrap_or(&layer.pixmap)
                        }
                        BowlStyle::Silver if state.use_golden_bowl => {
                            skin.golden_bowl_pixmap.as_ref().unwrap_or(&layer.pixmap)
                        }
                        _ => &layer.pixmap,
                    },
                    _ => &layer.pixmap,
                };

                let base_scale = skin.display_size as f32 / src_pixmap.width().max(1) as f32;
                let mut xform = Transform::from_scale(base_scale, base_scale)
                    .post_translate(img_origin_x + off_x, img_origin_y + off_y)
                    .post_translate(-px, -py)
                    .post_scale(pose.scale_x, pose.scale_y)
                    .post_rotate(pose.angle_deg)
                    .post_translate(px + pose.dx, py + pose.dy);

                if !state.is_world_space_bowl_throw(layer.spec.role) {
                    if matches!(
                        layer.spec.role,
                        LayerRole::Head
                            | LayerRole::BackHair
                            | LayerRole::Hat
                            | LayerRole::Bowl
                            | LayerRole::Spoon
                    ) {
                        xform = xform
                            .post_translate(-neck_px, -neck_py)
                            .post_rotate(root.head_nod_deg)
                            .post_translate(neck_px, neck_py);
                    }
                    xform = xform
                        .post_translate(-root_px, -root_py)
                        .post_scale(root.scale_x, root.scale_y)
                        .post_rotate(root.angle_deg)
                        .post_translate(root_px + root.dx, root_py + root.dy);
                }

                xform = xform.post_scale(s, s);

                let paint = PixmapPaint {
                    opacity: pose.opacity,
                    blend_mode: tiny_skia::BlendMode::SourceOver,
                    quality: FilterQuality::Bilinear,
                };

                self.pixmap
                    .draw_pixmap(0, 0, src_pixmap.as_ref(), &paint, xform, None);
            }
        }

        // 2. Render VFX, dizzy stars, countdown / server-busy banner, merit popups & pointer tip
        self.draw_dizzy_stars(state);
        self.draw_screen_impact_lines(state);
        self.draw_particles(state);
        self.draw_schedule_banner(state);
        if !state.is_detached_roaming() {
            self.draw_semantic_indicator(state);
            match skin.manifest.pointer_mode {
                PointerMode::WandTip => self.draw_hotspot_glint(state),
                PointerMode::MiniArrow => self.draw_mini_arrow_pointer(state),
            }
        }
        self.draw_shutter_flash(state);

        // 3. SIMD-auto-vectorizable u32 RGBA -> BGRA swizzle in-place (< 0.02ms for 384x384)
        let src = self.pixmap.data();
        for (dst_chunk, src_chunk) in self
            .bgra_buf
            .chunks_exact_mut(4)
            .zip(src.chunks_exact(4))
        {
            let v = u32::from_le_bytes([src_chunk[0], src_chunk[1], src_chunk[2], src_chunk[3]]);
            if v == 0 {
                dst_chunk.copy_from_slice(&[0, 0, 0, 0]);
            } else {
                let swizzled =
                    (v & 0xFF00_FF00) | ((v & 0x00FF_0000) >> 16) | ((v & 0x0000_00FF) << 16);
                dst_chunk.copy_from_slice(&swizzled.to_le_bytes());
            }
        }

        &self.bgra_buf
    }

    /// 1000-Bonk Enlightenment Halo: rotating golden cyber-mandala behind Fat Fish's head!
    fn draw_merit_halo(&mut self, state: &MageEngineState) {
        let s = self.dpi_scale;
        let dpi_xform = Transform::from_scale(s, s);
        let cx = ANCHOR_X + state.bowl_top_offset[0];
        let cy = ANCHOR_Y + state.bowl_top_offset[1] + 34.0;
        let pulse = 1.0 + (state.time * 2.6).sin() * 0.04;
        let r_outer = 54.0 * pulse;
        let r_inner = 42.0 * pulse;

        let mut glow = Paint::default();
        glow.anti_alias = true;
        glow.set_color_rgba8(255, 224, 92, 52);
        if let Some(c) = PathBuilder::from_circle(cx, cy, r_outer + 5.0) {
            self.pixmap
                .fill_path(&c, &glow, tiny_skia::FillRule::Winding, dpi_xform, None);
        }

        let mut gold = Paint::default();
        gold.anti_alias = true;
        gold.set_color_rgba8(255, 226, 98, 215);
        let st_outer = Stroke {
            width: 2.2,
            ..Stroke::default()
        };
        if let Some(c) = PathBuilder::from_circle(cx, cy, r_outer) {
            self.pixmap
                .stroke_path(&c, &gold, &st_outer, dpi_xform, None);
        }
        let st_inner = Stroke {
            width: 1.2,
            ..Stroke::default()
        };
        if let Some(c) = PathBuilder::from_circle(cx, cy, r_inner) {
            self.pixmap
                .stroke_path(&c, &gold, &st_inner, dpi_xform, None);
        }

        let rot = state.time * 0.85;
        let spoke_stroke = Stroke {
            width: 1.6,
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        for i in 0..8 {
            let a = rot + (i as f32 / 8.0) * std::f32::consts::TAU;
            let mut pb = PathBuilder::new();
            pb.move_to(cx + a.cos() * r_inner, cy + a.sin() * r_inner);
            pb.line_to(cx + a.cos() * (r_outer + 4.0), cy + a.sin() * (r_outer + 4.0));
            if let Some(p) = pb.finish() {
                self.pixmap
                    .stroke_path(&p, &gold, &spoke_stroke, dpi_xform, None);
            }
            if let Some(bead) = PathBuilder::from_circle(
                cx + a.cos() * (r_outer + 5.5),
                cy + a.sin() * (r_outer + 5.5),
                2.5,
            ) {
                self.pixmap
                    .fill_path(&bead, &gold, tiny_skia::FillRule::Winding, dpi_xform, None);
            }
        }
    }

    /// 3 cute golden 4-point sparkle stars orbiting in an ellipse above her head when dizzy ("晕船啦~")!
    fn draw_dizzy_stars(&mut self, state: &MageEngineState) {
        if state.dizzy_timer <= 0.02 {
            return;
        }
        let s = self.dpi_scale;
        let dpi_xform = Transform::from_scale(s, s);
        let alpha = ((state.dizzy_timer / 0.35).clamp(0.0, 1.0) * 245.0) as u8;
        let cx = ANCHOR_X + state.bowl_top_offset[0];
        let cy = ANCHOR_Y + state.bowl_top_offset[1] - 2.0;

        let mut fill = Paint::default();
        fill.anti_alias = true;
        let mut outline = Paint::default();
        outline.anti_alias = true;
        outline.set_color_rgba8(68, 46, 18, alpha);
        let st = Stroke {
            width: 1.0,
            ..Stroke::default()
        };

        for i in 0..3 {
            let phase = state.time * 6.8 + (i as f32 / 3.0) * std::f32::consts::TAU;
            let sx = cx + phase.cos() * 26.0;
            let sy = cy + phase.sin() * 7.5;
            let depth = 0.80 + 0.25 * phase.sin();
            let r = 5.4 * depth;
            let inner = r * 0.36;
            fill.set_color_rgba8(255, 232, 96, alpha);

            let mut pb = PathBuilder::new();
            pb.move_to(sx, sy - r);
            pb.line_to(sx + inner, sy - inner);
            pb.line_to(sx + r, sy);
            pb.line_to(sx + inner, sy + inner);
            pb.line_to(sx, sy + r);
            pb.line_to(sx - inner, sy + inner);
            pb.line_to(sx - r, sy);
            pb.line_to(sx - inner, sy - inner);
            pb.close();
            if let Some(p) = pb.finish() {
                self.pixmap
                    .fill_path(&p, &fill, tiny_skia::FillRule::Winding, dpi_xform, None);
                self.pixmap.stroke_path(&p, &outline, &st, dpi_xform, None);
            }
        }
    }

    /// Crisp camera viewfinder corner brackets & brief white shutter flash on `Ctrl+Alt+P` ID photo snap!
    fn draw_shutter_flash(&mut self, state: &MageEngineState) {
        if state.shutter_flash <= 0.02 {
            return;
        }
        let s = self.dpi_scale;
        let dpi_xform = Transform::from_scale(s, s);
        let f = state.shutter_flash.clamp(0.0, 1.0);
        let x0 = ANCHOR_X - 18.0;
        let y0 = ANCHOR_Y - 18.0;
        let x1 = ANCHOR_X + 166.0;
        let y1 = ANCHOR_Y + 166.0;

        if f > 0.45 {
            let mut flash_p = Paint::default();
            flash_p.set_color_rgba8(255, 255, 255, ((f - 0.45) / 0.55 * 145.0) as u8);
            if let Some(rc) = tiny_skia::Rect::from_ltrb(x0, y0, x1, y1) {
                let mut pb = PathBuilder::new();
                pb.push_rect(rc);
                if let Some(path) = pb.finish() {
                    self.pixmap.fill_path(
                        &path,
                        &flash_p,
                        tiny_skia::FillRule::Winding,
                        dpi_xform,
                        None,
                    );
                }
            }
        }

        let mut bracket_p = Paint::default();
        bracket_p.anti_alias = true;
        bracket_p.set_color_rgba8(255, 240, 120, (245.0 * f) as u8);
        let st = Stroke {
            width: 2.6,
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        let len = 18.0;
        let mut pb = PathBuilder::new();
        // Top-left
        pb.move_to(x0, y0 + len);
        pb.line_to(x0, y0);
        pb.line_to(x0 + len, y0);
        // Top-right
        pb.move_to(x1 - len, y0);
        pb.line_to(x1, y0);
        pb.line_to(x1, y0 + len);
        // Bottom-left
        pb.move_to(x0, y1 - len);
        pb.line_to(x0, y1);
        pb.line_to(x0 + len, y1);
        // Bottom-right
        pb.move_to(x1 - len, y1);
        pb.line_to(x1, y1);
        pb.line_to(x1, y1 - len);
        if let Some(path) = pb.finish() {
            self.pixmap
                .stroke_path(&path, &bracket_p, &st, dpi_xform, None);
        }
    }

    fn draw_schedule_banner(&mut self, state: &MageEngineState) {
        let Some((text, rgb)) = state.active_banner() else {
            return;
        };
        if self.cached_banner_text != text {
            self.cached_banner_pixmap =
                render_banner_pixmap_scaled(&text, rgb, [20, 30, 62], self.dpi_scale);
            self.cached_banner_text = text;
        }
        let Some(ref sprite) = self.cached_banner_pixmap else {
            return;
        };

        let s = self.dpi_scale;
        let pulse = 1.0 + (state.time * 5.0).sin() * 0.045;
        let bob = (state.time * 3.8).sin() * 2.5;
        let bx = (ANCHOR_X + state.bowl_top_offset[0]) * s;
        let by = (ANCHOR_Y + state.bowl_top_offset[1] - 20.0 + bob) * s;
        let sw = sprite.width() as f32;
        let sh = sprite.height() as f32;
        let xform = Transform::from_translate(-sw * 0.5, -sh * 0.5)
            .post_scale(pulse, pulse)
            .post_translate(bx, by);
        let pm_paint = PixmapPaint {
            opacity: 1.0,
            blend_mode: tiny_skia::BlendMode::SourceOver,
            quality: FilterQuality::Bilinear,
        };
        self.pixmap
            .draw_pixmap(0, 0, sprite.as_ref(), &pm_paint, xform, None);
    }

    fn draw_screen_impact_lines(&mut self, state: &MageEngineState) {
        if state.screen_impact_flash <= 0.02 {
            return;
        }
        let s = self.dpi_scale;
        let dpi_xform = Transform::from_scale(s, s);
        let flash = state.screen_impact_flash.clamp(0.0, 1.0);
        let cx = ANCHOR_X + 86.0;
        let cy = ANCHOR_Y + 76.0;

        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.set_color_rgba8(255, 248, 210, (230.0 * flash) as u8);
        let stroke = Stroke {
            width: 3.0 * flash + 1.0,
            line_cap: LineCap::Round,
            ..Stroke::default()
        };

        for i in 0..12 {
            let ang = (i as f32 / 12.0) * std::f32::consts::TAU + 0.14;
            let r0 = 78.0 + (1.0 - flash) * 28.0;
            let r1 = 148.0 + (1.0 - flash) * 24.0;
            let mut pb = PathBuilder::new();
            pb.move_to(cx + ang.cos() * r0, cy + ang.sin() * r0);
            pb.line_to(cx + ang.cos() * r1, cy + ang.sin() * r1);
            if let Some(path) = pb.finish() {
                self.pixmap
                    .stroke_path(&path, &paint, &stroke, dpi_xform, None);
            }
        }
    }

    fn draw_mini_arrow_pointer(&mut self, state: &MageEngineState) {
        if state.os_cursor == OsCursorKind::IBeam {
            return;
        }
        let dpi_xform = Transform::from_scale(self.dpi_scale, self.dpi_scale);
        let s = if state.click_pulse > 0.1 { 0.88 } else { 1.0 };
        let mut pb = PathBuilder::new();
        pb.move_to(ANCHOR_X, ANCHOR_Y);
        pb.line_to(ANCHOR_X, ANCHOR_Y + 15.0 * s);
        pb.line_to(ANCHOR_X + 4.3 * s, ANCHOR_Y + 11.4 * s);
        pb.line_to(ANCHOR_X + 10.6 * s, ANCHOR_Y + 11.4 * s);
        pb.close();

        if let Some(path) = pb.finish() {
            let mut fill = Paint::default();
            fill.anti_alias = true;
            if state.os_cursor == OsCursorKind::Hand {
                fill.set_color_rgba8(255, 232, 128, 250);
            } else {
                fill.set_color_rgba8(245, 250, 255, 248);
            }
            self.pixmap.fill_path(
                &path,
                &fill,
                tiny_skia::FillRule::Winding,
                dpi_xform,
                None,
            );

            let mut outline = Paint::default();
            outline.anti_alias = true;
            outline.set_color_rgba8(32, 58, 125, 255);
            let stroke = Stroke {
                width: 1.6,
                line_cap: LineCap::Round,
                ..Stroke::default()
            };
            self.pixmap
                .stroke_path(&path, &outline, &stroke, dpi_xform, None);
        }
    }

    fn draw_hotspot_glint(&mut self, state: &MageEngineState) {
        if state.os_cursor == OsCursorKind::IBeam {
            return;
        }
        let dpi_xform = Transform::from_scale(self.dpi_scale, self.dpi_scale);
        let pulse = 0.72 + 0.28 * (state.time * 4.5).sin();
        let radius = if state.click_pulse > 0.1 {
            4.6
        } else if state.os_cursor == OsCursorKind::Hand {
            4.2
        } else {
            2.6 * pulse
        };

        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.set_color_rgba8(255, 248, 210, (215.0 * pulse) as u8);

        let mut pb = PathBuilder::new();
        let inner = radius * 0.34;
        pb.move_to(ANCHOR_X, ANCHOR_Y - radius);
        pb.line_to(ANCHOR_X + inner, ANCHOR_Y - inner);
        pb.line_to(ANCHOR_X + radius, ANCHOR_Y);
        pb.line_to(ANCHOR_X + inner, ANCHOR_Y + inner);
        pb.line_to(ANCHOR_X, ANCHOR_Y + radius);
        pb.line_to(ANCHOR_X - inner, ANCHOR_Y + inner);
        pb.line_to(ANCHOR_X - radius, ANCHOR_Y);
        pb.line_to(ANCHOR_X - inner, ANCHOR_Y - inner);
        pb.close();

        if let Some(path) = pb.finish() {
            self.pixmap.fill_path(
                &path,
                &paint,
                tiny_skia::FillRule::Winding,
                dpi_xform,
                None,
            );
        }
    }

    fn draw_semantic_indicator(&mut self, state: &MageEngineState) {
        let dpi_xform = Transform::from_scale(self.dpi_scale, self.dpi_scale);
        let mut stroke = Stroke {
            width: 1.6,
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        let mut paint = Paint::default();
        paint.anti_alias = true;

        match state.os_cursor {
            OsCursorKind::Arrow => {
                if state.behavior == BehaviorState::Drag {
                    paint.set_color_rgba8(140, 225, 255, 200);
                    if let Some(c) = PathBuilder::from_circle(ANCHOR_X, ANCHOR_Y, 6.5) {
                        self.pixmap
                            .stroke_path(&c, &paint, &stroke, dpi_xform, None);
                    }
                }
            }
            OsCursorKind::Hand => {
                paint.set_color_rgba8(255, 222, 118, 225);
                if let Some(c) = PathBuilder::from_circle(ANCHOR_X, ANCHOR_Y, 8.0) {
                    stroke.width = 1.4;
                    self.pixmap
                        .stroke_path(&c, &paint, &stroke, dpi_xform, None);
                }
                let rot = state.time * 2.6;
                for i in 0..4 {
                    let a = rot + (i as f32) * std::f32::consts::FRAC_PI_2;
                    let mut pb = PathBuilder::new();
                    pb.move_to(ANCHOR_X + a.cos() * 6.5, ANCHOR_Y + a.sin() * 6.5);
                    pb.line_to(ANCHOR_X + a.cos() * 11.0, ANCHOR_Y + a.sin() * 11.0);
                    if let Some(p) = pb.finish() {
                        self.pixmap
                            .stroke_path(&p, &paint, &stroke, dpi_xform, None);
                    }
                }
            }
            OsCursorKind::IBeam => {
                paint.set_color_rgba8(25, 35, 65, 210);
                stroke.width = 3.2;
                let mut bg = PathBuilder::new();
                bg.move_to(ANCHOR_X, ANCHOR_Y - 9.0);
                bg.line_to(ANCHOR_X, ANCHOR_Y + 9.0);
                bg.move_to(ANCHOR_X - 3.5, ANCHOR_Y - 9.0);
                bg.line_to(ANCHOR_X + 3.5, ANCHOR_Y - 9.0);
                bg.move_to(ANCHOR_X - 3.5, ANCHOR_Y + 9.0);
                bg.line_to(ANCHOR_X + 3.5, ANCHOR_Y + 9.0);
                if let Some(p) = bg.finish() {
                    self.pixmap
                        .stroke_path(&p, &paint, &stroke, dpi_xform, None);
                }

                paint.set_color_rgba8(165, 238, 255, 250);
                stroke.width = 1.5;
                let mut fg = PathBuilder::new();
                fg.move_to(ANCHOR_X, ANCHOR_Y - 9.0);
                fg.line_to(ANCHOR_X, ANCHOR_Y + 9.0);
                fg.move_to(ANCHOR_X - 3.2, ANCHOR_Y - 9.0);
                fg.line_to(ANCHOR_X + 3.2, ANCHOR_Y - 9.0);
                fg.move_to(ANCHOR_X - 3.2, ANCHOR_Y + 9.0);
                fg.line_to(ANCHOR_X + 3.2, ANCHOR_Y + 9.0);
                if let Some(p) = fg.finish() {
                    self.pixmap
                        .stroke_path(&p, &paint, &stroke, dpi_xform, None);
                }
            }
            OsCursorKind::Wait => {
                paint.set_color_rgba8(140, 210, 255, 225);
                stroke.width = 1.3;
                if let Some(c) = PathBuilder::from_circle(ANCHOR_X, ANCHOR_Y, 10.5) {
                    self.pixmap
                        .stroke_path(&c, &paint, &stroke, dpi_xform, None);
                }
                let r = 9.5;
                for tri in 0..2 {
                    let offset = state.time * 3.0 + (tri as f32) * std::f32::consts::FRAC_PI_3;
                    let mut pb = PathBuilder::new();
                    for k in 0..3 {
                        let a = offset + (k as f32) * std::f32::consts::TAU / 3.0;
                        let px = ANCHOR_X + a.cos() * r;
                        let py = ANCHOR_Y + a.sin() * r;
                        if k == 0 {
                            pb.move_to(px, py);
                        } else {
                            pb.line_to(px, py);
                        }
                    }
                    pb.close();
                    if let Some(p) = pb.finish() {
                        self.pixmap
                            .stroke_path(&p, &paint, &stroke, dpi_xform, None);
                    }
                }
            }
            OsCursorKind::No => {
                paint.set_color_rgba8(255, 95, 110, 235);
                stroke.width = 2.0;
                if let Some(c) = PathBuilder::from_circle(ANCHOR_X, ANCHOR_Y, 8.5) {
                    self.pixmap
                        .stroke_path(&c, &paint, &stroke, dpi_xform, None);
                }
                let mut pb = PathBuilder::new();
                pb.move_to(ANCHOR_X - 5.5, ANCHOR_Y - 5.5);
                pb.line_to(ANCHOR_X + 5.5, ANCHOR_Y + 5.5);
                if let Some(p) = pb.finish() {
                    self.pixmap
                        .stroke_path(&p, &paint, &stroke, dpi_xform, None);
                }
            }
            OsCursorKind::SizeNS
            | OsCursorKind::SizeWE
            | OsCursorKind::SizeNWSE
            | OsCursorKind::SizeNESW
            | OsCursorKind::SizeAll => {
                paint.set_color_rgba8(255, 232, 145, 240);
                stroke.width = 1.8;
                let angle = match state.os_cursor {
                    OsCursorKind::SizeNS => std::f32::consts::FRAC_PI_2,
                    OsCursorKind::SizeWE => 0.0,
                    OsCursorKind::SizeNWSE => std::f32::consts::FRAC_PI_4,
                    OsCursorKind::SizeNESW => -std::f32::consts::FRAC_PI_4,
                    OsCursorKind::SizeAll => 0.0,
                    _ => 0.0,
                };
                self.draw_double_arrow(angle, &paint, &stroke, dpi_xform);
                if state.os_cursor == OsCursorKind::SizeAll {
                    self.draw_double_arrow(
                        std::f32::consts::FRAC_PI_2,
                        &paint,
                        &stroke,
                        dpi_xform,
                    );
                }
            }
        }
    }

    fn draw_double_arrow(
        &mut self,
        angle: f32,
        paint: &Paint,
        stroke: &Stroke,
        xform: Transform,
    ) {
        let len = 9.0;
        let dx = angle.cos() * len;
        let dy = angle.sin() * len;
        let mut pb = PathBuilder::new();
        pb.move_to(ANCHOR_X - dx, ANCHOR_Y - dy);
        pb.line_to(ANCHOR_X + dx, ANCHOR_Y + dy);
        if let Some(p) = pb.finish() {
            self.pixmap.stroke_path(&p, paint, stroke, xform, None);
        }
    }

    fn draw_particles(&mut self, state: &MageEngineState) {
        let s_dpi = self.dpi_scale;
        let dpi_xform = Transform::from_scale(s_dpi, s_dpi);
        let mut paint = Paint::default();
        paint.anti_alias = true;

        for p in &state.particles {
            let t = (p.age / p.max_age).clamp(0.0, 1.0);
            let alpha = ((1.0 - t) * p.rgba[3] as f32) as u8;
            if alpha < 4 {
                continue;
            }
            paint.set_color_rgba8(p.rgba[0], p.rgba[1], p.rgba[2], alpha);
            let px = ANCHOR_X + p.x;
            let py = ANCHOR_Y + p.y;

            match p.kind {
                ParticleKind::Spark => {
                    let r = p.size * (1.0 - t * 0.55);
                    if let Some(c) = PathBuilder::from_circle(px, py, r.max(0.6)) {
                        self.pixmap.fill_path(
                            &c,
                            &paint,
                            tiny_skia::FillRule::Winding,
                            dpi_xform,
                            None,
                        );
                    }
                }
                ParticleKind::Ring => {
                    let r = 3.0 + p.size * t;
                    let stroke = Stroke {
                        width: (2.2 * (1.0 - t)).max(0.7),
                        ..Stroke::default()
                    };
                    if let Some(c) = PathBuilder::from_circle(px, py, r) {
                        self.pixmap
                            .stroke_path(&c, &paint, &stroke, dpi_xform, None);
                    }
                }
                ParticleKind::BowlWave => {
                    let r = 6.0 + p.size * (1.0 - (1.0 - t).powi(2));
                    let stroke = Stroke {
                        width: (2.6 * (1.0 - t)).max(0.7),
                        ..Stroke::default()
                    };
                    if let Some(c) = PathBuilder::from_circle(0.0, 0.0, r) {
                        let xform = Transform::from_scale(1.25, 0.48)
                            .post_translate(px, py)
                            .post_scale(s_dpi, s_dpi);
                        self.pixmap.stroke_path(&c, &paint, &stroke, xform, None);
                    }
                }
                ParticleKind::TearDrop => {
                    let s = p.size * (1.0 - t * 0.25);
                    let ang_deg = p.vy.atan2(p.vx).to_degrees() + 90.0;
                    let mut pb = PathBuilder::new();
                    pb.move_to(0.0, -s * 1.35);
                    pb.quad_to(s * 1.05, 0.0, 0.0, s * 0.95);
                    pb.quad_to(-s * 1.05, 0.0, 0.0, -s * 1.35);
                    pb.close();
                    if let Some(path) = pb.finish() {
                        let xform = Transform::from_rotate(ang_deg)
                            .post_translate(px, py)
                            .post_scale(s_dpi, s_dpi);
                        self.pixmap.fill_path(
                            &path,
                            &paint,
                            tiny_skia::FillRule::Winding,
                            xform,
                            None,
                        );
                        let mut outline = Paint::default();
                        outline.anti_alias = true;
                        outline.set_color_rgba8(42, 92, 168, alpha);
                        let st = Stroke {
                            width: 1.1,
                            ..Stroke::default()
                        };
                        self.pixmap.stroke_path(&path, &outline, &st, xform, None);

                        if let Some(dot) =
                            PathBuilder::from_circle(-s * 0.22, s * 0.12, (s * 0.26).max(0.7))
                        {
                            let mut hi = Paint::default();
                            hi.anti_alias = true;
                            hi.set_color_rgba8(255, 255, 255, alpha);
                            self.pixmap.fill_path(
                                &dot,
                                &hi,
                                tiny_skia::FillRule::Winding,
                                xform,
                                None,
                            );
                        }
                    }
                }
                ParticleKind::RiceGrain => {
                    let s = p.size;
                    let ang_deg = p.vy.atan2(p.vx).to_degrees() + 90.0;
                    if let Some(c) = PathBuilder::from_circle(0.0, 0.0, s) {
                        let xform = Transform::from_scale(0.62, 1.18)
                            .post_rotate(ang_deg)
                            .post_translate(px, py)
                            .post_scale(s_dpi, s_dpi);
                        self.pixmap.fill_path(
                            &c,
                            &paint,
                            tiny_skia::FillRule::Winding,
                            xform,
                            None,
                        );
                        let mut outline = Paint::default();
                        outline.anti_alias = true;
                        outline.set_color_rgba8(68, 86, 130, alpha);
                        let st = Stroke {
                            width: 0.9,
                            ..Stroke::default()
                        };
                        self.pixmap.stroke_path(&c, &outline, &st, xform, None);
                    }
                }
                ParticleKind::WaterBubble => {
                    let r = p.size * (0.82 + t * 0.35);
                    if let Some(c) = PathBuilder::from_circle(px, py, r.max(1.2)) {
                        let mut fill_p = Paint::default();
                        fill_p.anti_alias = true;
                        fill_p.set_color_rgba8(
                            p.rgba[0],
                            p.rgba[1],
                            p.rgba[2],
                            (alpha as f32 * 0.28) as u8,
                        );
                        self.pixmap.fill_path(
                            &c,
                            &fill_p,
                            tiny_skia::FillRule::Winding,
                            dpi_xform,
                            None,
                        );
                        let st = Stroke {
                            width: 1.25,
                            ..Stroke::default()
                        };
                        self.pixmap
                            .stroke_path(&c, &paint, &st, dpi_xform, None);
                        if let Some(dot) = PathBuilder::from_circle(
                            px - r * 0.32,
                            py - r * 0.32,
                            (r * 0.26).max(0.8),
                        ) {
                            let mut hi = Paint::default();
                            hi.anti_alias = true;
                            hi.set_color_rgba8(255, 255, 255, alpha);
                            self.pixmap.fill_path(
                                &dot,
                                &hi,
                                tiny_skia::FillRule::Winding,
                                dpi_xform,
                                None,
                            );
                        }
                    }
                }
                ParticleKind::DustPuff => {
                    let r = p.size * (0.65 + t * 0.85);
                    if let Some(c) = PathBuilder::from_circle(px, py, r) {
                        self.pixmap.fill_path(
                            &c,
                            &paint,
                            tiny_skia::FillRule::Winding,
                            dpi_xform,
                            None,
                        );
                    }
                }
                ParticleKind::AngerMark => {
                    let s = p.size * (0.85 + (t * std::f32::consts::PI).sin() * 0.25);
                    let stroke = Stroke {
                        width: 2.0,
                        line_cap: LineCap::Round,
                        ..Stroke::default()
                    };
                    let mut pb = PathBuilder::new();
                    let g = s * 0.24;
                    let e = s * 0.72;
                    pb.move_to(px - e, py - g);
                    pb.quad_to(px - g, py - g, px - g, py - e);
                    pb.move_to(px + e, py - g);
                    pb.quad_to(px + g, py - g, px + g, py - e);
                    pb.move_to(px - e, py + g);
                    pb.quad_to(px - g, py + g, px - g, py + e);
                    pb.move_to(px + e, py + g);
                    pb.quad_to(px + g, py + g, px + g, py + e);
                    if let Some(path) = pb.finish() {
                        self.pixmap
                            .stroke_path(&path, &paint, &stroke, dpi_xform, None);
                    }
                }
                ParticleKind::SleepZ => {
                    let s = p.size * (0.7 + 0.35 * t);
                    let stroke = Stroke {
                        width: 1.5,
                        line_cap: LineCap::Round,
                        ..Stroke::default()
                    };
                    let mut pb = PathBuilder::new();
                    pb.move_to(px - s * 0.45, py - s * 0.45);
                    pb.line_to(px + s * 0.45, py - s * 0.45);
                    pb.line_to(px - s * 0.45, py + s * 0.45);
                    pb.line_to(px + s * 0.45, py + s * 0.45);
                    if let Some(path) = pb.finish() {
                        self.pixmap
                            .stroke_path(&path, &paint, &stroke, dpi_xform, None);
                    }
                }
                ParticleKind::MeritText(idx) => {
                    if let Some(sprite) = self.merit_sprites.sprites.get(idx) {
                        // Sprite is ALREADY rasterized at `s_dpi` resolution!
                        let pop = if t < 0.14 {
                            0.75 + (t / 0.14) * 0.32
                        } else {
                            1.07 - ((t - 0.14) / 0.86) * 0.12
                        };
                        let opacity = if t < 0.55 {
                            1.0
                        } else {
                            ((1.0 - t) / 0.45).clamp(0.0, 1.0)
                        };
                        let sw = sprite.width() as f32;
                        let sh = sprite.height() as f32;
                        let xform = Transform::from_translate(-sw * 0.5, -sh * 0.5)
                            .post_scale(pop, pop)
                            .post_translate(px * s_dpi, py * s_dpi);
                        let pm_paint = PixmapPaint {
                            opacity,
                            blend_mode: tiny_skia::BlendMode::SourceOver,
                            quality: FilterQuality::Bilinear,
                        };
                        self.pixmap
                            .draw_pixmap(0, 0, sprite.as_ref(), &pm_paint, xform, None);
                    }
                }
            }
        }
    }
}

#[cfg(all(test, feature = "embed-fat-fish"))]
mod tests {
    use super::*;
    use crate::context::{AppContext, ScheduleAlert};
    use crate::state::{InputSnapshot, RoamState, RoamSubPose};

    #[test]
    fn hierarchical_rigging_stress_renders_seamlessly() {
        let skin = LoadedSkin::load_embedded_fat_fish(None).expect("加载内嵌皮肤失败");
        let specs: Vec<_> = skin.layers.iter().map(|l| l.spec.clone()).collect();
        let mut renderer = MageRenderer::new();

        // Stress Test 1: Window-top PerchStroll walking right (horizontally flipped + bouncy waddle)
        let mut st_roam = MageEngineState::new(specs.len());
        st_roam.set_environment(1.0, [0, 0, 1920, 1080], Some([200, 900, 200]));
        st_roam.roam_state = RoamState::PerchStroll {
            x: 450.0,
            y: 89.0,
            dir: 1.0,
            walk_dist_px: 12.0,
            phase_timer: 3.0,
            sub_pose: RoamSubPose::Walk,
        };
        for _ in 0..25 {
            st_roam.update(
                &InputSnapshot {
                    cursor_x: 500,
                    cursor_y: 500,
                    left_down: false,
                    right_down: false,
                    middle_down: false,
                    scroll_delta: 0.0,
                    os_cursor: OsCursorKind::Arrow,
                    keystrokes: 0,
                    app_context: AppContext::Coding,
                    is_late_night: false,
                    schedule_alert: ScheduleAlert::None,
                    focus_pos: None,
                },
                &specs,
                0.016,
            );
        }
        renderer.render(&skin, &st_roam);
        let _ = renderer.pixmap().save_png("target/_verify_roam_walk.png");

        // Stress Test 2: Extreme 12.5 deg dizzy tilt + 1.42x zoom + worn steel bowl on head
        let mut st_dizzy = MageEngineState::new(specs.len());
        st_dizzy.dizzy_timer = 1.5;
        st_dizzy.find_zoom_spring.value = 1.42;
        st_dizzy.force_bowl_preview = true;
        st_dizzy.bowl_drop_spring.value = 1.0;
        st_dizzy.time = 0.105; // sin(time * 15) ≈ +1.0 -> full +12.5 deg tilt!
        for _ in 0..15 {
            st_dizzy.update(
                &InputSnapshot {
                    cursor_x: 500,
                    cursor_y: 500,
                    left_down: false,
                    right_down: false,
                    middle_down: false,
                    scroll_delta: 0.0,
                    os_cursor: OsCursorKind::Arrow,
                    keystrokes: 0,
                    app_context: AppContext::Coding,
                    is_late_night: false,
                    schedule_alert: ScheduleAlert::None,
                    focus_pos: None,
                },
                &specs,
                0.016,
            );
        }
        renderer.render(&skin, &st_dizzy);
        let _ = renderer.pixmap().save_png("target/_verify_dizzy_zoom.png");
    }
}
