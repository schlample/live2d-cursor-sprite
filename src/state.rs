use crate::bonk::{
    BUILTIN_SPRITE_COUNT, SPRITE_ANGRY, SPRITE_BABY_BACK, SPRITE_BABY_WHALE, SPRITE_BUG_MINUS,
    SPRITE_BUILD_PASS, SPRITE_CODE_PLUS, SPRITE_CRASH_WALL, SPRITE_DANG, SPRITE_DIZZY,
    SPRITE_GOLDEN_UNLOCK, SPRITE_HALO_UNLOCK, SPRITE_MERIT, SPRITE_NEON_UNLOCK, SPRITE_NIGHT,
    SPRITE_RAGE, SPRITE_REBOOT_OK, SPRITE_REFUSE, SPRITE_RICE, SPRITE_ROAM_BACK, SPRITE_SLACK,
    SPRITE_SNAP_PHOTO, SPRITE_TEASE, SPRITE_TOKEN, SPRITE_WATER,
};
use crate::context::{AppContext, ScheduleAlert};
use crate::profile::BowlStyle;
use crate::skin::{LayerRole, LayerSpec};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BehaviorState {
    Idle,
    Move,
    Dash,
    LeftClick,
    RightClick,
    Drag,
    Scroll,
    Fidget,
    Yawn,
    Sleep,
    FlatSleep,
    Startled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsCursorKind {
    Arrow,
    Hand,
    IBeam,
    Wait,
    No,
    SizeNS,
    SizeWE,
    SizeNWSE,
    SizeNESW,
    SizeAll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeekPose {
    None,
    /// Mouse is ABOVE the typing focus: lying down peering downward
    Down,
    /// Mouse is BELOW the typing focus: looking up holding rice bowl to catch falling rice/tokens!
    Up,
    /// Mouse is to the RIGHT of the typing focus: peeking left
    SideLeft,
    /// Mouse is to the LEFT of the typing focus: peeking right (horizontally mirrored!)
    SideRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RagePhase {
    Calm,
    /// Triggered at 8..=9 consecutive bonks: puffed cheeks & angry steam
    PuffedAngry,
    /// Triggered at 10th bonk (0.0..0.50s): stomping feet furiously 3 times
    Stomping,
    /// Triggered right after stomping (0.50..1.42s): hurls steel bowl toward the viewer/screen!
    ThrowingBowl,
    /// 3.0s unbonkable sulking cooldown after throwing the bowl
    Silenced,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoamSubPose {
    Walk,
    PeerDown,
    CombHair,
    EatRice,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RoamState {
    /// Locked 0ms to live mouse cursor
    Attached,
    /// Parabolic jump from idle cursor onto the active window's top titlebar / taskbar rail
    HoppingToPerch {
        start_x: f32,
        start_y: f32,
        target_x: f32,
        target_y: f32,
        progress: f32,
    },
    /// Strolling & lounging along the window top border `[min_x..max_x]` at `perch_y`
    PerchStroll {
        x: f32,
        y: f32,
        dir: f32,
        walk_dist_px: f32,
        phase_timer: f32,
        sub_pose: RoamSubPose,
    },
    /// Startled rapid 0.18s dash straight back to the live mouse cursor when user touches the mouse
    DashingBack {
        start_x: f32,
        start_y: f32,
        progress: f32,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct Spring1D {
    pub value: f32,
    pub vel: f32,
}

impl Spring1D {
    pub fn new(initial: f32) -> Self {
        Self {
            value: initial,
            vel: 0.0,
        }
    }

    pub fn step(&mut self, target: f32, stiffness: f32, damping: f32, dt: f32) {
        let dt = dt.min(0.033);
        let accel = stiffness * (target - self.value) - damping * self.vel;
        self.vel += accel * dt;
        self.value += self.vel * dt;
    }

    pub fn impulse(&mut self, dv: f32) {
        self.vel += dv;
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ParticleKind {
    Spark,
    Ring,
    BowlWave,
    TearDrop,
    RiceGrain,
    WaterBubble,
    DustPuff,
    AngerMark,
    SleepZ,
    MeritText(usize),
}

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub kind: ParticleKind,
    /// Position relative to window hotspot anchor in logical pixels
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub max_age: f32,
    pub size: f32,
    pub rgba: [u8; 4],
}

#[derive(Debug, Clone, Copy)]
pub struct LayerPose {
    pub dx: f32,
    pub dy: f32,
    pub angle_deg: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub opacity: f32,
}

/// Unified whole-character root transform (feet pivot) + shared neck-joint nod angle.
/// Applying `RootPose` as the outer parent transform to ALL layers guarantees mathematically
/// zero head-neck-body-hair separation under arbitrary tilt, bounce, zoom, squash, or horizontal flip!
#[derive(Debug, Clone, Copy)]
pub struct RootPose {
    pub dx: f32,
    pub dy: f32,
    pub angle_deg: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    /// Normalized [0..1] character root pivot (Body feet pivot, e.g. [0.503, 0.851])
    pub pivot_norm: [f32; 2],
    /// Normalized [0..1] neck pivot (Head neck joint, e.g. [0.505, 0.510])
    pub neck_pivot_norm: [f32; 2],
    /// Unified small neck nod angle shared identically by Head, BackHair, Hat, worn Bowl & Spoon
    pub head_nod_deg: f32,
}

pub struct InputSnapshot {
    pub cursor_x: i32,
    pub cursor_y: i32,
    pub left_down: bool,
    pub right_down: bool,
    pub middle_down: bool,
    pub scroll_delta: f32,
    pub os_cursor: OsCursorKind,
    pub keystrokes: u32,
    pub app_context: AppContext,
    pub is_late_night: bool,
    pub schedule_alert: ScheduleAlert,
    pub focus_pos: Option<(i32, i32)>,
}

pub struct MageEngineState {
    pub time: f32,
    pub behavior: BehaviorState,
    pub os_cursor: OsCursorKind,

    /// Monitor environment (updated from main loop for HiDPI, edge-crash & window-top roaming)
    pub dpi_scale: f32,
    pub monitor_bounds: Option<[i32; 4]>,
    pub roam_rail: Option<[i32; 3]>,

    last_x: f32,
    last_y: f32,
    initialized_pos: bool,
    pub vx: f32,
    pub vy: f32,
    pub speed: f32,

    was_left_down: bool,
    was_right_down: bool,
    was_middle_down: bool,
    left_hold_time: f32,
    drag_distance: f32,
    pub click_pulse: f32,
    pub right_click_pulse: f32,
    pub scroll_pulse: f32,
    pub combo_count: u32,
    combo_timer: f32,

    pub idle_time: f32,
    pub startled_timer: f32,

    /// Metal bowl helmet ("专武") state
    pub bowl_hold_timer: f32,
    pub bowl_drop_spring: Spring1D,
    pub bowl_opacity: f32,
    pub force_bowl_preview: bool,

    /// Cyber Wooden-Fish (赛博敲饭盆) + 4-stage rage + Bowl tier unlocks (Silver / 24K Gold / 500-hit RGB) + 1000-hit Merit Halo
    pub muyu_mode: bool,
    pub use_golden_bowl: bool,
    pub bowl_style: BowlStyle,
    pub use_merit_halo: bool,
    pub daily_fish_pct: u32,
    pub typing_react_enabled: bool,
    pub custom_text_count: usize,
    pub app_context: AppContext,
    pub is_late_night: bool,
    pub schedule_alert: ScheduleAlert,
    /// Optional demo timer triggered from tray menu to preview countdown -> "打卡打卡！"
    pub demo_countdown_timer: f32,
    pub demo_is_lunch: bool,
    last_schedule_alert: ScheduleAlert,
    celebration_spark_accum: f32,
    pub bonk_recorded_this_frame: bool,
    pub rage_recorded_this_frame: bool,
    pub merit_count: u64,
    pub bonk_rage_count: u32,
    pub rage_decay_timer: f32,
    pub rage_phase: RagePhase,
    pub rage_phase_timer: f32,
    stomp_steps_fired: u32,
    crash_fired: bool,
    refuse_cooldown: f32,
    anger_puff_accum: f32,

    /// DeepSeek signature meme: "⚠ 服务器繁忙，请稍后再试" overload & physical bonk-reboot!
    pub server_busy_timer: f32,
    pub server_busy_cooldown: f32,
    server_busy_smoke_accum: f32,
    wait_cursor_secs: f32,
    scroll_burst_window: f32,
    scroll_burst_notches: f32,
    click_burst_window: f32,
    click_burst_count: u32,

    /// Last cursor coordinate where a bonk landed (moving mouse resets 10-hit rage combo immediately)
    last_bonk_pos: Option<(i32, i32)>,

    /// Hybrid Cursor <-> Desktop-Pet Window-Titlebar Roaming (45s idle or manual trigger)
    pub roam_enabled: bool,
    pub roam_state: RoamState,
    roam_manual_grace: f32,
    roam_flip_spring: Spring1D,
    /// Logical vertical offset (px at 96 DPI) from hotspot anchor down to bottom of feet
    pub feet_offset_y: f32,
    /// True when the loaded skin includes side-profile walking frames (`walk_side_1.png` + `walk_side_2.png`)
    pub has_side_walk_frames: bool,
    pub has_side_walk_3: bool,
    pub has_side_walk_4: bool,

    /// Shake-to-Find zoom + dizziness ("晕船啦~") & Screen-Edge high-speed crash squash ("咚！")
    pub dizzy_timer: f32,
    dizzy_cooldown: f32,
    pub find_zoom_spring: Spring1D,
    find_zoom_timer: f32,
    shake_window_timer: f32,
    shake_reversals: u32,
    last_fast_vx_sign: f32,
    edge_crash_cooldown: f32,
    pub wall_squash_x_spring: Spring1D,
    pub wall_squash_y_spring: Spring1D,

    /// Camera viewfinder flash when `Ctrl+Alt+P` snaps a Non-Compliant ID Photo card to clipboard
    pub shutter_flash: f32,

    /// Global typing cadence rhythm, steady single-state focus peeking & work/sleep care reminders
    pub typing_active_timer: f32,
    pub peek_pose: PeekPose,
    locked_typing_peek: Option<PeekPose>,
    typing_lock_cursor: (i32, i32),
    pub last_click_pos: Option<(i32, i32)>,
    typing_beat_spring: Spring1D,
    typing_nod_flip: bool,
    rice_drop_accum: u32,
    active_work_secs: f32,
    late_night_remind_timer: f32,

    /// Brief shock timer on every bonk -> wide round blank-white shock eyes (`head_bonk.png`)
    pub bonk_shock_timer: f32,
    pub bowl_hit_spring: Spring1D,
    pub spoon_swing_spring: Spring1D,
    pub spoon_hold_timer: f32,
    pub spoon_opacity: f32,
    pub force_spoon_preview: bool,
    /// Non-zero during the exact 160ms hit-stop glass slam when the giant bowl smashes the screen!
    pub screen_impact_flash: f32,
    pub bowl_top_offset: [f32; 2],

    /// Baby Whale ("幼态过重") transformation + cheeky tongue-out taunt during 3s silence
    pub baby_whale_mode: bool,
    baby_facing_right: bool,
    baby_bubble_accum: f32,
    swirl_rub_accum: f32,
    last_move_angle: Option<f32>,
    pub tease_timer: f32,
    tease_flip: bool,

    blink_countdown: f32,
    blink_remaining: f32,
    rng_state: u32,

    squash_spring: Spring1D,
    tilt_spring: Spring1D,
    wand_spring: Spring1D,
    layer_rot_springs: Vec<Spring1D>,
    layer_y_springs: Vec<Spring1D>,

    trail_accum: f32,
    sleep_z_accum: f32,
    pub particles: Vec<Particle>,
}

const MAX_PARTICLES: usize = 72;
const STOMP_DURATION: f32 = 0.50;
const THROW_DURATION: f32 = 0.92;
const SILENCE_DURATION: f32 = 3.0;
const ROAM_IDLE_THRESHOLD: f32 = 45.0;
/// Automatic "服务器繁忙" triggers at most once every 5 minutes (300 seconds)
pub const SERVER_BUSY_AUTO_COOLDOWN: f32 = 300.0;
/// Logical horizontal travel per frame when walking side-profile along a window top border (4 frames = 52px full stride)
const WALK_STRIDE_PX: f32 = 13.0;

impl MageEngineState {
    pub fn new(layer_count: usize) -> Self {
        Self {
            time: 0.0,
            behavior: BehaviorState::Idle,
            os_cursor: OsCursorKind::Arrow,
            dpi_scale: 1.0,
            monitor_bounds: None,
            roam_rail: None,
            last_x: 0.0,
            last_y: 0.0,
            initialized_pos: false,
            vx: 0.0,
            vy: 0.0,
            speed: 0.0,
            was_left_down: false,
            was_right_down: false,
            was_middle_down: false,
            left_hold_time: 0.0,
            drag_distance: 0.0,
            click_pulse: 0.0,
            right_click_pulse: 0.0,
            scroll_pulse: 0.0,
            combo_count: 0,
            combo_timer: 0.0,
            idle_time: 0.0,
            startled_timer: 0.0,
            bowl_hold_timer: 0.0,
            bowl_drop_spring: Spring1D::new(0.0),
            bowl_opacity: 0.0,
            force_bowl_preview: false,
            muyu_mode: false,
            use_golden_bowl: false,
            bowl_style: BowlStyle::Silver,
            use_merit_halo: false,
            daily_fish_pct: 50,
            typing_react_enabled: true,
            custom_text_count: 0,
            app_context: AppContext::Normal,
            is_late_night: false,
            schedule_alert: ScheduleAlert::None,
            demo_countdown_timer: 0.0,
            demo_is_lunch: false,
            last_schedule_alert: ScheduleAlert::None,
            celebration_spark_accum: 0.0,
            bonk_recorded_this_frame: false,
            rage_recorded_this_frame: false,
            merit_count: 0,
            bonk_rage_count: 0,
            rage_decay_timer: 0.0,
            rage_phase: RagePhase::Calm,
            rage_phase_timer: 0.0,
            stomp_steps_fired: 0,
            crash_fired: false,
            refuse_cooldown: 0.0,
            anger_puff_accum: 0.0,
            server_busy_timer: 0.0,
            server_busy_cooldown: 0.0,
            server_busy_smoke_accum: 0.0,
            wait_cursor_secs: 0.0,
            scroll_burst_window: 0.0,
            scroll_burst_notches: 0.0,
            click_burst_window: 0.0,
            click_burst_count: 0,
            last_bonk_pos: None,
            roam_enabled: true,
            roam_state: RoamState::Attached,
            roam_manual_grace: 0.0,
            roam_flip_spring: Spring1D::new(1.0),
            feet_offset_y: 118.0,
            has_side_walk_frames: false,
            has_side_walk_3: false,
            has_side_walk_4: false,
            dizzy_timer: 0.0,
            dizzy_cooldown: 0.0,
            find_zoom_spring: Spring1D::new(1.0),
            find_zoom_timer: 0.0,
            shake_window_timer: 0.0,
            shake_reversals: 0,
            last_fast_vx_sign: 0.0,
            edge_crash_cooldown: 0.0,
            wall_squash_x_spring: Spring1D::new(1.0),
            wall_squash_y_spring: Spring1D::new(1.0),
            shutter_flash: 0.0,
            typing_active_timer: 0.0,
            peek_pose: PeekPose::None,
            locked_typing_peek: None,
            typing_lock_cursor: (0, 0),
            last_click_pos: None,
            typing_beat_spring: Spring1D::new(0.0),
            typing_nod_flip: false,
            rice_drop_accum: 0,
            active_work_secs: 0.0,
            late_night_remind_timer: 20.0,
            bonk_shock_timer: 0.0,
            bowl_hit_spring: Spring1D::new(0.0),
            spoon_swing_spring: Spring1D::new(0.0),
            spoon_hold_timer: 0.0,
            spoon_opacity: 0.0,
            force_spoon_preview: false,
            screen_impact_flash: 0.0,
            bowl_top_offset: [52.0, 2.0],
            baby_whale_mode: false,
            baby_facing_right: false,
            baby_bubble_accum: 0.0,
            swirl_rub_accum: 0.0,
            last_move_angle: None,
            tease_timer: 0.0,
            tease_flip: false,
            blink_countdown: 2.8,
            blink_remaining: 0.0,
            rng_state: 0x5A17_9E37,
            squash_spring: Spring1D::new(1.0),
            tilt_spring: Spring1D::new(0.0),
            wand_spring: Spring1D::new(0.0),
            layer_rot_springs: vec![Spring1D::new(0.0); layer_count],
            layer_y_springs: vec![Spring1D::new(0.0); layer_count],
            trail_accum: 0.0,
            sleep_z_accum: 0.0,
            particles: Vec::with_capacity(MAX_PARTICLES),
        }
    }

    pub fn set_environment(
        &mut self,
        dpi_scale: f32,
        monitor_bounds: [i32; 4],
        roam_rail: Option<[i32; 3]>,
    ) {
        self.dpi_scale = dpi_scale.clamp(1.0, 2.25);
        self.monitor_bounds = Some(monitor_bounds);
        self.roam_rail = roam_rail;
    }

    /// Adaptive FPS recommendation to drop idle CPU to near-zero while preserving butter-smooth 60-144Hz motion.
    pub fn recommended_fps(&self, target_fps: u32) -> u32 {
        if !self.particles.is_empty()
            || self.speed > 6.0
            || self.click_pulse > 0.01
            || self.right_click_pulse > 0.01
            || self.scroll_pulse.abs() > 0.01
            || self.typing_active_timer > 0.0
            || self.startled_timer > 0.0
            || self.dizzy_timer > 0.0
            || self.find_zoom_timer > 0.0
            || (self.find_zoom_spring.value - 1.0).abs() > 0.01
            || (self.wall_squash_x_spring.value - 1.0).abs() > 0.01
            || (self.wall_squash_y_spring.value - 1.0).abs() > 0.01
            || self.server_busy_timer > 0.0
            || self.shutter_flash > 0.01
            || self.rage_phase != RagePhase::Calm
            || self.roam_state != RoamState::Attached
            || self.demo_countdown_timer > 0.0
            || self.schedule_alert != ScheduleAlert::None
            || self.use_merit_halo
            || (self.bowl_opacity > 0.05 && self.bowl_style == BowlStyle::CyberRgb)
        {
            target_fps
        } else if self.behavior == BehaviorState::FlatSleep && !self.baby_whale_mode {
            15
        } else {
            24
        }
    }

    pub fn is_detached_roaming(&self) -> bool {
        !matches!(self.roam_state, RoamState::Attached)
    }

    /// Physical screen coordinates `(x, y)` where the hotspot anchor `(ANCHOR_X, ANCHOR_Y)` should be placed.
    pub fn effective_anchor_screen_pos(&self, cursor_x: i32, cursor_y: i32) -> (i32, i32) {
        match self.roam_state {
            RoamState::Attached => (cursor_x, cursor_y),
            RoamState::HoppingToPerch {
                start_x,
                start_y,
                target_x,
                target_y,
                progress,
            } => {
                let p = progress.clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - p) * (1.0 - p);
                let arc = -(p * std::f32::consts::PI).sin() * 54.0 * self.dpi_scale;
                let x = start_x + (target_x - start_x) * ease;
                let y = start_y + (target_y - start_y) * ease + arc;
                (x.round() as i32, y.round() as i32)
            }
            RoamState::PerchStroll { x, y, .. } => (x.round() as i32, y.round() as i32),
            RoamState::DashingBack {
                start_x,
                start_y,
                progress,
            } => {
                let p = progress.clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - p).powi(3);
                let x = start_x + (cursor_x as f32 - start_x) * ease;
                let y = start_y + (cursor_y as f32 - start_y) * ease;
                (x.round() as i32, y.round() as i32)
            }
        }
    }

    /// Trigger DeepSeek signature `"⚠ 服务器繁忙，请稍后再试"` overload state (manual demo or auto)!
    pub fn trigger_server_busy(&mut self) {
        if self.server_busy_timer > 0.0
            || matches!(
                self.rage_phase,
                RagePhase::Stomping | RagePhase::ThrowingBowl
            )
        {
            return;
        }
        self.server_busy_timer = 3.8;
        self.server_busy_cooldown = SERVER_BUSY_AUTO_COOLDOWN;
        self.server_busy_smoke_accum = 0.25;
        self.squash_spring.impulse(-2.2);
        let bx = self.bowl_top_offset[0];
        let by = self.bowl_top_offset[1];
        for i in 0..6 {
            let ang = (i as f32 / 6.0) * std::f32::consts::TAU;
            let p = Particle {
                kind: ParticleKind::DustPuff,
                x: bx + ang.cos() * 12.0,
                y: by + 16.0 + ang.sin() * 6.0,
                vx: ang.cos() * 22.0,
                vy: -26.0 - self.next_rand_01() * 16.0,
                age: 0.0,
                max_age: 0.55,
                size: 6.5,
                rgba: [195, 212, 238, 210],
            };
            self.push_particle(p);
        }
    }

    /// Automatic overload trigger strictly capped to once every 5 minutes (300s) and never during typing.
    fn try_trigger_server_busy_auto(&mut self) {
        if self.server_busy_cooldown <= 0.0 && self.typing_active_timer <= 0.0 {
            self.trigger_server_busy();
        }
    }

    fn reboot_from_server_busy(&mut self) {
        self.server_busy_timer = 0.0;
        self.wait_cursor_secs = 0.0;
        self.scroll_burst_notches = 0.0;
        self.click_burst_count = 0;

        self.trigger_bowl(1.4, 6.2);
        self.bowl_hit_spring.impulse(12.5);
        self.spoon_hold_timer = 1.25;
        self.spoon_opacity = 1.0;
        self.spoon_swing_spring.value = 18.0;
        self.spoon_swing_spring.vel = -540.0;
        self.squash_spring.impulse(-2.6);

        let bx = self.bowl_top_offset[0];
        let by = self.bowl_top_offset[1];
        self.push_particle(Particle {
            kind: ParticleKind::MeritText(SPRITE_REBOOT_OK),
            x: bx,
            y: by - 14.0,
            vx: 0.0,
            vy: -36.0,
            age: 0.0,
            max_age: 1.0,
            size: 1.0,
            rgba: [255, 255, 255, 255],
        });
        for i in 0..9 {
            let ang = (i as f32 / 9.0) * std::f32::consts::TAU;
            let spd = 55.0 + self.next_rand_01() * 45.0;
            self.push_particle(Particle {
                kind: ParticleKind::Spark,
                x: bx,
                y: by,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd,
                age: 0.0,
                max_age: 0.42,
                size: 3.0,
                rgba: [120, 255, 190, 245],
            });
        }
    }

    /// Hop off the cursor onto the foreground window's top titlebar (or taskbar top ledge) right now!
    pub fn trigger_roam_now(&mut self, manual: bool) {
        let Some([min_x, max_x, surface_y]) = self.roam_rail else {
            return;
        };
        if max_x <= min_x || matches!(self.rage_phase, RagePhase::Stomping | RagePhase::ThrowingBowl)
        {
            return;
        }
        let center_x_off = self.bowl_top_offset[0] * self.dpi_scale;
        let clamp_min = min_x as f32 - center_x_off;
        let clamp_max = (max_x as f32 - center_x_off).max(clamp_min);
        let target_x = self.last_x.clamp(clamp_min, clamp_max);
        let target_y = surface_y as f32 - self.feet_offset_y * self.dpi_scale;
        self.roam_manual_grace = if manual { 1.1 } else { 0.0 };
        self.roam_state = RoamState::HoppingToPerch {
            start_x: self.last_x,
            start_y: self.last_y,
            target_x,
            target_y,
            progress: 0.0,
        };
        self.squash_spring.impulse(-2.5);
    }

    /// Visual feedback right after copying an ID Photo Compliance card to the Windows clipboard!
    pub fn trigger_photo_shutter(&mut self) {
        self.shutter_flash = 1.0;
        self.squash_spring.impulse(-1.6);
        let bx = self.bowl_top_offset[0];
        let by = self.bowl_top_offset[1];
        self.push_particle(Particle {
            kind: ParticleKind::MeritText(SPRITE_SNAP_PHOTO),
            x: bx,
            y: by - 16.0,
            vx: 0.0,
            vy: -32.0,
            age: 0.0,
            max_age: 1.15,
            size: 1.0,
            rgba: [255, 255, 255, 255],
        });
    }

    /// Evaluate the character's current live pose against ID-photo rules -> `(stamp_label, is_pass, alert_red_bg)`.
    pub fn compliance_verdict(&self) -> (&'static str, bool, bool) {
        if self.baby_whale_mode {
            ("× 不合格：幼态过重", false, false)
        } else if matches!(
            self.rage_phase,
            RagePhase::ThrowingBowl | RagePhase::Stomping
        ) {
            ("× 不合格：暴力砸铁盆", false, true)
        } else if self.rage_phase == RagePhase::PuffedAngry {
            ("× 不合格：红温气鼓鼓", false, true)
        } else if self.rage_phase == RagePhase::Silenced {
            if self.tease_timer > 0.0 {
                ("× 不合格：对镜头吐舌", false, false)
            } else {
                ("× 不合格：背对镜头赌气", false, false)
            }
        } else if self.server_busy_timer > 0.0 {
            ("× 不合格：服务器繁忙宕机", false, true)
        } else if self.dizzy_timer > 0.0 {
            ("× 不合格：严重晕船眼花", false, false)
        } else if matches!(
            self.behavior,
            BehaviorState::FlatSleep | BehaviorState::Sleep | BehaviorState::Yawn
        ) {
            ("× 不合格：当场睡着摆烂", false, false)
        } else if self.is_detached_roaming() {
            ("× 不合格：擅离岗位溜达", false, false)
        } else if self.behavior == BehaviorState::Fidget && self.idle_time >= 5.5 {
            ("× 不合格：当众臭美梳头", false, false)
        } else if self.peek_pose != PeekPose::None {
            ("× 不合格：暗中探头偷看", false, false)
        } else if self.typing_active_timer > 0.0
            || matches!(
                self.schedule_alert,
                ScheduleAlert::LunchCountdown(_) | ScheduleAlert::LunchReady
            )
        {
            ("× 不合格：抱铁盆偷吃白饭", false, false)
        } else if self.bowl_opacity > 0.45 {
            ("× 不合格：头戴不锈钢饭盆", false, false)
        } else {
            ("✓ 勉强合格：疑似装乖", true, false)
        }
    }

    fn next_rand_01(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x as f32) / (u32::MAX as f32)
    }

    fn push_particle(&mut self, p: Particle) {
        if self.particles.len() >= MAX_PARTICLES {
            self.particles.remove(0);
        }
        self.particles.push(p);
    }

    fn trigger_bowl(&mut self, hold_secs: f32, slam_impulse: f32) {
        if matches!(
            self.rage_phase,
            RagePhase::ThrowingBowl | RagePhase::Silenced
        ) {
            return;
        }
        if self.bowl_hold_timer <= 0.05 && self.bowl_drop_spring.value < 0.5 {
            self.bowl_drop_spring.impulse(slam_impulse);
            self.squash_spring.impulse(-1.8);
        }
        self.bowl_hold_timer = self.bowl_hold_timer.max(hold_secs);
    }

    /// Execute one cyber wooden-fish bonk, advancing the 4-stage rage-throw state machine.
    pub fn trigger_muyu_bonk(&mut self) {
        let bx = self.bowl_top_offset[0];
        let by = self.bowl_top_offset[1];

        // During Stomping / ThrowingBowl / 3s Silenced cooldown: CANNOT BONK!
        if matches!(
            self.rage_phase,
            RagePhase::Stomping | RagePhase::ThrowingBowl | RagePhase::Silenced
        ) {
            if self.rage_phase == RagePhase::Silenced && self.refuse_cooldown <= 0.0 {
                self.refuse_cooldown = 0.48;
                self.tease_timer = 0.65;
                self.tease_flip = !self.tease_flip;
                self.squash_spring.impulse(-1.4);
                let jitter_x = (self.next_rand_01() - 0.5) * 14.0;
                let sprite_idx = if self.tease_flip {
                    SPRITE_TEASE
                } else {
                    SPRITE_REFUSE
                };
                self.push_particle(Particle {
                    kind: ParticleKind::MeritText(sprite_idx),
                    x: bx + jitter_x,
                    y: by - 12.0,
                    vx: jitter_x * 0.25,
                    vy: -34.0,
                    age: 0.0,
                    max_age: 0.74,
                    size: 1.0,
                    rgba: [255, 255, 255, 255],
                });
            }
            return;
        }

        self.merit_count = self.merit_count.wrapping_add(1);
        self.bonk_recorded_this_frame = true;
        self.bonk_rage_count = self.bonk_rage_count.saturating_add(1);
        // Short 1.2s rapid-tap window: normal everyday clicking never accumulates rage!
        self.rage_decay_timer = 1.20;
        if self.bonk_rage_count >= 6 {
            self.bonk_shock_timer = 0.20;
        }

        self.trigger_bowl(1.60, 6.2);
        if self.bowl_drop_spring.value > 0.65 {
            self.bowl_hit_spring.impulse(13.5);
        } else {
            self.bowl_hit_spring.impulse(9.0);
        }

        self.spoon_hold_timer = 1.45;
        self.spoon_opacity = 1.0;
        self.spoon_swing_spring.value = 18.0;
        self.spoon_swing_spring.vel = -560.0;
        self.squash_spring.impulse(-2.8);

        let wave_col = if self.bonk_rage_count >= 8 {
            [255, 130, 135, 240]
        } else if self.bowl_style == BowlStyle::CyberRgb {
            [235, 145, 255, 240]
        } else if self.merit_count % 5 == 0 {
            [130, 232, 255, 240]
        } else {
            [255, 224, 118, 240]
        };
        self.push_particle(Particle {
            kind: ParticleKind::BowlWave,
            x: bx,
            y: by + 2.0,
            vx: 0.0,
            vy: -3.0,
            age: 0.0,
            max_age: 0.34,
            size: 28.0,
            rgba: wave_col,
        });

        for i in 0..5 {
            let ang = -std::f32::consts::PI * (0.18 + 0.64 * (i as f32 / 4.0))
                + (self.next_rand_01() - 0.5) * 0.22;
            let spd = 48.0 + self.next_rand_01() * 52.0;
            let max_age = 0.28 + self.next_rand_01() * 0.14;
            let size = 2.0 + self.next_rand_01() * 1.8;
            self.push_particle(Particle {
                kind: ParticleKind::Spark,
                x: bx,
                y: by,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd,
                age: 0.0,
                max_age,
                size,
                rgba: wave_col,
            });
        }

        if self.bonk_rage_count == 7 {
            self.spawn_eye_corner_tears();
        }

        if self.bonk_rage_count >= 10 {
            self.rage_recorded_this_frame = true;
            self.rage_phase = RagePhase::Stomping;
            self.rage_phase_timer = 0.0;
            self.stomp_steps_fired = 0;
            self.crash_fired = false;
            self.spoon_hold_timer = 0.0;
            self.bowl_hold_timer = 2.0;
            self.push_particle(Particle {
                kind: ParticleKind::MeritText(SPRITE_RAGE),
                x: bx,
                y: by - 14.0,
                vx: 0.0,
                vy: -28.0,
                age: 0.0,
                max_age: 0.95,
                size: 1.0,
                rgba: [255, 255, 255, 255],
            });
            self.push_particle(Particle {
                kind: ParticleKind::AngerMark,
                x: bx + 22.0,
                y: by + 16.0,
                vx: 4.0,
                vy: -8.0,
                age: 0.0,
                max_age: 0.85,
                size: 9.0,
                rgba: [255, 75, 85, 245],
            });
            return;
        } else if self.bonk_rage_count >= 8 {
            let just_triggered = self.rage_phase != RagePhase::PuffedAngry;
            self.rage_phase = RagePhase::PuffedAngry;
            if just_triggered {
                self.push_particle(Particle {
                    kind: ParticleKind::MeritText(SPRITE_ANGRY),
                    x: bx,
                    y: by - 14.0,
                    vx: 0.0,
                    vy: -36.0,
                    age: 0.0,
                    max_age: 0.88,
                    size: 1.0,
                    rgba: [255, 255, 255, 255],
                });
                self.push_particle(Particle {
                    kind: ParticleKind::AngerMark,
                    x: bx + 20.0,
                    y: by + 16.0,
                    vx: 5.0,
                    vy: -10.0,
                    age: 0.0,
                    max_age: 0.75,
                    size: 8.0,
                    rgba: [255, 80, 90, 240],
                });
                return;
            }
        }

        let text_idx = self.pick_context_popup_sprite();
        let jitter_x = (self.next_rand_01() - 0.5) * 18.0;
        let p = Particle {
            kind: ParticleKind::MeritText(text_idx),
            x: bx + jitter_x,
            y: by - 12.0,
            vx: jitter_x * 0.35,
            vy: -38.0 - self.next_rand_01() * 10.0,
            age: 0.0,
            max_age: 0.88,
            size: 1.0,
            rgba: [255, 255, 255, 255],
        };
        self.push_particle(p);
    }

    fn pick_context_popup_sprite(&self) -> usize {
        if self.custom_text_count > 0 {
            return BUILTIN_SPRITE_COUNT + ((self.merit_count as usize) % self.custom_text_count);
        }
        match self.app_context {
            AppContext::Coding => match self.merit_count % 6 {
                0 => SPRITE_BUG_MINUS,
                1 => SPRITE_CODE_PLUS,
                2 => SPRITE_MERIT,
                3 => SPRITE_BUILD_PASS,
                4 => SPRITE_TOKEN,
                _ => SPRITE_RICE,
            },
            AppContext::Chat => match self.merit_count % 5 {
                0 | 3 => SPRITE_SLACK,
                1 => SPRITE_RICE,
                2 => SPRITE_MERIT,
                _ => SPRITE_DANG,
            },
            AppContext::Browser => match self.merit_count % 6 {
                0 | 3 => SPRITE_MERIT,
                1 => SPRITE_RICE,
                2 => SPRITE_SLACK,
                4 => SPRITE_TOKEN,
                _ => SPRITE_DANG,
            },
            AppContext::Normal => match self.merit_count % 7 {
                0 | 3 => SPRITE_RICE,
                2 | 5 => SPRITE_TOKEN,
                6 => SPRITE_DANG,
                _ => SPRITE_MERIT,
            },
        }
    }

    pub fn trigger_golden_bowl_unlock_celebration(&mut self) {
        self.bowl_style = BowlStyle::Gold24k;
        self.use_golden_bowl = true;
        self.spawn_milestone_burst(SPRITE_GOLDEN_UNLOCK, [255, 218, 72, 250]);
    }

    pub fn trigger_rgb_bowl_unlock_celebration(&mut self) {
        self.bowl_style = BowlStyle::CyberRgb;
        self.use_golden_bowl = false;
        self.spawn_milestone_burst(SPRITE_NEON_UNLOCK, [245, 130, 255, 250]);
    }

    pub fn trigger_merit_halo_unlock_celebration(&mut self) {
        self.use_merit_halo = true;
        self.spawn_milestone_burst(SPRITE_HALO_UNLOCK, [255, 234, 95, 250]);
    }

    fn spawn_milestone_burst(&mut self, sprite_idx: usize, spark_col: [u8; 4]) {
        let bx = self.bowl_top_offset[0];
        let by = self.bowl_top_offset[1];
        self.push_particle(Particle {
            kind: ParticleKind::MeritText(sprite_idx),
            x: bx,
            y: by - 18.0,
            vx: 0.0,
            vy: -32.0,
            age: 0.0,
            max_age: 1.45,
            size: 1.0,
            rgba: [255, 255, 255, 255],
        });
        for i in 0..14 {
            let ang = (i as f32 / 14.0) * std::f32::consts::TAU;
            let spd = 65.0 + self.next_rand_01() * 55.0;
            self.push_particle(Particle {
                kind: ParticleKind::Spark,
                x: bx,
                y: by,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd,
                age: 0.0,
                max_age: 0.58,
                size: 3.5,
                rgba: spark_col,
            });
        }
    }

    fn spawn_falling_rice_grains(&mut self) {
        let bx = self.bowl_top_offset[0];
        let by = self.bowl_top_offset[1];
        for _ in 0..2 {
            let rx = bx + (self.next_rand_01() - 0.5) * 26.0;
            let ry = by - 36.0 - self.next_rand_01() * 14.0;
            let p = Particle {
                kind: ParticleKind::RiceGrain,
                x: rx,
                y: ry,
                vx: (bx - rx) * 0.45,
                vy: 42.0 + self.next_rand_01() * 25.0,
                age: 0.0,
                max_age: 0.52,
                size: 3.6 + self.next_rand_01() * 1.0,
                rgba: [255, 252, 240, 250],
            };
            self.push_particle(p);
        }
    }

    fn spawn_eye_corner_tears(&mut self) {
        let bx = self.bowl_top_offset[0];
        let eye_y = self.bowl_top_offset[1] + 35.0;
        for dir in [-1.0f32, 1.0] {
            self.push_particle(Particle {
                kind: ParticleKind::TearDrop,
                x: bx + dir * 16.0,
                y: eye_y,
                vx: dir * 46.0,
                vy: -32.0,
                age: 0.0,
                max_age: 0.58,
                size: 4.8,
                rgba: [120, 218, 255, 245],
            });
        }
    }

    fn spawn_stomp_dust(&mut self) {
        let bx = self.bowl_top_offset[0];
        let foot_y = self.bowl_top_offset[1] + 106.0;
        for dir in [-1.0f32, 1.0] {
            let p = Particle {
                kind: ParticleKind::DustPuff,
                x: bx + dir * 14.0,
                y: foot_y,
                vx: dir * (28.0 + self.next_rand_01() * 18.0),
                vy: -12.0 - self.next_rand_01() * 10.0,
                age: 0.0,
                max_age: 0.36,
                size: 5.5 + self.next_rand_01() * 2.5,
                rgba: [235, 242, 255, 215],
            };
            self.push_particle(p);
        }
    }

    fn spawn_screen_crash_sparks(&mut self) {
        let cx = 86.0;
        let cy = 76.0;
        self.push_particle(Particle {
            kind: ParticleKind::BowlWave,
            x: cx,
            y: cy,
            vx: 0.0,
            vy: 0.0,
            age: 0.0,
            max_age: 0.40,
            size: 105.0,
            rgba: [255, 244, 190, 250],
        });
        for i in 0..14 {
            let ang = (i as f32 / 14.0) * std::f32::consts::TAU + self.next_rand_01() * 0.25;
            let spd = 150.0 + self.next_rand_01() * 120.0;
            self.push_particle(Particle {
                kind: ParticleKind::Spark,
                x: cx + ang.cos() * 24.0,
                y: cy + ang.sin() * 24.0,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd,
                age: 0.0,
                max_age: 0.38,
                size: 4.5,
                rgba: [255, 232, 145, 250],
            });
        }
    }

    fn spawn_click_burst(&mut self, is_right: bool) {
        let primary = if is_right {
            [196, 130, 255, 235]
        } else if self.combo_count >= 3 {
            [255, 224, 115, 245]
        } else {
            [125, 225, 255, 235]
        };

        self.push_particle(Particle {
            kind: ParticleKind::Ring,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            age: 0.0,
            max_age: 0.22,
            size: if is_right {
                18.0
            } else {
                15.0 + (self.combo_count.min(4) as f32) * 2.0
            },
            rgba: primary,
        });

        let count = if is_right {
            7
        } else {
            6 + (self.combo_count.min(4) as usize)
        };
        for i in 0..count {
            let base_ang = (i as f32 / count as f32) * std::f32::consts::TAU;
            let jitter = (self.next_rand_01() - 0.5) * 0.45;
            let ang = base_ang + jitter;
            let spd = 45.0 + self.next_rand_01() * 55.0;
            let max_age = 0.28 + self.next_rand_01() * 0.14;
            let size = 2.2 + self.next_rand_01() * 2.0;
            self.push_particle(Particle {
                kind: ParticleKind::Spark,
                x: ang.cos() * 2.0,
                y: ang.sin() * 2.0,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd,
                age: 0.0,
                max_age,
                size,
                rgba: primary,
            });
        }
    }

    /// Toggle "幼态过重" Baby Whale form with puff cloud & bubble VFX!
    pub fn toggle_baby_whale(&mut self) {
        self.set_baby_whale(!self.baby_whale_mode);
    }

    pub fn set_baby_whale(&mut self, active: bool) {
        if self.baby_whale_mode == active {
            return;
        }
        if active
            && matches!(
                self.rage_phase,
                RagePhase::Stomping | RagePhase::ThrowingBowl
            )
        {
            return;
        }
        self.baby_whale_mode = active;
        self.swirl_rub_accum = 0.0;
        self.last_move_angle = None;
        self.baby_bubble_accum = 0.0;
        self.squash_spring.impulse(if active { -3.4 } else { 2.8 });
        if active {
            self.bowl_hold_timer = 0.0;
            self.spoon_hold_timer = 0.0;
            self.peek_pose = PeekPose::None;
            if self.rage_phase == RagePhase::Silenced {
                self.rage_phase = RagePhase::Calm;
                self.bonk_rage_count = 0;
            }
        }
        self.spawn_transform_puff(active);
    }

    fn spawn_transform_puff(&mut self, to_baby: bool) {
        let cx = self.bowl_top_offset[0];
        let cy = self.bowl_top_offset[1] + 46.0;
        for i in 0..10 {
            let ang = (i as f32 / 10.0) * std::f32::consts::TAU + self.next_rand_01() * 0.3;
            let spd = 34.0 + self.next_rand_01() * 38.0;
            let sz = 8.0 + self.next_rand_01() * 6.5;
            let col = if i % 2 == 0 {
                [242, 250, 255, 225]
            } else {
                [150, 228, 255, 210]
            };
            let p = Particle {
                kind: ParticleKind::DustPuff,
                x: cx + ang.cos() * 10.0,
                y: cy + ang.sin() * 10.0,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd - 12.0,
                age: 0.0,
                max_age: 0.44 + self.next_rand_01() * 0.14,
                size: sz,
                rgba: col,
            };
            self.push_particle(p);
        }
        for _ in 0..4 {
            self.spawn_water_bubble();
        }
        let sprite = if to_baby {
            SPRITE_BABY_WHALE
        } else {
            SPRITE_BABY_BACK
        };
        self.push_particle(Particle {
            kind: ParticleKind::MeritText(sprite),
            x: cx,
            y: self.bowl_top_offset[1] - 10.0,
            vx: 0.0,
            vy: -32.0,
            age: 0.0,
            max_age: 0.92,
            size: 1.0,
            rgba: [255, 255, 255, 255],
        });
    }

    fn spawn_water_bubble(&mut self) {
        let bx = self.bowl_top_offset[0] + (self.next_rand_01() - 0.5) * 44.0;
        let by = self.bowl_top_offset[1] + 24.0 + (self.next_rand_01() - 0.5) * 18.0;
        let vx = (self.next_rand_01() - 0.5) * 18.0;
        let vy = -24.0 - self.next_rand_01() * 20.0;
        let sz = 3.2 + self.next_rand_01() * 3.8;
        let max_age = 0.85 + self.next_rand_01() * 0.55;
        self.push_particle(Particle {
            kind: ParticleKind::WaterBubble,
            x: bx,
            y: by,
            vx,
            vy,
            age: 0.0,
            max_age,
            size: sz,
            rgba: [150, 232, 255, 215],
        });
    }

    pub fn update(&mut self, input: &InputSnapshot, layers: &[LayerSpec], dt: f32) {
        let dt = dt.clamp(0.001, 0.05);
        let inv_dpi = 1.0 / self.dpi_scale.max(1.0);
        self.time += dt;
        self.os_cursor = input.os_cursor;
        self.app_context = input.app_context;
        self.is_late_night = input.is_late_night;
        self.bonk_recorded_this_frame = false;
        self.rage_recorded_this_frame = false;

        // Resolve active schedule alert (real clock OR tray 5s demo preview)
        if self.demo_countdown_timer > 0.0 {
            self.demo_countdown_timer = (self.demo_countdown_timer - dt).max(0.0);
            if self.demo_countdown_timer > 4.0 {
                let sec = (self.demo_countdown_timer - 4.0).ceil() as u16;
                self.schedule_alert = if self.demo_is_lunch {
                    ScheduleAlert::LunchCountdown(sec.max(1))
                } else {
                    ScheduleAlert::OffWorkCountdown(sec.max(1))
                };
            } else if self.demo_countdown_timer > 0.0 {
                self.schedule_alert = if self.demo_is_lunch {
                    ScheduleAlert::LunchReady
                } else {
                    ScheduleAlert::PunchOutNow
                };
            } else {
                self.schedule_alert = ScheduleAlert::None;
            }
        } else {
            self.schedule_alert = input.schedule_alert;
        }

        if matches!(
            self.schedule_alert,
            ScheduleAlert::LunchReady | ScheduleAlert::PunchOutNow
        ) {
            let just_finished = !matches!(
                self.last_schedule_alert,
                ScheduleAlert::LunchReady | ScheduleAlert::PunchOutNow
            );
            self.celebration_spark_accum += dt;
            if just_finished || self.celebration_spark_accum >= 1.2 {
                self.celebration_spark_accum = 0.0;
                let bx = self.bowl_top_offset[0];
                let by = self.bowl_top_offset[1];
                let col = if self.schedule_alert == ScheduleAlert::LunchReady {
                    [255, 224, 118, 245]
                } else {
                    [130, 245, 195, 245]
                };
                for i in 0..8 {
                    let ang = (i as f32 / 8.0) * std::f32::consts::TAU;
                    let spd = 55.0 + self.next_rand_01() * 55.0;
                    self.push_particle(Particle {
                        kind: ParticleKind::Spark,
                        x: bx,
                        y: by - 4.0,
                        vx: ang.cos() * spd,
                        vy: ang.sin() * spd,
                        age: 0.0,
                        max_age: 0.50,
                        size: 3.0,
                        rgba: col,
                    });
                }
            }
        } else {
            self.celebration_spark_accum = 0.0;
        }
        self.last_schedule_alert = self.schedule_alert;

        let cx = input.cursor_x as f32;
        let cy = input.cursor_y as f32;
        if !self.initialized_pos {
            self.last_x = cx;
            self.last_y = cy;
            self.initialized_pos = true;
        }

        // Convert physical cursor delta into logical 96-DPI units so physics & thresholds feel identical on 1080p & 4K!
        let dx = (cx - self.last_x) * inv_dpi;
        let dy = (cy - self.last_y) * inv_dpi;
        self.last_x = cx;
        self.last_y = cy;

        let inst_vx = dx / dt;
        let inst_vy = dy / dt;
        let smooth = 1.0 - (-18.0 * dt).exp();
        self.vx += (inst_vx - self.vx) * smooth;
        self.vy += (inst_vy - self.vy) * smooth;
        self.speed = (self.vx * self.vx + self.vy * self.vy).sqrt();

        let moved = (dx * dx + dy * dy).sqrt();
        let left_pressed = input.left_down && !self.was_left_down;
        let left_released = !input.left_down && self.was_left_down;
        let right_pressed = input.right_down && !self.was_right_down;
        let middle_pressed = input.middle_down && !self.was_middle_down;
        let scrolled = input.scroll_delta.abs() > 0.01;

        // -----------------------------------------------------------------
        // Feature 3.4A: Rapid Shake-to-Find Cursor Zoom + Dizziness ("晕船啦~")
        // -----------------------------------------------------------------
        if self.dizzy_cooldown > 0.0 {
            self.dizzy_cooldown = (self.dizzy_cooldown - dt).max(0.0);
        }
        if self.dizzy_timer > 0.0 {
            self.dizzy_timer = (self.dizzy_timer - dt).max(0.0);
        }
        if self.find_zoom_timer > 0.0 {
            self.find_zoom_timer = (self.find_zoom_timer - dt).max(0.0);
        }
        if self.vx.abs() > 740.0 && !input.left_down {
            let sign = self.vx.signum();
            if self.last_fast_vx_sign != 0.0 && sign != self.last_fast_vx_sign {
                self.shake_reversals += 1;
                self.shake_window_timer = 0.58;
                if self.shake_reversals >= 4 && self.dizzy_cooldown <= 0.0 {
                    self.shake_reversals = 0;
                    self.dizzy_cooldown = 4.2;
                    self.dizzy_timer = 1.95;
                    self.find_zoom_timer = 1.25;
                    self.squash_spring.impulse(-2.2);
                    let bx = self.bowl_top_offset[0];
                    let by = self.bowl_top_offset[1];
                    self.push_particle(Particle {
                        kind: ParticleKind::MeritText(SPRITE_DIZZY),
                        x: bx,
                        y: by - 16.0,
                        vx: 0.0,
                        vy: -30.0,
                        age: 0.0,
                        max_age: 1.10,
                        size: 1.0,
                        rgba: [255, 255, 255, 255],
                    });
                }
            }
            self.last_fast_vx_sign = sign;
        }
        if self.shake_window_timer > 0.0 {
            self.shake_window_timer = (self.shake_window_timer - dt).max(0.0);
            if self.shake_window_timer == 0.0 {
                self.shake_reversals = 0;
                self.last_fast_vx_sign = 0.0;
            }
        }
        let target_find_zoom = if self.find_zoom_timer > 0.0 { 1.42 } else { 1.0 };
        self.find_zoom_spring.step(target_find_zoom, 240.0, 16.0, dt);

        // -----------------------------------------------------------------
        // Feature 3.4B: High-Speed Screen-Edge Crash Squash ("咚！")
        // -----------------------------------------------------------------
        if self.edge_crash_cooldown > 0.0 {
            self.edge_crash_cooldown = (self.edge_crash_cooldown - dt).max(0.0);
        }
        if let Some([ml, mt, mr, mb]) = self.monitor_bounds {
            if self.speed > 920.0
                && !input.left_down
                && self.edge_crash_cooldown <= 0.0
                && !self.is_detached_roaming()
            {
                let hit_x = (input.cursor_x <= ml + 4 && self.vx < -500.0)
                    || (input.cursor_x >= mr - 5 && self.vx > 500.0);
                let hit_y = (input.cursor_y <= mt + 4 && self.vy < -500.0)
                    || (input.cursor_y >= mb - 5 && self.vy > 500.0);
                if hit_x || hit_y {
                    self.edge_crash_cooldown = 1.15;
                    if hit_x {
                        self.wall_squash_x_spring.value = 0.72;
                        self.wall_squash_x_spring.vel = -2.5;
                        self.wall_squash_y_spring.value = 1.24;
                    } else {
                        self.wall_squash_y_spring.value = 0.74;
                        self.wall_squash_y_spring.vel = -2.5;
                        self.wall_squash_x_spring.value = 1.24;
                    }
                    self.trigger_bowl(0.85, 6.2);
                    let bx = self.bowl_top_offset[0];
                    let by = self.bowl_top_offset[1];
                    self.push_particle(Particle {
                        kind: ParticleKind::MeritText(SPRITE_CRASH_WALL),
                        x: bx,
                        y: by - 12.0,
                        vx: 0.0,
                        vy: -34.0,
                        age: 0.0,
                        max_age: 0.78,
                        size: 1.0,
                        rgba: [255, 255, 255, 255],
                    });
                    for i in 0..6 {
                        let ang = (i as f32 / 6.0) * std::f32::consts::TAU;
                        let spd = 60.0 + self.next_rand_01() * 50.0;
                        self.push_particle(Particle {
                            kind: ParticleKind::Spark,
                            x: 0.0,
                            y: 0.0,
                            vx: ang.cos() * spd,
                            vy: ang.sin() * spd,
                            age: 0.0,
                            max_age: 0.34,
                            size: 2.8,
                            rgba: [255, 208, 125, 240],
                        });
                    }
                }
            }
        }
        self.wall_squash_x_spring.step(1.0, 310.0, 15.0, dt);
        self.wall_squash_y_spring.step(1.0, 310.0, 15.0, dt);

        // Reset 10-hit bonk rage combo immediately if user moves the mouse away (only in-place rapid bonks build rage!)
        if moved > 8.0 && matches!(self.rage_phase, RagePhase::Calm | RagePhase::PuffedAngry) {
            self.bonk_rage_count = 0;
            self.rage_decay_timer = 0.0;
            self.rage_phase = RagePhase::Calm;
        }

        // -----------------------------------------------------------------
        // Feature 3.1: DeepSeek "⚠ 服务器繁忙，请稍后再试" (max once per 5 min, NEVER during typing!)
        // -----------------------------------------------------------------
        if self.server_busy_cooldown > 0.0 {
            self.server_busy_cooldown = (self.server_busy_cooldown - dt).max(0.0);
        }
        if self.os_cursor == OsCursorKind::Wait && self.typing_active_timer <= 0.0 {
            self.wait_cursor_secs += dt;
            if self.wait_cursor_secs >= 2.5 {
                self.wait_cursor_secs = 0.0;
                self.try_trigger_server_busy_auto();
            }
        } else {
            self.wait_cursor_secs = (self.wait_cursor_secs - dt * 2.0).max(0.0);
        }

        // Fixed 1.1s scroll-burst window (does NOT extend infinitely on each notch)
        if self.scroll_burst_window > 0.0 {
            self.scroll_burst_window = (self.scroll_burst_window - dt).max(0.0);
            if self.scroll_burst_window == 0.0 {
                self.scroll_burst_notches = 0.0;
            }
        }
        if scrolled {
            if self.scroll_burst_window <= 0.0 {
                self.scroll_burst_window = 1.1;
                self.scroll_burst_notches = 0.0;
            }
            self.scroll_burst_notches += input.scroll_delta.abs();
            if self.scroll_burst_notches >= 18.0 {
                self.scroll_burst_notches = 0.0;
                self.scroll_burst_window = 0.0;
                self.try_trigger_server_busy_auto();
            }
        }

        // Fixed 1.0s click-burst window
        if self.click_burst_window > 0.0 {
            self.click_burst_window = (self.click_burst_window - dt).max(0.0);
            if self.click_burst_window == 0.0 {
                self.click_burst_count = 0;
            }
        }
        if left_pressed {
            if self.click_burst_window <= 0.0 {
                self.click_burst_window = 1.0;
                self.click_burst_count = 0;
            }
            self.click_burst_count += 1;
            let non_muyu_overload = !self.muyu_mode && self.click_burst_count >= 10;
            let silence_mash_overload =
                self.rage_phase == RagePhase::Silenced && self.click_burst_count >= 6;
            if non_muyu_overload || silence_mash_overload {
                self.click_burst_count = 0;
                self.click_burst_window = 0.0;
                self.try_trigger_server_busy_auto();
            }
        }

        if self.server_busy_timer > 0.0 {
            self.server_busy_timer = (self.server_busy_timer - dt).max(0.0);
            self.server_busy_smoke_accum += dt;
            if self.server_busy_smoke_accum >= 0.28 {
                self.server_busy_smoke_accum = 0.0;
                let bx = self.bowl_top_offset[0] + (self.next_rand_01() - 0.5) * 20.0;
                let by = self.bowl_top_offset[1] + 6.0;
                let p = Particle {
                    kind: ParticleKind::DustPuff,
                    x: bx,
                    y: by,
                    vx: (self.next_rand_01() - 0.5) * 18.0,
                    vy: -26.0 - self.next_rand_01() * 14.0,
                    age: 0.0,
                    max_age: 0.55,
                    size: 5.5 + self.next_rand_01() * 2.5,
                    rgba: [188, 206, 232, 200],
                };
                self.push_particle(p);
            }
        }

        // Detect circular "rubbing head" gesture -> transforms into Baby Whale ("幼态过重")!
        if moved > 3.0 && self.speed > 110.0 && self.speed < 2200.0 && !input.left_down {
            let ang = dy.atan2(dx);
            if let Some(prev) = self.last_move_angle {
                let mut delta = ang - prev;
                while delta > std::f32::consts::PI {
                    delta -= std::f32::consts::TAU;
                }
                while delta < -std::f32::consts::PI {
                    delta += std::f32::consts::TAU;
                }
                if delta.abs() > 0.04 && delta.abs() < 1.35 {
                    if self.swirl_rub_accum != 0.0
                        && delta.signum() != self.swirl_rub_accum.signum()
                    {
                        self.swirl_rub_accum *= 0.65;
                    }
                    self.swirl_rub_accum += delta;
                    if self.swirl_rub_accum.abs() >= 11.5 && !self.baby_whale_mode {
                        self.set_baby_whale(true);
                    }
                }
            }
            self.last_move_angle = Some(ang);
        } else {
            let decay = 2.8 * dt;
            if self.swirl_rub_accum.abs() <= decay {
                self.swirl_rub_accum = 0.0;
            } else {
                self.swirl_rub_accum -= self.swirl_rub_accum.signum() * decay;
            }
            if moved < 1.0 {
                self.last_move_angle = None;
            }
        }

        if middle_pressed {
            self.toggle_baby_whale();
        }

        if self.baby_whale_mode {
            if self.vx > 150.0 {
                self.baby_facing_right = true;
            } else if self.vx < -150.0 {
                self.baby_facing_right = false;
            }
            let bubble_interval = if self.speed > 260.0 { 0.22 } else { 0.48 };
            self.baby_bubble_accum += dt;
            if self.baby_bubble_accum >= bubble_interval {
                self.baby_bubble_accum = 0.0;
                self.spawn_water_bubble();
            }
        }

        let was_sleeping = matches!(
            self.behavior,
            BehaviorState::Sleep | BehaviorState::FlatSleep
        );

        let typed = self.typing_react_enabled && input.keystrokes > 0;
        if input.keystrokes > 0 {
            // Typing ALWAYS resets idle_time so Fat Fish NEVER wanders off or falls asleep while you type!
            self.idle_time = 0.0;
        }
        if left_pressed {
            self.last_click_pos = Some((input.cursor_x, input.cursor_y));
        }

        // Steady single-state typing mode: NO floating popup spam, NO server-busy, NO roaming!
        if typed {
            self.typing_active_timer = 3.0;
            self.typing_nod_flip = !self.typing_nod_flip;
            if self.peek_pose == PeekPose::None {
                self.typing_beat_spring.impulse(if self.typing_nod_flip {
                    14.0
                } else {
                    -14.0
                });
            }
            self.rice_drop_accum = self.rice_drop_accum.saturating_add(input.keystrokes);

            if self.peek_pose == PeekPose::Up && self.rice_drop_accum >= 3 {
                self.rice_drop_accum = 0;
                self.spawn_falling_rice_grains();
            }
        }
        if self.typing_active_timer > 0.0 {
            self.typing_active_timer = (self.typing_active_timer - dt).max(0.0);
        }
        self.typing_beat_spring.step(0.0, 220.0, 18.0, dt);

        // Steady typing peek pose (NO side-peek! Only Down above focus, Up below focus, or steady body_eat!)
        if self.typing_active_timer > 0.0
            && self.rage_phase == RagePhase::Calm
            && self.click_pulse <= 0.1
            && self.speed < 280.0
            && !self.is_detached_roaming()
        {
            let cursor_shifted = {
                let ddx = (input.cursor_x - self.typing_lock_cursor.0) as f32 * inv_dpi;
                let ddy = (input.cursor_y - self.typing_lock_cursor.1) as f32 * inv_dpi;
                (ddx * ddx + ddy * ddy).sqrt() > 24.0
            };
            if self.locked_typing_peek.is_none() || cursor_shifted {
                let candidate = if input.os_cursor == OsCursorKind::IBeam {
                    PeekPose::None
                } else if let Some((fx, fy)) = input.focus_pos.or(self.last_click_pos) {
                    let rel_x = (fx - input.cursor_x) as f32 * inv_dpi;
                    let rel_y = (fy - input.cursor_y) as f32 * inv_dpi;
                    if rel_y > 68.0 && rel_x.abs() <= rel_y * 1.15 {
                        PeekPose::Down
                    } else if rel_y < -68.0 && rel_x.abs() <= (-rel_y) * 1.15 {
                        PeekPose::Up
                    } else {
                        PeekPose::None
                    }
                } else {
                    PeekPose::None
                };
                self.locked_typing_peek = Some(candidate);
                self.typing_lock_cursor = (input.cursor_x, input.cursor_y);
            }
            self.peek_pose = self.locked_typing_peek.unwrap_or(PeekPose::None);
        } else {
            self.locked_typing_peek = None;
            self.peek_pose = PeekPose::None;
        }

        // -----------------------------------------------------------------
        // Feature 3.2: Hybrid Window-Titlebar / Taskbar Roaming Timeline
        // -----------------------------------------------------------------
        if self.roam_manual_grace > 0.0 {
            self.roam_manual_grace = (self.roam_manual_grace - dt).max(0.0);
        }
        let mouse_woke = (self.roam_manual_grace <= 0.0 && moved > 3.5)
            || left_pressed
            || right_pressed
            || middle_pressed
            || scrolled
            || input.keystrokes > 0;

        match self.roam_state {
            RoamState::Attached => {
                if self.roam_enabled
                    && self.idle_time >= ROAM_IDLE_THRESHOLD
                    && self.typing_active_timer <= 0.0
                    && self.rage_phase == RagePhase::Calm
                    && self.server_busy_timer <= 0.0
                {
                    self.trigger_roam_now(false);
                }
            }
            RoamState::HoppingToPerch {
                start_x,
                start_y,
                target_x,
                target_y,
                mut progress,
            } => {
                if mouse_woke {
                    let (cur_rx, cur_ry) = self.effective_anchor_screen_pos(input.cursor_x, input.cursor_y);
                    self.start_roam_dash_back(cur_rx as f32, cur_ry as f32);
                } else {
                    progress += dt / 0.44;
                    if progress >= 1.0 {
                        self.squash_spring.impulse(-1.8);
                        self.roam_state = RoamState::PerchStroll {
                            x: target_x,
                            y: target_y,
                            dir: if self.next_rand_01() > 0.5 { 1.0 } else { -1.0 },
                            walk_dist_px: 0.0,
                            phase_timer: 3.6,
                            sub_pose: RoamSubPose::Walk,
                        };
                    } else {
                        self.roam_state = RoamState::HoppingToPerch {
                            start_x,
                            start_y,
                            target_x,
                            target_y,
                            progress,
                        };
                    }
                }
            }
            RoamState::PerchStroll {
                mut x,
                mut y,
                mut dir,
                mut walk_dist_px,
                mut phase_timer,
                mut sub_pose,
            } => {
                if mouse_woke || !self.roam_enabled {
                    self.start_roam_dash_back(x, y);
                } else {
                    if let Some([min_x, max_x, surface_y]) = self.roam_rail {
                        // Keep feet flush on the exact physical window top border / taskbar ledge at any DPI & size
                        let center_x_off = self.bowl_top_offset[0] * self.dpi_scale;
                        let clamp_min = min_x as f32 - center_x_off;
                        let clamp_max = (max_x as f32 - center_x_off).max(clamp_min);
                        let target_y = surface_y as f32 - self.feet_offset_y * self.dpi_scale;
                        y += (target_y - y) * (1.0 - (-8.0 * dt).exp());
                        if sub_pose == RoamSubPose::Walk {
                            // Discrete footstep cadence curve: surges smoothly through passing pose and plants cleanly on contact!
                            let footstep_px = if self.has_side_walk_4 {
                                WALK_STRIDE_PX * 2.0
                            } else {
                                WALK_STRIDE_PX
                            };
                            let stride_u = (walk_dist_px / footstep_px).fract();
                            let cadence_mul =
                                0.62 + 0.62 * (stride_u * std::f32::consts::PI).sin();
                            let step_logical = 46.0 * cadence_mul * dt;
                            walk_dist_px += step_logical;
                            x += dir * step_logical * self.dpi_scale;
                            if x <= clamp_min {
                                x = clamp_min;
                                dir = 1.0;
                            } else if x >= clamp_max {
                                x = clamp_max;
                                dir = -1.0;
                            }
                            if self.baby_whale_mode {
                                self.baby_facing_right = dir > 0.0;
                            }
                        }
                        phase_timer -= dt;
                        if phase_timer <= 0.0 {
                            if sub_pose == RoamSubPose::Walk {
                                let r = self.next_rand_01();
                                sub_pose = if r < 0.45 {
                                    RoamSubPose::PeerDown
                                } else if r < 0.75 {
                                    RoamSubPose::CombHair
                                } else {
                                    RoamSubPose::EatRice
                                };
                                phase_timer = 3.2 + self.next_rand_01() * 2.8;
                            } else {
                                sub_pose = RoamSubPose::Walk;
                                if self.next_rand_01() < 0.5 {
                                    dir = -dir;
                                }
                                phase_timer = 3.5 + self.next_rand_01() * 3.5;
                            }
                        }
                        self.roam_state = RoamState::PerchStroll {
                            x,
                            y,
                            dir,
                            walk_dist_px,
                            phase_timer,
                            sub_pose,
                        };
                    } else {
                        self.start_roam_dash_back(x, y);
                    }
                }
            }
            RoamState::DashingBack {
                start_x,
                start_y,
                mut progress,
            } => {
                progress += dt / 0.18;
                if progress >= 1.0 {
                    self.roam_state = RoamState::Attached;
                    self.squash_spring.impulse(-2.0);
                } else {
                    self.roam_state = RoamState::DashingBack {
                        start_x,
                        start_y,
                        progress,
                    };
                }
            }
        }

        if moved > 1.5
            || left_pressed
            || right_pressed
            || scrolled
            || input.left_down
            || input.keystrokes > 0
        {
            if was_sleeping && !self.is_detached_roaming() {
                self.startled_timer = 0.30;
                self.squash_spring.impulse(-2.8);
                self.wand_spring.impulse(-120.0);
                self.trigger_bowl(0.65, 5.5);
            }
            self.idle_time = 0.0;
            self.active_work_secs += dt;
            if self.active_work_secs >= 50.0 * 60.0 {
                self.active_work_secs = 0.0;
                let bx = self.bowl_top_offset[0];
                let by = self.bowl_top_offset[1];
                self.push_particle(Particle {
                    kind: ParticleKind::MeritText(SPRITE_WATER),
                    x: bx,
                    y: by - 14.0,
                    vx: 0.0,
                    vy: -24.0,
                    age: 0.0,
                    max_age: 1.55,
                    size: 1.0,
                    rgba: [255, 255, 255, 255],
                });
            }
        } else {
            self.idle_time += dt;
            if self.idle_time > 180.0 {
                self.active_work_secs = 0.0;
            }
            if self.is_late_night && self.idle_time > 5.0 {
                self.late_night_remind_timer -= dt;
                if self.late_night_remind_timer <= 0.0 {
                    self.late_night_remind_timer = 90.0;
                    let bx = self.bowl_top_offset[0];
                    let by = self.bowl_top_offset[1];
                    self.push_particle(Particle {
                        kind: ParticleKind::MeritText(SPRITE_NIGHT),
                        x: bx,
                        y: by - 12.0,
                        vx: 0.0,
                        vy: -22.0,
                        age: 0.0,
                        max_age: 1.50,
                        size: 1.0,
                        rgba: [255, 255, 255, 255],
                    });
                }
            }
        }

        if self.startled_timer > 0.0 {
            self.startled_timer = (self.startled_timer - dt).max(0.0);
        }
        if self.bonk_shock_timer > 0.0 {
            self.bonk_shock_timer = (self.bonk_shock_timer - dt).max(0.0);
        }
        if self.refuse_cooldown > 0.0 {
            self.refuse_cooldown = (self.refuse_cooldown - dt).max(0.0);
        }
        if self.tease_timer > 0.0 {
            self.tease_timer = (self.tease_timer - dt).max(0.0);
        }
        if self.screen_impact_flash > 0.0 {
            self.screen_impact_flash = (self.screen_impact_flash - dt * 4.5).max(0.0);
        }
        if self.shutter_flash > 0.0 {
            self.shutter_flash = (self.shutter_flash - dt * 3.6).max(0.0);
        }

        // Advance rage / stomp / throw-bowl / 3s silence timeline
        match self.rage_phase {
            RagePhase::Calm => {
                if self.bonk_rage_count > 0 {
                    self.rage_decay_timer = (self.rage_decay_timer - dt).max(0.0);
                    if self.rage_decay_timer == 0.0 {
                        self.bonk_rage_count = 0;
                    }
                }
            }
            RagePhase::PuffedAngry => {
                self.rage_decay_timer = (self.rage_decay_timer - dt).max(0.0);
                if self.rage_decay_timer == 0.0 {
                    self.bonk_rage_count = 0;
                    self.rage_phase = RagePhase::Calm;
                } else {
                    self.anger_puff_accum += dt;
                    if self.anger_puff_accum >= 0.85 {
                        self.anger_puff_accum = 0.0;
                        let bx = self.bowl_top_offset[0] + 21.0;
                        let by = self.bowl_top_offset[1] + 18.0;
                        self.push_particle(Particle {
                            kind: ParticleKind::AngerMark,
                            x: bx,
                            y: by,
                            vx: 4.0,
                            vy: -10.0,
                            age: 0.0,
                            max_age: 0.65,
                            size: 7.5,
                            rgba: [255, 80, 90, 235],
                        });
                    }
                }
            }
            RagePhase::Stomping => {
                self.rage_phase_timer += dt;
                let expected_step = ((self.rage_phase_timer + 0.12) / 0.17) as u32;
                if expected_step > self.stomp_steps_fired && self.stomp_steps_fired < 3 {
                    self.stomp_steps_fired += 1;
                    self.squash_spring.impulse(-3.2);
                    self.spawn_stomp_dust();
                }
                if self.rage_phase_timer >= STOMP_DURATION {
                    self.rage_phase = RagePhase::ThrowingBowl;
                    self.rage_phase_timer = 0.0;
                    self.crash_fired = false;
                }
            }
            RagePhase::ThrowingBowl => {
                self.rage_phase_timer += dt;
                if !self.crash_fired && self.rage_phase_timer >= 0.42 {
                    self.crash_fired = true;
                    self.screen_impact_flash = 1.0;
                    self.spawn_screen_crash_sparks();
                }
                if self.rage_phase_timer >= THROW_DURATION {
                    self.rage_phase = RagePhase::Silenced;
                    self.rage_phase_timer = 0.0;
                    self.bowl_hold_timer = 0.0;
                    self.bowl_opacity = 0.0;
                    self.bowl_drop_spring.value = 0.0;
                    self.spoon_hold_timer = 0.0;
                    self.spoon_opacity = 0.0;
                }
            }
            RagePhase::Silenced => {
                self.rage_phase_timer += dt;
                if self.rage_phase_timer >= SILENCE_DURATION {
                    self.rage_phase = RagePhase::Calm;
                    self.rage_phase_timer = 0.0;
                    self.bonk_rage_count = 0;
                    self.rage_decay_timer = 0.0;
                }
            }
        }

        if left_pressed {
            self.left_hold_time = 0.0;
            self.drag_distance = 0.0;
            self.squash_spring.impulse(-2.2);
            self.wand_spring.impulse(140.0);
            if self.combo_timer > 0.0 {
                self.combo_count = (self.combo_count + 1).min(99);
            } else {
                self.combo_count = 1;
            }
            self.combo_timer = 0.55;
            self.click_pulse = 1.0;

            if self.server_busy_timer > 0.0 {
                // Bonk her steel bowl to physically reboot from "服务器繁忙"!
                self.reboot_from_server_busy();
            } else if self.baby_whale_mode {
                self.set_baby_whale(false);
            } else if self.muyu_mode {
                if let Some((bx0, by0)) = self.last_bonk_pos {
                    let bdx = (input.cursor_x - bx0) as f32 * inv_dpi;
                    let bdy = (input.cursor_y - by0) as f32 * inv_dpi;
                    if (bdx * bdx + bdy * bdy).sqrt() > 14.0
                        && matches!(self.rage_phase, RagePhase::Calm | RagePhase::PuffedAngry)
                    {
                        self.bonk_rage_count = 0;
                        self.rage_phase = RagePhase::Calm;
                    }
                }
                self.last_bonk_pos = Some((input.cursor_x, input.cursor_y));
                self.trigger_muyu_bonk();
            } else if self.combo_count >= 3 {
                self.trigger_bowl(0.60, 5.2);
            }
            self.spawn_click_burst(false);
        } else if input.left_down {
            self.left_hold_time += dt;
            self.drag_distance += moved;
        } else if left_released {
            self.squash_spring.impulse(1.8);
            self.wand_spring.impulse(-90.0);
        }

        if right_pressed {
            self.right_click_pulse = 1.0;
            self.squash_spring.impulse(-1.6);
            self.wand_spring.impulse(-170.0);
            if self.server_busy_timer > 0.0 {
                self.reboot_from_server_busy();
            } else if self.baby_whale_mode {
                self.set_baby_whale(false);
            } else if self.muyu_mode {
                if let Some((bx0, by0)) = self.last_bonk_pos {
                    let bdx = (input.cursor_x - bx0) as f32 * inv_dpi;
                    let bdy = (input.cursor_y - by0) as f32 * inv_dpi;
                    if (bdx * bdx + bdy * bdy).sqrt() > 14.0
                        && matches!(self.rage_phase, RagePhase::Calm | RagePhase::PuffedAngry)
                    {
                        self.bonk_rage_count = 0;
                        self.rage_phase = RagePhase::Calm;
                    }
                }
                self.last_bonk_pos = Some((input.cursor_x, input.cursor_y));
                self.trigger_muyu_bonk();
            } else {
                self.trigger_bowl(0.70, 5.0);
            }
            self.spawn_click_burst(true);
        }

        if scrolled {
            self.scroll_pulse = input.scroll_delta.signum() * 1.0;
            self.wand_spring.impulse(input.scroll_delta * 85.0);
            for _ in 0..3 {
                let jitter_x = (self.next_rand_01() - 0.5) * 14.0;
                let vy = -input.scroll_delta.signum() * (35.0 + self.next_rand_01() * 35.0);
                self.push_particle(Particle {
                    kind: ParticleKind::Spark,
                    x: jitter_x,
                    y: 0.0,
                    vx: jitter_x * 1.5,
                    vy,
                    age: 0.0,
                    max_age: 0.34,
                    size: 2.3,
                    rgba: [165, 215, 255, 220],
                });
            }
        }

        self.was_left_down = input.left_down;
        self.was_right_down = input.right_down;
        self.was_middle_down = input.middle_down;

        self.click_pulse = (self.click_pulse - dt * 4.5).max(0.0);
        self.right_click_pulse = (self.right_click_pulse - dt * 4.0).max(0.0);
        if self.scroll_pulse.abs() > 0.0 {
            let s = self.scroll_pulse.signum();
            let mag = (self.scroll_pulse.abs() - dt * 3.5).max(0.0);
            self.scroll_pulse = s * mag;
        }
        if self.combo_timer > 0.0 {
            self.combo_timer = (self.combo_timer - dt).max(0.0);
            if self.combo_timer == 0.0 {
                self.combo_count = 0;
            }
        }

        let yawn_threshold = if self.is_late_night { 4.2 } else { 11.5 };
        let sleep_threshold = if self.is_late_night { 6.5 } else { 15.0 };
        let flat_sleep_threshold = if self.is_late_night { 14.0 } else { 30.0 };
        self.behavior = if self.startled_timer > 0.0 {
            BehaviorState::Startled
        } else if input.left_down && (self.drag_distance > 5.0 || self.left_hold_time > 0.16) {
            BehaviorState::Drag
        } else if self.click_pulse > 0.15 {
            BehaviorState::LeftClick
        } else if self.right_click_pulse > 0.15 {
            BehaviorState::RightClick
        } else if self.scroll_pulse.abs() > 0.15 {
            BehaviorState::Scroll
        } else if self.speed > 950.0 {
            BehaviorState::Dash
        } else if self.speed > 55.0 {
            BehaviorState::Move
        } else if self.is_detached_roaming() {
            BehaviorState::Move
        } else if self.idle_time > flat_sleep_threshold {
            BehaviorState::FlatSleep
        } else if self.idle_time > sleep_threshold {
            BehaviorState::Sleep
        } else if self.idle_time > yawn_threshold {
            BehaviorState::Yawn
        } else if self.idle_time > 4.0 {
            BehaviorState::Fidget
        } else {
            BehaviorState::Idle
        };

        if !matches!(
            self.rage_phase,
            RagePhase::ThrowingBowl | RagePhase::Silenced
        ) {
            if self.behavior == BehaviorState::Drag || self.os_cursor == OsCursorKind::No {
                self.trigger_bowl(0.25, 5.0);
            } else if self.behavior == BehaviorState::Dash {
                self.trigger_bowl(0.45, 4.8);
            }
        }

        if self.bowl_hold_timer > 0.0 {
            self.bowl_hold_timer = (self.bowl_hold_timer - dt).max(0.0);
        }
        let bowl_target = if self.rage_phase == RagePhase::Silenced {
            0.0
        } else if self.force_bowl_preview
            || self.bowl_hold_timer > 0.0
            || matches!(
                self.rage_phase,
                RagePhase::Stomping | RagePhase::ThrowingBowl
            )
        {
            1.0
        } else {
            0.0
        };
        self.bowl_drop_spring.step(bowl_target, 340.0, 17.0, dt);
        self.bowl_hit_spring.step(0.0, 420.0, 18.0, dt);
        let target_opacity = if bowl_target > 0.5 { 1.0 } else { 0.0 };
        let op_speed = if target_opacity > self.bowl_opacity {
            22.0
        } else {
            7.5
        };
        self.bowl_opacity += (target_opacity - self.bowl_opacity) * (1.0 - (-op_speed * dt).exp());

        if self.spoon_hold_timer > 0.0 {
            self.spoon_hold_timer = (self.spoon_hold_timer - dt).max(0.0);
        }
        let spoon_rest = if self.force_spoon_preview { -18.0 } else { 24.0 };
        self.spoon_swing_spring.step(spoon_rest, 360.0, 18.0, dt);
        let spoon_allowed = !matches!(
            self.rage_phase,
            RagePhase::Stomping | RagePhase::ThrowingBowl | RagePhase::Silenced
        );
        let target_spoon_op =
            if self.force_spoon_preview || (spoon_allowed && self.spoon_hold_timer > 0.0) {
                1.0
            } else {
                0.0
            };
        let sp_speed = if target_spoon_op > self.spoon_opacity {
            26.0
        } else {
            9.0
        };
        self.spoon_opacity +=
            (target_spoon_op - self.spoon_opacity) * (1.0 - (-sp_speed * dt).exp());

        if matches!(
            self.behavior,
            BehaviorState::Sleep | BehaviorState::FlatSleep
        ) {
            self.blink_remaining = 0.2;
        } else if self.blink_remaining > 0.0 {
            self.blink_remaining = (self.blink_remaining - dt).max(0.0);
        } else {
            self.blink_countdown -= dt;
            if self.blink_countdown <= 0.0 {
                self.blink_remaining = 0.125;
                self.blink_countdown = 2.4 + self.next_rand_01() * 3.2;
            }
        }

        let target_roam_flip = match self.roam_state {
            RoamState::PerchStroll { dir, .. } => {
                if dir > 0.0 {
                    -1.0
                } else {
                    1.0
                }
            }
            _ => 1.0,
        };
        self.roam_flip_spring.step(target_roam_flip, 280.0, 22.0, dt);

        let roam_walk_tilt = match self.roam_state {
            RoamState::PerchStroll {
                walk_dist_px,
                sub_pose: RoamSubPose::Walk,
                ..
            } if !self.has_side_walk_frames => {
                let u = (walk_dist_px / WALK_STRIDE_PX).fract();
                let step_sign = if ((walk_dist_px / WALK_STRIDE_PX) as usize) % 2 == 0 {
                    1.0
                } else {
                    -1.0
                };
                step_sign * (u * std::f32::consts::PI).sin() * 2.4
            }
            _ => 0.0,
        };

        let target_tilt = if self.dizzy_timer > 0.0 {
            (self.time * 15.0).sin() * 12.5
        } else if self.server_busy_timer > 0.0 {
            (self.time * 42.0).sin() * 3.5
        } else {
            match self.rage_phase {
                RagePhase::Stomping => (self.rage_phase_timer * 38.0).sin() * 14.0,
                RagePhase::Silenced => -7.0,
                _ => {
                    if self.is_detached_roaming() {
                        roam_walk_tilt
                    } else {
                        match self.behavior {
                            BehaviorState::Drag => -8.0 + (self.vx * 0.008).clamp(-8.0, 8.0),
                            BehaviorState::Dash => (self.vx * 0.015).clamp(-19.0, 19.0),
                            BehaviorState::Move => (self.vx * 0.012).clamp(-12.0, 12.0),
                            BehaviorState::Fidget => (self.time * 1.5).sin() * 5.0,
                            BehaviorState::Sleep => 5.5 + (self.time * 0.9).sin() * 1.5,
                            _ => 0.0,
                        }
                    }
                }
            }
        };
        self.tilt_spring.step(target_tilt, 200.0, 14.0, dt);

        let target_squash = if input.left_down { 0.93 } else { 1.0 };
        self.squash_spring.step(target_squash, 320.0, 18.0, dt);

        let target_wand = match self.behavior {
            BehaviorState::LeftClick => 14.0,
            BehaviorState::RightClick => -18.0,
            BehaviorState::Drag => -8.0 + (self.time * 16.0).sin() * 3.0,
            BehaviorState::Scroll => self.scroll_pulse * 16.0,
            BehaviorState::Fidget => (self.time * 3.2).sin() * 10.0,
            BehaviorState::Sleep => 12.0,
            _ => {
                if self.os_cursor == OsCursorKind::Hand {
                    -6.0 + (self.time * 6.0).sin() * 2.5
                } else {
                    0.0
                }
            }
        };
        self.wand_spring.step(target_wand, 260.0, 16.0, dt);

        for (idx, spec) in layers.iter().enumerate() {
            if idx >= self.layer_rot_springs.len() {
                break;
            }
            let inertia_x = (-self.vx * 0.012 * spec.motion_scale).clamp(-24.0, 24.0);
            let inertia_y = (-self.vy * 0.004 * spec.motion_scale).clamp(-7.0, 7.0);
            let ambient = match spec.role {
                LayerRole::Tail => {
                    let freq = if matches!(
                        self.rage_phase,
                        RagePhase::PuffedAngry | RagePhase::Stomping
                    ) {
                        15.0
                    } else if self.behavior == BehaviorState::Dash || self.click_pulse > 0.1 {
                        10.5
                    } else if self.behavior == BehaviorState::Sleep {
                        1.4
                    } else {
                        4.2
                    };
                    let amp = if matches!(
                        self.rage_phase,
                        RagePhase::PuffedAngry | RagePhase::Stomping
                    ) {
                        13.0
                    } else if self.behavior == BehaviorState::Dash {
                        11.0
                    } else {
                        5.5
                    };
                    (self.time * freq).sin() * amp
                }
                LayerRole::BackHair | LayerRole::Cloak => (self.time * 2.7).sin() * 2.8,
                LayerRole::Hat => (self.time * 2.1 + 0.8).sin() * 1.8,
                LayerRole::Head => (self.time * 1.8 + 0.4).sin() * 1.2,
                _ => 0.0,
            };
            self.layer_rot_springs[idx].step(
                inertia_x + ambient,
                spec.spring_stiffness.max(40.0),
                spec.spring_damping.max(4.0),
                dt,
            );
            self.layer_y_springs[idx].step(
                inertia_y,
                spec.spring_stiffness.max(40.0),
                spec.spring_damping.max(4.0),
                dt,
            );
        }

        if self.speed > 180.0 || matches!(self.roam_state, RoamState::DashingBack { .. }) {
            self.trail_accum += moved.max(12.0);
            let threshold = if self.behavior == BehaviorState::Dash
                || matches!(self.roam_state, RoamState::DashingBack { .. })
            {
                14.0
            } else {
                32.0
            };
            if self.trail_accum >= threshold {
                self.trail_accum = 0.0;
                let col = if self.behavior == BehaviorState::Dash {
                    [255, 232, 130, 220]
                } else {
                    [155, 225, 255, 190]
                };
                let px = (self.next_rand_01() - 0.5) * 6.0;
                let py = (self.next_rand_01() - 0.5) * 6.0;
                let pvx = -self.vx * 0.03 + (self.next_rand_01() - 0.5) * 16.0;
                let pvy = -self.vy * 0.03 + (self.next_rand_01() - 0.5) * 16.0;
                let p = Particle {
                    kind: ParticleKind::Spark,
                    x: px,
                    y: py,
                    vx: pvx,
                    vy: pvy,
                    age: 0.0,
                    max_age: 0.28 + self.next_rand_01() * 0.14,
                    size: 1.8 + self.next_rand_01() * 1.8,
                    rgba: col,
                };
                self.push_particle(p);
            }
        }

        if matches!(
            self.behavior,
            BehaviorState::Sleep | BehaviorState::FlatSleep
        ) && self.rage_phase == RagePhase::Calm
            && !self.is_detached_roaming()
        {
            self.sleep_z_accum += dt;
            if self.sleep_z_accum >= 1.15 {
                self.sleep_z_accum = 0.0;
                let px = 44.0 + (self.next_rand_01() - 0.5) * 10.0;
                let py = if self.behavior == BehaviorState::FlatSleep {
                    34.0
                } else {
                    12.0
                };
                let p = Particle {
                    kind: ParticleKind::SleepZ,
                    x: px,
                    y: py,
                    vx: 6.0 + self.next_rand_01() * 5.0,
                    vy: -18.0 - self.next_rand_01() * 8.0,
                    age: 0.0,
                    max_age: 1.6,
                    size: 7.5,
                    rgba: [190, 225, 255, 220],
                };
                self.push_particle(p);
            }
        } else {
            self.sleep_z_accum = 0.8;
        }

        for p in &mut self.particles {
            p.age += dt;
            if matches!(p.kind, ParticleKind::TearDrop) {
                p.vy += 195.0 * dt;
            } else if matches!(p.kind, ParticleKind::RiceGrain) {
                p.vy += 145.0 * dt;
            } else if matches!(p.kind, ParticleKind::WaterBubble) {
                p.vx += ((p.age * 7.5 + p.size).sin()) * 22.0 * dt;
            }
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            if !matches!(
                p.kind,
                ParticleKind::MeritText(_)
                    | ParticleKind::BowlWave
                    | ParticleKind::AngerMark
                    | ParticleKind::TearDrop
                    | ParticleKind::RiceGrain
                    | ParticleKind::WaterBubble
            ) {
                p.vx *= 1.0 - (dt * 2.5).min(0.4);
                p.vy *= 1.0 - (dt * 2.5).min(0.4);
            } else if matches!(p.kind, ParticleKind::MeritText(_)) {
                p.vy *= 1.0 - (dt * 1.2).min(0.2);
            }
        }
        self.particles.retain(|p| p.age < p.max_age);
    }

    fn start_roam_dash_back(&mut self, from_x: f32, from_y: f32) {
        self.startled_timer = 0.28;
        self.squash_spring.impulse(-2.6);
        self.roam_state = RoamState::DashingBack {
            start_x: from_x,
            start_y: from_y,
            progress: 0.0,
        };
        let bx = self.bowl_top_offset[0];
        let by = self.bowl_top_offset[1];
        self.push_particle(Particle {
            kind: ParticleKind::MeritText(SPRITE_ROAM_BACK),
            x: bx,
            y: by - 14.0,
            vx: 0.0,
            vy: -32.0,
            age: 0.0,
            max_age: 0.80,
            size: 1.0,
            rgba: [255, 255, 255, 255],
        });
    }

    pub fn preferred_head_variants(&self) -> &'static [&'static str] {
        if self.dizzy_timer > 0.0 {
            return &["bonk", "panic", "cast"];
        }
        if self.server_busy_timer > 0.0 {
            return &["loading", "panic", "cast"];
        }
        if self.muyu_mode && self.bonk_shock_timer > 0.0 && self.rage_phase != RagePhase::Silenced {
            return &["bonk", "panic", "cast"];
        }

        match self.rage_phase {
            RagePhase::PuffedAngry | RagePhase::Stomping | RagePhase::ThrowingBowl => {
                return &["angry", "smug", "panic"];
            }
            RagePhase::Silenced => {
                return &["angry", "smug"];
            }
            RagePhase::Calm => {}
        }

        if self.typing_active_timer > 0.0 {
            if self.blink_remaining > 0.0 {
                return &["blink"];
            }
            return &["idle", "loading"];
        }
        match self.schedule_alert {
            ScheduleAlert::LunchCountdown(_) | ScheduleAlert::OffWorkCountdown(_) => {
                return &["loading", "idle"];
            }
            ScheduleAlert::LunchReady | ScheduleAlert::PunchOutNow => {
                return &["laugh", "loading"];
            }
            ScheduleAlert::None => {}
        }
        if matches!(
            self.behavior,
            BehaviorState::Sleep | BehaviorState::FlatSleep
        ) {
            &["blink", "sleep"]
        } else if self.behavior == BehaviorState::Drag
            || self.behavior == BehaviorState::Startled
            || self.os_cursor == OsCursorKind::No
        {
            &["panic", "cast"]
        } else if self.behavior == BehaviorState::Dash
            || self.combo_count >= 3
            || self.os_cursor == OsCursorKind::Hand
        {
            &["laugh", "happy"]
        } else if self.behavior == BehaviorState::LeftClick
            || self.behavior == BehaviorState::Scroll
            || self.os_cursor == OsCursorKind::Wait
        {
            &["loading", "cast"]
        } else if self.behavior == BehaviorState::Fidget || self.behavior == BehaviorState::RightClick
        {
            &["smug", "idle"]
        } else if self.blink_remaining > 0.0 {
            &["blink"]
        } else {
            &["idle"]
        }
    }

    pub fn preferred_body_variants(&self) -> &'static [&'static str] {
        if self.rage_phase == RagePhase::Stomping
            || (self.rage_phase == RagePhase::ThrowingBowl && self.rage_phase_timer < 0.22)
        {
            &["hold_bowl"]
        } else if matches!(
            self.roam_state,
            RoamState::PerchStroll {
                sub_pose: RoamSubPose::EatRice,
                ..
            }
        ) {
            &["eat"]
        } else if matches!(
            self.behavior,
            BehaviorState::Sleep | BehaviorState::FlatSleep
        ) && !self.is_detached_roaming()
        {
            &["sleep"]
        } else if matches!(
            self.schedule_alert,
            ScheduleAlert::LunchCountdown(_) | ScheduleAlert::LunchReady
        ) || self.typing_active_timer > 0.0
            || (self.behavior == BehaviorState::Fidget && ((self.time as u32) / 5) % 2 == 1)
        {
            &["eat"]
        } else {
            &[]
        }
    }

    /// Active top banner text + foreground color (Server Busy overload > Lunch/OffWork countdowns).
    pub fn active_banner(&self) -> Option<(String, [u8; 3])> {
        if self.server_busy_timer > 0.0 {
            return Some((
                "⚠ 服务器繁忙，请稍后再试".to_string(),
                [255, 198, 102],
            ));
        }
        match self.schedule_alert {
            ScheduleAlert::LunchCountdown(s) => {
                Some((format!("开饭倒计时 {:02}s", s), [255, 224, 110]))
            }
            ScheduleAlert::LunchReady => Some(("开饭啦！！".to_string(), [255, 200, 75])),
            ScheduleAlert::OffWorkCountdown(s) => {
                Some((format!("下班倒计时 {:02}s", s), [135, 240, 255]))
            }
            ScheduleAlert::PunchOutNow => Some((
                format!("打卡！今日含鱼量 {}%", self.daily_fish_pct),
                [120, 255, 165],
            )),
            ScheduleAlert::None => None,
        }
    }

    pub fn active_peek_spec(&self) -> Option<(&'static str, bool)> {
        if self.baby_whale_mode {
            return Some(("baby_whale", self.baby_facing_right));
        }
        if self.rage_phase == RagePhase::Silenced {
            if self.tease_timer > 0.0 {
                return Some(("tease_tongue", false));
            }
            return Some(("sulk_back", false));
        }
        if let RoamState::PerchStroll {
            dir,
            walk_dist_px,
            sub_pose,
            ..
        } = self.roam_state
        {
            match sub_pose {
                RoamSubPose::Walk if self.has_side_walk_frames => {
                    let step_idx = (walk_dist_px / WALK_STRIDE_PX) as usize;
                    let key = if self.has_side_walk_4 {
                        match step_idx % 4 {
                            0 => "walk_1",
                            1 => "walk_2",
                            2 => "walk_3",
                            _ => "walk_4",
                        }
                    } else if self.has_side_walk_3 {
                        match step_idx % 4 {
                            0 => "walk_1",
                            1 | 3 => "walk_3",
                            _ => "walk_2",
                        }
                    } else if step_idx % 2 == 0 {
                        "walk_1"
                    } else {
                        "walk_2"
                    };
                    return Some((key, dir > 0.0));
                }
                RoamSubPose::PeerDown => return Some(("down", false)),
                RoamSubPose::CombHair => return Some(("idle_comb", dir > 0.0)),
                _ => {}
            }
        }
        if self.is_detached_roaming() || self.server_busy_timer > 0.0 || self.dizzy_timer > 0.0 {
            return None;
        }
        if self.rage_phase == RagePhase::Calm && self.os_cursor == OsCursorKind::No {
            return Some(("tease_tongue", false));
        }
        if self.behavior == BehaviorState::FlatSleep && self.rage_phase == RagePhase::Calm {
            return Some(("sleep_flat", false));
        }
        if self.behavior == BehaviorState::Yawn
            && self.rage_phase == RagePhase::Calm
            && self.typing_active_timer <= 0.0
            && self.schedule_alert == ScheduleAlert::None
        {
            return Some(("idle_yawn", false));
        }
        if self.behavior == BehaviorState::Fidget
            && self.idle_time >= 5.5
            && self.rage_phase == RagePhase::Calm
            && self.typing_active_timer <= 0.0
            && self.schedule_alert == ScheduleAlert::None
        {
            return Some(("idle_comb", false));
        }
        match self.peek_pose {
            PeekPose::Down => Some(("down", false)),
            PeekPose::Up => Some(("up", false)),
            PeekPose::SideLeft => Some(("side", false)),
            PeekPose::SideRight => Some(("side", true)),
            PeekPose::None => None,
        }
    }

    pub fn peek_render_pose(&self) -> LayerPose {
        let zoom = self.find_zoom_spring.value.clamp(0.95, 1.55);
        let wx = self.wall_squash_x_spring.value.clamp(0.70, 1.30);
        let wy = self.wall_squash_y_spring.value.clamp(0.70, 1.30);

        if self.baby_whale_mode {
            let swim_speed = if matches!(
                self.roam_state,
                RoamState::PerchStroll {
                    sub_pose: RoamSubPose::Walk,
                    ..
                }
            ) {
                0.55
            } else {
                (self.speed / 420.0).clamp(0.0, 1.0)
            };
            let hop_freq = 4.2 + swim_speed * 6.5;
            let hop_phase = (self.time * hop_freq).sin().abs();
            let hop_y = -hop_phase * (5.5 + swim_speed * 8.0);
            let sq_y = (self.squash_spring.value * (0.93 + hop_phase * 0.14)).clamp(0.82, 1.18);
            let sq_x = (2.0 - sq_y).clamp(0.84, 1.18);
            let tilt = (self.vx * 0.015).clamp(-16.0, 16.0) + (self.time * 3.0).sin() * 2.5;
            return LayerPose {
                dx: 0.0,
                dy: 6.0 + hop_y,
                angle_deg: tilt,
                scale_x: sq_x * 0.88 * zoom * wx,
                scale_y: sq_y * 0.88 * zoom * wy,
                opacity: 1.0,
            };
        }
        if self.rage_phase == RagePhase::Silenced {
            let sq_y = self.squash_spring.value.clamp(0.86, 1.14);
            let sq_x = (2.0 - sq_y).clamp(0.86, 1.14);
            if self.tease_timer > 0.0 {
                let wobble = (self.time * 24.0).sin() * 5.5;
                return LayerPose {
                    dx: 0.0,
                    dy: -3.0 + (self.time * 12.0).sin() * 1.8,
                    angle_deg: wobble,
                    scale_x: sq_x * 1.03 * zoom * wx,
                    scale_y: sq_y * 1.03 * zoom * wy,
                    opacity: 1.0,
                };
            }
            return LayerPose {
                dx: 0.0,
                dy: (self.time * 2.4).sin() * 1.5,
                angle_deg: -4.5 + (self.time * 2.0).sin() * 1.8,
                scale_x: sq_x * zoom * wx,
                scale_y: sq_y * zoom * wy,
                opacity: 1.0,
            };
        }
        if matches!(
            self.roam_state,
            RoamState::PerchStroll {
                sub_pose: RoamSubPose::CombHair,
                ..
            }
        ) || (self.behavior == BehaviorState::Fidget
            && self.idle_time >= 5.5
            && !self.is_detached_roaming())
        {
            let stroke = (self.time * 5.2).sin();
            return LayerPose {
                dx: stroke * 1.2,
                dy: stroke.abs() * 1.6,
                angle_deg: stroke * 3.0,
                scale_x: zoom * wx,
                scale_y: zoom * wy,
                opacity: 1.0,
            };
        }
        if self.behavior == BehaviorState::FlatSleep && !self.is_detached_roaming() {
            let b = (self.time * 1.45).sin();
            return LayerPose {
                dx: 0.0,
                dy: 2.0 + b * 0.8,
                angle_deg: 0.0,
                scale_x: (1.0 + b * 0.028) * zoom * wx,
                scale_y: (1.0 - b * 0.032) * zoom * wy,
                opacity: 1.0,
            };
        }
        if self.behavior == BehaviorState::Yawn && !self.is_detached_roaming() {
            let stretch = ((self.time * 1.6).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            return LayerPose {
                dx: 0.0,
                dy: -stretch * 2.5,
                angle_deg: (self.time * 1.2).sin() * 2.5,
                scale_x: (1.0 - stretch * 0.025) * zoom * wx,
                scale_y: (1.0 + stretch * 0.055) * zoom * wy,
                opacity: 1.0,
            };
        }
        if let RoamState::PerchStroll {
            walk_dist_px,
            sub_pose: RoamSubPose::Walk,
            ..
        } = self.roam_state
        {
            if self.has_side_walk_frames {
                if self.has_side_walk_4 {
                    // 4-frame dedicated walk sheet already bakes true passing-pose rise & planted sole baseline
                    return LayerPose {
                        dx: 0.0,
                        dy: 0.0,
                        angle_deg: 0.0,
                        scale_x: zoom * wx,
                        scale_y: zoom * wy,
                        opacity: 1.0,
                    };
                }
                let u = (walk_dist_px / WALK_STRIDE_PX).fract();
                let step_lift = -(u * std::f32::consts::PI).sin() * 2.0;
                let step_lean = (u * std::f32::consts::PI).sin() * 1.2;
                return LayerPose {
                    dx: 0.0,
                    dy: step_lift,
                    angle_deg: step_lean,
                    scale_x: zoom * wx,
                    scale_y: zoom * wy,
                    opacity: 1.0,
                };
            }
        }
        if matches!(
            self.roam_state,
            RoamState::PerchStroll {
                sub_pose: RoamSubPose::PeerDown,
                ..
            }
        ) {
            let breath_y = (self.time * 2.4).sin() * 1.6;
            return LayerPose {
                dx: 0.0,
                dy: 18.0 + breath_y,
                angle_deg: 0.0,
                scale_x: zoom * wx,
                scale_y: zoom * wy,
                opacity: 1.0,
            };
        }
        let breath_y = (self.time * 2.8).sin() * 2.2;
        let sq_y = self.squash_spring.value.clamp(0.88, 1.12);
        let sq_x = (2.0 - sq_y).clamp(0.88, 1.12);
        let beat = self.typing_beat_spring.value * 0.08;
        LayerPose {
            dx: 0.0,
            dy: breath_y,
            angle_deg: beat,
            scale_x: sq_x * zoom * wx,
            scale_y: sq_y * zoom * wy,
            opacity: 1.0,
        }
    }

    /// Whether this layer renders directly in world/screen space bypassing the character root hierarchy
    /// (currently ONLY the hurled 4.37x steel bowl after it leaves her hands during `ThrowingBowl`).
    pub fn is_world_space_bowl_throw(&self, role: LayerRole) -> bool {
        role == LayerRole::Bowl && self.rage_phase == RagePhase::ThrowingBowl
    }

    /// Compute the unified character root transform (feet pivot) and shared neck-joint nod angle
    /// without any heap allocation.
    pub fn compute_root_pose_iter<'a>(
        &self,
        layers: impl IntoIterator<Item = &'a LayerSpec>,
    ) -> RootPose {
        let mut pivot_norm = [0.503f32, 0.851f32];
        let mut neck_pivot_norm = [0.505f32, 0.510f32];
        let mut head_idx: Option<usize> = None;

        for (i, spec) in layers.into_iter().enumerate() {
            match spec.role {
                LayerRole::Body => pivot_norm = spec.pivot,
                LayerRole::Head => {
                    neck_pivot_norm = spec.pivot;
                    head_idx = Some(i);
                }
                _ => {}
            }
        }

        let breath_rate = if self.behavior == BehaviorState::Sleep {
            1.3
        } else {
            2.6
        };
        let breath_amp = if self.behavior == BehaviorState::Sleep {
            1.5
        } else {
            2.4
        };
        let breath_y = (self.time * breath_rate).sin() * breath_amp;

        let roam_bob = match self.roam_state {
            RoamState::PerchStroll {
                walk_dist_px,
                sub_pose: RoamSubPose::Walk,
                ..
            } => {
                let u = (walk_dist_px / WALK_STRIDE_PX).fract();
                -(u * std::f32::consts::PI).sin() * 3.2
            }
            _ => 0.0,
        };

        let startled_hop = if self.startled_timer > 0.0 {
            -((self.startled_timer / 0.30) * std::f32::consts::PI).sin() * 9.0
        } else {
            0.0
        };

        let stomp_hop = if self.rage_phase == RagePhase::Stomping {
            -((self.rage_phase_timer * 18.5).sin().abs()) * 11.0
        } else {
            0.0
        };

        let scroll_lift = -self.scroll_pulse * 5.0;

        let (ibeam_dx, ibeam_dy) =
            if self.os_cursor == OsCursorKind::IBeam && !self.is_detached_roaming() {
                (9.0, 6.0)
            } else {
                (0.0, 0.0)
            };

        let panic_shake = if self.behavior == BehaviorState::Drag
            || self.behavior == BehaviorState::Startled
            || self.rage_phase == RagePhase::Stomping
            || self.server_busy_timer > 0.0
            || (self.muyu_mode && self.bowl_hit_spring.value.abs() > 0.15)
        {
            (self.time * 52.0).sin() * 1.5
        } else {
            0.0
        };

        let puff_mul_x = if matches!(
            self.rage_phase,
            RagePhase::PuffedAngry | RagePhase::Stomping
        ) {
            1.08 + (self.time * 9.0).sin() * 0.025
        } else {
            1.0
        };
        let puff_mul_y = if matches!(
            self.rage_phase,
            RagePhase::PuffedAngry | RagePhase::Stomping
        ) {
            1.04 + (self.time * 9.0).cos() * 0.02
        } else {
            1.0
        };

        let zoom = self.find_zoom_spring.value.clamp(0.95, 1.55);
        let wx = self.wall_squash_x_spring.value.clamp(0.70, 1.30);
        let wy = self.wall_squash_y_spring.value.clamp(0.70, 1.30);
        let sq_y = (self.squash_spring.value * puff_mul_y).clamp(0.84, 1.20);
        let sq_x = ((2.0 - self.squash_spring.value) * puff_mul_x).clamp(0.86, 1.24);
        let baby_fallback_scale = if self.baby_whale_mode { 0.78 } else { 1.0 };

        let facing = if self.is_detached_roaming() {
            let v = self.roam_flip_spring.value.clamp(-1.0, 1.0);
            if v.abs() < 0.12 {
                if v >= 0.0 {
                    0.12
                } else {
                    -0.12
                }
            } else {
                v
            }
        } else {
            1.0
        };

        let head_sec_rot = head_idx
            .and_then(|i| self.layer_rot_springs.get(i))
            .map(|s| s.value)
            .unwrap_or(0.0);
        let sleep_nod = if self.behavior == BehaviorState::Sleep
            && self.rage_phase == RagePhase::Calm
            && !self.is_detached_roaming()
        {
            4.5
        } else {
            0.0
        };
        let head_nod_deg =
            (head_sec_rot * 0.16 + self.typing_beat_spring.value * 0.08 + sleep_nod)
                .clamp(-4.5, 6.0);

        RootPose {
            dx: ibeam_dx + panic_shake,
            dy: breath_y + roam_bob + startled_hop + stomp_hop + scroll_lift + ibeam_dy,
            angle_deg: self.tilt_spring.value,
            scale_x: facing * sq_x * baby_fallback_scale * zoom * wx,
            scale_y: sq_y * baby_fallback_scale * zoom * wy,
            pivot_norm,
            neck_pivot_norm,
            head_nod_deg,
        }
    }

    /// Compute strictly-local joint physics relative to this layer's parent bone (`RootPose` / `Neck`).
    /// Whole-body tilt, bounce, squash, zoom, and facing flip live in `compute_root_pose_iter` so
    /// Body, Head, BackHair, and Bowl can NEVER separate!
    pub fn compute_layer_pose(&self, idx: usize, spec: &LayerSpec) -> LayerPose {
        let sec_rot = self
            .layer_rot_springs
            .get(idx)
            .map(|s| s.value)
            .unwrap_or(0.0);

        let mut dx = 0.0f32;
        let mut dy = 0.0f32;
        let mut angle_deg = 0.0f32;
        let mut scale_x = 1.0f32;
        let mut scale_y = 1.0f32;
        let mut opacity = 1.0f32;

        match spec.role {
            LayerRole::Tail => {
                // Soft wag around tail base only; zero translation gap from lower back
                angle_deg = (sec_rot * 0.95).clamp(-15.0, 15.0);
            }
            LayerRole::BackHair | LayerRole::Cloak => {
                // Subtle tip sway around hair crown (already inherits RootPose + neck nod!)
                angle_deg = (sec_rot * 0.28).clamp(-4.0, 4.0);
            }
            LayerRole::Body => {
                // Solid torso: 100% driven by RootPose
            }
            LayerRole::Head => {
                // Zero offset from neck collar: driven strictly by RootPose + shared `head_nod_deg` around neck!
            }
            LayerRole::Hat => {
                angle_deg = (sec_rot * 0.35).clamp(-4.5, 4.5);
                if self.behavior == BehaviorState::Dash {
                    angle_deg -= 3.5;
                }
            }
            LayerRole::Bowl => {
                if self.rage_phase == RagePhase::ThrowingBowl {
                    // World-space 4-stage screen-slam throw (bypasses RootPose in renderer)
                    let t = self.rage_phase_timer;
                    if t < 0.14 {
                        let p = t / 0.14;
                        let ease = 1.0 - (1.0 - p) * (1.0 - p);
                        dx = -ease * 10.0;
                        dy = -ease * 22.0;
                        angle_deg = -ease * 24.0;
                        scale_x = 1.0 + ease * 0.12;
                        scale_y = 1.0 + ease * 0.12;
                        opacity = 1.0;
                    } else if t < 0.42 {
                        let p = (t - 0.14) / 0.28;
                        let persp = p.powf(2.2);
                        dx = -10.0 + p * 46.0;
                        dy = -22.0 + p * 74.0 - (p * std::f32::consts::PI).sin() * 24.0;
                        angle_deg = -24.0 + p * 384.0;
                        let z = 1.12 + persp * 3.25;
                        scale_x = z;
                        scale_y = z;
                        opacity = 1.0;
                    } else if t < 0.58 {
                        let p = (t - 0.42) / 0.16;
                        let shake_x = (t * 145.0).sin() * 8.5 * (1.0 - p * 0.6);
                        let shake_y = (t * 170.0).cos() * 6.5 * (1.0 - p * 0.6);
                        let impact_sq = (1.0 - p).powi(2);
                        dx = 36.0 + shake_x;
                        dy = 52.0 + shake_y;
                        angle_deg = 360.0 + (t * 110.0).sin() * 5.0 * (1.0 - p);
                        scale_x = 4.37 + impact_sq * 0.42;
                        scale_y = 4.37 - impact_sq * 0.38;
                        opacity = 1.0;
                    } else {
                        let p = ((t - 0.58) / (THROW_DURATION - 0.58)).clamp(0.0, 1.0);
                        dx = 36.0 + p * 6.0;
                        dy = 52.0 + p * p * 155.0;
                        angle_deg = 360.0 + p * 16.0;
                        scale_x = 4.37;
                        scale_y = 4.37;
                        opacity = if p < 0.45 {
                            1.0
                        } else {
                            (1.0 - (p - 0.45) / 0.55).clamp(0.0, 1.0)
                        };
                    }
                } else {
                    // Worn on head: inherits RootPose + neck nod so it stays 100% locked onto her skull!
                    let drop = self.bowl_drop_spring.value;
                    let hit = self.bowl_hit_spring.value.clamp(-0.6, 1.0);
                    dy = -(1.0 - drop) * 26.0 + hit * 4.0;
                    angle_deg = (1.0 - drop) * -6.0 + hit * 3.5;
                    scale_x = (1.0 + hit * 0.09).clamp(0.90, 1.15);
                    scale_y = (1.0 - hit * 0.10).clamp(0.86, 1.12);
                    opacity = if self.force_bowl_preview {
                        1.0
                    } else {
                        self.bowl_opacity.clamp(0.0, 1.0)
                    };
                }
            }
            LayerRole::Spoon => {
                // Inherits RootPose + neck nod so the rice paddle ALWAYS hits the exact bowl dome!
                angle_deg = self.spoon_swing_spring.value.clamp(-42.0, 42.0);
                opacity = if self.force_spoon_preview {
                    1.0
                } else {
                    self.spoon_opacity.clamp(0.0, 1.0)
                };
            }
            LayerRole::Wand => {
                angle_deg = self.wand_spring.value;
            }
            LayerRole::Extra => {
                angle_deg = (sec_rot * 0.35).clamp(-6.0, 6.0);
            }
        }

        LayerPose {
            dx,
            dy,
            angle_deg,
            scale_x,
            scale_y,
            opacity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idle_input(x: i32, y: i32) -> InputSnapshot {
        InputSnapshot {
            cursor_x: x,
            cursor_y: y,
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
        }
    }

    #[test]
    fn server_busy_triggers_and_bonk_reboots() {
        let mut st = MageEngineState::new(6);
        st.muyu_mode = true;
        st.trigger_server_busy();
        assert!(st.server_busy_timer > 3.0);
        assert_eq!(st.compliance_verdict().0, "× 不合格：服务器繁忙宕机");
        assert!(st.active_banner().unwrap().0.contains("服务器繁忙"));

        let mut click = idle_input(300, 300);
        click.left_down = true;
        st.update(&click, &[], 0.016);
        assert_eq!(st.server_busy_timer, 0.0, "敲铁盆应立即物理重启恢复");
    }

    #[test]
    fn window_roam_detaches_and_dashes_back_on_mouse_move() {
        let mut st = MageEngineState::new(6);
        st.set_environment(1.0, [0, 0, 1920, 1080], Some([200, 900, 120]));
        st.update(&idle_input(500, 500), &[], 0.016);
        st.trigger_roam_now(false);
        assert!(st.is_detached_roaming());
        assert_eq!(st.compliance_verdict().0, "× 不合格：擅离岗位溜达");

        for _ in 0..35 {
            st.update(&idle_input(500, 500), &[], 0.016);
        }
        assert!(matches!(st.roam_state, RoamState::PerchStroll { .. }));

        // Moving mouse wakes her up and dashes back to cursor
        st.update(&idle_input(540, 520), &[], 0.016);
        assert!(matches!(st.roam_state, RoamState::DashingBack { .. }));
        for _ in 0..20 {
            st.update(&idle_input(540, 520), &[], 0.016);
        }
        assert_eq!(st.roam_state, RoamState::Attached);
    }

    #[test]
    fn shake_triggers_dizziness_and_adaptive_fps_scales_down_on_idle() {
        let mut st = MageEngineState::new(6);
        st.set_environment(1.0, [0, 0, 1920, 1080], None);
        st.update(&idle_input(500, 500), &[], 0.016);
        // Stationary calm idle with 0 particles -> 24 FPS
        assert_eq!(st.recommended_fps(60), 24);

        // Rapid left-right cursor shaking -> dizzy + 60 FPS
        let xs = [500, 680, 420, 700, 410, 710, 400];
        for &x in &xs {
            st.update(&idle_input(x, 500), &[], 0.016);
        }
        assert!(st.dizzy_timer > 0.5, "快速左右晃鼠标应触发晕船状态");
        assert_eq!(st.recommended_fps(60), 60);
    }

    #[test]
    fn bonk_rage_resets_on_move_and_short_pause() {
        let mut st = MageEngineState::new(6);
        st.muyu_mode = true;
        // 3 rapid in-place clicks -> rage count = 3
        for _ in 0..3 {
            let mut down = idle_input(400, 400);
            down.left_down = true;
            st.update(&down, &[], 0.016);
            st.update(&idle_input(400, 400), &[], 0.016);
        }
        assert_eq!(st.bonk_rage_count, 3);

        // Moving mouse >14px resets bonk_rage_count immediately!
        st.update(&idle_input(440, 400), &[], 0.016);
        assert_eq!(st.bonk_rage_count, 0, "移动鼠标应立即清零连击红温计数");

        // Pause > 1.25s also resets bonk_rage_count
        let mut down = idle_input(440, 400);
        down.left_down = true;
        st.update(&down, &[], 0.016);
        assert_eq!(st.bonk_rage_count, 1);
        for _ in 0..30 {
            st.update(&idle_input(440, 400), &[], 0.05);
        }
        assert_eq!(st.bonk_rage_count, 0, "停顿超过 1.2s 应自动清零连击计数");
    }

    #[test]
    fn typing_stays_steady_no_popups_no_side_peek_no_server_busy_and_resets_idle() {
        let mut st = MageEngineState::new(6);
        st.idle_time = 40.0;
        let mut inp = idle_input(600, 300);
        inp.focus_pos = Some((200, 300)); // far to the left -> previously triggered SideLeft
        inp.keystrokes = 30; // heavy typing burst -> previously triggered ServerBusy & popups
        st.update(&inp, &[], 0.016);

        assert_eq!(st.idle_time, 0.0, "打字必须重置 idle_time，防止打字时跑去溜达");
        assert_eq!(st.peek_pose, PeekPose::None, "横向同排打字不应再触发侧边探头");
        assert_eq!(st.server_busy_timer, 0.0, "打字绝不能触发服务器繁忙");
        assert!(
            st.particles
                .iter()
                .all(|p| !matches!(p.kind, ParticleKind::MeritText(_))),
            "打字期间不应刷屏飘出文字粒子"
        );
    }

    #[test]
    fn server_busy_auto_enforces_five_minute_cooldown_and_side_walk_alternates() {
        let mut st = MageEngineState::new(6);
        st.trigger_server_busy();
        assert!(
            st.server_busy_cooldown >= 299.0,
            "服务器繁忙自动触发冷却必须至少 300 秒 (5 分钟)"
        );

        // Verify side-profile 4-frame walk cycle driven by horizontal travel & direction mirror
        st.server_busy_timer = 0.0;
        st.has_side_walk_frames = true;
        st.has_side_walk_3 = true;
        st.has_side_walk_4 = true;
        st.set_environment(1.0, [0, 0, 1920, 1080], Some([100, 900, 200]));
        for (idx, expected_key) in ["walk_1", "walk_2", "walk_3", "walk_4"].iter().enumerate() {
            st.roam_state = RoamState::PerchStroll {
                x: 300.0 + (idx as f32) * WALK_STRIDE_PX,
                y: 82.0,
                dir: 1.0,
                walk_dist_px: (idx as f32 + 0.2) * WALK_STRIDE_PX,
                phase_timer: 4.0,
                sub_pose: RoamSubPose::Walk,
            };
            assert_eq!(st.active_peek_spec(), Some((*expected_key, true)));
        }
        // Walking left (`dir < 0.0`) disables horizontal flip (`flip_x == false`)
        st.roam_state = RoamState::PerchStroll {
            x: 300.0,
            y: 82.0,
            dir: -1.0,
            walk_dist_px: 4.0 * WALK_STRIDE_PX + 1.0,
            phase_timer: 4.0,
            sub_pose: RoamSubPose::Walk,
        };
        assert_eq!(st.active_peek_spec(), Some(("walk_1", false)));
    }
}
