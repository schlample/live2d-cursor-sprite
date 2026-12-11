use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const GOLDEN_BOWL_UNLOCK_BONKS: u64 = 100;
pub const RGB_BOWL_UNLOCK_BONKS: u64 = 500;
pub const MERIT_HALO_UNLOCK_BONKS: u64 = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum BowlStyle {
    #[default]
    Silver,
    Gold24k,
    CyberRgb,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    #[serde(default)]
    pub total_bonks: u64,
    #[serde(default)]
    pub total_keystrokes: u64,
    #[serde(default)]
    pub total_rages: u64,
    #[serde(default)]
    pub golden_bowl_unlocked: bool,
    /// Legacy boolean kept in sync for backward compatibility with older profile.json files
    #[serde(default)]
    pub use_golden_bowl: bool,
    #[serde(default)]
    pub rgb_bowl_unlocked: bool,
    #[serde(default)]
    pub merit_halo_unlocked: bool,
    #[serde(default)]
    pub use_merit_halo: bool,
    #[serde(default)]
    pub bowl_style: Option<BowlStyle>,
    #[serde(default = "default_true")]
    pub roam_enabled: bool,
    #[serde(default = "default_true")]
    pub typing_react_enabled: bool,
    #[serde(default = "default_display_size")]
    pub display_size: u32,
    /// Last selected built-in skin id ("fat_fish" / "hajimi" / "dragon_girl")
    #[serde(default)]
    pub selected_skin: Option<String>,
    /// Optional custom floating texts (e.g. ["工资 +1", "Bug -1", "准点下班"]).
    #[serde(default)]
    pub custom_texts: Vec<String>,

    /// Daily work vs. slacking ("含鱼量") & daily counters, auto-reset to 0 every calendar day
    #[serde(default)]
    pub daily_date: String,
    #[serde(default)]
    pub daily_bonks: u64,
    #[serde(default)]
    pub daily_keystrokes: u64,
    #[serde(default)]
    pub daily_rages: u64,
    #[serde(default)]
    pub daily_coding_points: u64,
    #[serde(default)]
    pub daily_slack_points: u64,
}

fn default_true() -> bool {
    true
}

fn default_display_size() -> u32 {
    152
}

impl Default for UserProfile {
    fn default() -> Self {
        Self {
            total_bonks: 0,
            total_keystrokes: 0,
            total_rages: 0,
            golden_bowl_unlocked: false,
            use_golden_bowl: false,
            rgb_bowl_unlocked: false,
            merit_halo_unlocked: false,
            use_merit_halo: false,
            bowl_style: Some(BowlStyle::Silver),
            roam_enabled: true,
            typing_react_enabled: true,
            display_size: 152,
            selected_skin: None,
            custom_texts: Vec::new(),
            daily_date: String::new(),
            daily_bonks: 0,
            daily_keystrokes: 0,
            daily_rages: 0,
            daily_coding_points: 0,
            daily_slack_points: 0,
        }
    }
}

