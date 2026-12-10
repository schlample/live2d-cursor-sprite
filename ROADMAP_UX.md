# UX Experience Enhancement Backlog (Recorded Only)

> Status: **Backlog / Recorded Only** (Per 2026-12-10 user directive: recorded for future reference, not scheduled in the current build).

## 1. Precision Aiming Ghost Mode & Companion Follow Mode
- **Precision Ghost Mode**:
  - Automatically fade character opacity smoothly to `35%~45%` during fine UI targeting: text selection (`OsCursorKind::IBeam`), window border resizing (`OsCursorKind::Size*`), or while holding `Alt` / `Ctrl`.
- **Dual Form-Factor Switch (Direct Replacement vs. Companion Follow)**:
  - Add a system tray toggle to keep the native hardware OS cursor visible at `(0, 0)` for zero-latency aiming while the character follows behind with a `40~80ms` 2nd-order spring-damper delay and stop-skid animation.

## 2. Configurable Schedule & Live `profile.json` Hot-Reload
- Expose configurable schedule fields in `%APPDATA%\DeepSeekFatFishCursor\profile.json`:
  - `lunch_time` (default `"11:30"`, countdown 60s prior)
  - `offwork_time` (default `"17:30"`, countdown 60s prior)
  - `hydration_interval_mins` (default `50`)
- Poll file `modified()` timestamp every ~10s to hot-reload `custom_texts` and schedule settings without restarting the executable.
- Optional current-user startup toggle (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, zero admin privilege required).

## 3. Optional Lightweight In-Memory PCM Audio & Custom `.wav` Override
- Re-introduce zero-asset mathematical PCM WAV synthesis via `PlaySoundW` (`SND_MEMORY | SND_ASYNC`):
  - Silver stainless-steel bowl crisp harmonic ping
  - 24K golden bowl resonant chime
  - 10-hit screen-slam metallic crash
  - Baby Whale water bubble pop
- Provide a 3-level tray mute selector (`静音` / `仅敲饭盆音效` / `全部音效`) and optional external `bonk.wav` / `rage.wav` file override inside skin directories.

## 4. Multi-Skin Tray Hot-Swap
- Scan `assets/` / `skins/` and `%APPDATA%\DeepSeekFatFishCursor\skins\` for valid `manifest.json` skin packs (e.g., `fat_fish`, `cat_mage`, custom Banana 3 packs).
- Add a tray submenu to hot-swap active character skins and regenerate the 32x32 `HICON` tray avatar dynamically at runtime.