impl UserProfile {
    pub fn config_dir() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let p = PathBuf::from(appdata).join("DeepSeekFatFishCursor");
            let _ = std::fs::create_dir_all(&p);
            return p;
        }
        let p = PathBuf::from(".fat_fish_data");
        let _ = std::fs::create_dir_all(&p);
        p
    }

    pub fn profile_path() -> PathBuf {
        Self::config_dir().join("profile.json")
    }

    pub fn load(today: &str) -> Self {
        let path = Self::profile_path();
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(mut prof) =
                serde_json::from_str::<UserProfile>(raw.trim_start_matches('\u{feff}'))
            {
                if prof.total_bonks >= GOLDEN_BOWL_UNLOCK_BONKS {
                    prof.golden_bowl_unlocked = true;
                }
                if prof.total_bonks >= RGB_BOWL_UNLOCK_BONKS {
                    prof.rgb_bowl_unlocked = true;
                }
                if prof.total_bonks >= MERIT_HALO_UNLOCK_BONKS {
                    prof.merit_halo_unlocked = true;
                }
                if prof.bowl_style.is_none() {
                    prof.bowl_style = Some(if prof.golden_bowl_unlocked && prof.use_golden_bowl {
                        BowlStyle::Gold24k
                    } else {
                        BowlStyle::Silver
                    });
                }
                // Sanitize unlocked permissions
                match prof.active_bowl_style() {
                    BowlStyle::CyberRgb if !prof.rgb_bowl_unlocked => {
                        prof.bowl_style = Some(if prof.golden_bowl_unlocked {
                            BowlStyle::Gold24k
                        } else {
                            BowlStyle::Silver
                        });
                    }
                    BowlStyle::Gold24k if !prof.golden_bowl_unlocked => {
                        prof.bowl_style = Some(BowlStyle::Silver);
                    }
                    _ => {}
                }
                if !prof.merit_halo_unlocked {
                    prof.use_merit_halo = false;
                }
                prof.use_golden_bowl = prof.active_bowl_style() == BowlStyle::Gold24k;
                prof.display_size = prof.display_size.clamp(96, 220);
                prof.ensure_today(today);
                // Sanitize any overnight AFK slacking inflation from earlier builds
                let max_reasonable_slack =
                    (prof.daily_bonks * 6 + prof.daily_keystrokes * 3 + 120).max(200);
                if prof.daily_slack_points > max_reasonable_slack {
                    prof.daily_slack_points = max_reasonable_slack;
                }
                return prof;
            }
        }
        let mut prof = Self::default();
        prof.ensure_today(today);
        prof.save();
        prof
    }

    pub fn active_bowl_style(&self) -> BowlStyle {
        self.bowl_style.unwrap_or(if self.use_golden_bowl {
            BowlStyle::Gold24k
        } else {
            BowlStyle::Silver
        })
    }

    pub fn set_bowl_style(&mut self, style: BowlStyle) {
        self.bowl_style = Some(style);
        self.use_golden_bowl = style == BowlStyle::Gold24k;
    }

    pub fn ensure_today(&mut self, today: &str) {
        if self.daily_date != today {
            self.daily_date = today.to_string();
            self.daily_bonks = 0;
            self.daily_keystrokes = 0;
            self.daily_rages = 0;
            self.daily_coding_points = 0;
            self.daily_slack_points = 0;
        }
    }

    pub fn save(&self) {
        let path = Self::profile_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }

    /// Record a bonk and return `(just_unlocked_gold_100, just_unlocked_rgb_500, just_unlocked_halo_1000)`.
    pub fn record_bonk(&mut self, is_coding: bool, today: &str) -> (bool, bool, bool) {
        self.ensure_today(today);
        self.total_bonks = self.total_bonks.saturating_add(1);
        self.daily_bonks = self.daily_bonks.saturating_add(1);
        if is_coding {
            self.daily_coding_points = self.daily_coding_points.saturating_add(2);
        } else {
            self.daily_slack_points = self.daily_slack_points.saturating_add(3);
        }

        let mut u_gold = false;
        let mut u_rgb = false;
        let mut u_halo = false;

        if !self.golden_bowl_unlocked && self.total_bonks >= GOLDEN_BOWL_UNLOCK_BONKS {
            self.golden_bowl_unlocked = true;
            self.set_bowl_style(BowlStyle::Gold24k);
            u_gold = true;
        }
        if !self.rgb_bowl_unlocked && self.total_bonks >= RGB_BOWL_UNLOCK_BONKS {
            self.rgb_bowl_unlocked = true;
            self.set_bowl_style(BowlStyle::CyberRgb);
            u_rgb = true;
        }
        if !self.merit_halo_unlocked && self.total_bonks >= MERIT_HALO_UNLOCK_BONKS {
            self.merit_halo_unlocked = true;
            self.use_merit_halo = true;
            u_halo = true;
        }

        if u_gold || u_rgb || u_halo {
            self.save();
        }
        (u_gold, u_rgb, u_halo)
    }

    pub fn record_rage(&mut self, today: &str) {
        self.ensure_today(today);
        self.total_rages = self.total_rages.saturating_add(1);
        self.daily_rages = self.daily_rages.saturating_add(1);
    }

    pub fn record_keystrokes(&mut self, count: u64, is_coding: bool, today: &str) {
        self.ensure_today(today);
        self.total_keystrokes = self.total_keystrokes.saturating_add(count);
        self.daily_keystrokes = self.daily_keystrokes.saturating_add(count);
        if is_coding {
            self.daily_coding_points = self.daily_coding_points.saturating_add(count * 2);
        } else {
            self.daily_slack_points = self.daily_slack_points.saturating_add(count);
        }
    }

    pub fn record_context_sample(&mut self, is_coding: bool, is_slacking: bool, today: &str) {
        self.ensure_today(today);
        if is_coding {
            self.daily_coding_points = self.daily_coding_points.saturating_add(2);
        } else if is_slacking {
            self.daily_slack_points = self.daily_slack_points.saturating_add(2);
        }
    }

    /// Compute today's slacking "fish content" percentage (0..=100%).
    pub fn daily_fish_percent(&self) -> u32 {
        let total = self.daily_coding_points + self.daily_slack_points;
        if total == 0 {
            return 50;
        }
        (((self.daily_slack_points * 100) + total / 2) / total).clamp(0, 100) as u32
    }

    pub fn daily_fish_title(&self) -> &'static str {
        let pct = self.daily_fish_percent();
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

    pub fn format_daily_report(&self) -> String {
        let pct = self.daily_fish_percent();
        let title = self.daily_fish_title();
        format!(
            "📅 日期：{}（每日 00:00 自动归零重新计数）\n\
             🐟 今日含鱼量：{}%（称号：【{}】）\n\n\
             • 今日敲盆功德：{} 下\n\
             • 今日干饭击键：{} 次\n\
             • 今日惹怒砸屏：{} 次\n\
             • 搬砖专注积分：{}  |  摸鱼划水积分：{}\n\n\
             💡 里程碑解锁进度：\n\
             • [{}] 100 功德：24K 镀金传说铁盆\n\
             • [{}] 500 功德：赛博 RGB 霓虹幻彩铁盆\n\
             • [{}] 1000 功德：功德圆满·旋转金光佛轮",
            if self.daily_date.is_empty() {
                "今日"
            } else {
                &self.daily_date
            },
            pct,
            title,
            self.daily_bonks,
            self.daily_keystrokes,
            self.daily_rages,
            self.daily_coding_points,
            self.daily_slack_points,
            if self.golden_bowl_unlocked { "已解锁" } else { "未解锁" },
            if self.rgb_bowl_unlocked { "已解锁" } else { "未解锁" },
            if self.merit_halo_unlocked { "已解锁" } else { "未解锁" },
        )
    }
}
