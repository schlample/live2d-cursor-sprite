# Live2D Cursor Sprite (Rust + Nano Banana 3)

极致轻量的纯 Rust Windows 2D Live 替代光标与桌面宠物引擎（基于 `tiny-skia` + Win32 `UpdateLayeredWindow`，原生支持 Per-Monitor DPI v2，无 WebView / 无独立 GPU 上下文，内嵌全套素材的单文件独立 `.exe` 仅 **~3.7 MB**），内置 **DeepSeek 大肥鱼（鲸鱼娘女仆）** 分层皮肤，并附带 `gen_mage` Nano Banana 3 素材拆层与本地打包工具。

## 效果预览

| 待机分层物理 | 赛博敲饭盆（敲木鱼） | 10 连击 4.4x 铁盆砸屏 |
| :---: | :---: | :---: |
| ![Idle Preview](assets/fat_fish/_preview_idle.png) | ![Cyber Bonk Preview](assets/fat_fish/_preview_muyu_bonk.png) | ![Bowl Throw Preview](assets/fat_fish/_preview_bowl_throw.png) |

## 核心特性

1. **轻量级 2D 分层弹簧物理与多姿态差分**
   - 6 个独立物理图层（`tail`、`back_hair`、`body`、`head`、`bowl`、`spoon`）配合二阶弹簧阻尼运动，支持 8 套像素锁位头部表情、3 套身体姿态（端盆干饭 / 举盆 / 坐睡）与 9 套整图彩蛋姿态。
   - 原生 Per-Monitor DPI v2 高分屏适配，跨不同缩放比例显示器自动重采样；待机态自适应降频（60–144 FPS → 24 FPS → 15 FPS），禁用/全屏暂停期通过事件阻塞降至 0% CPU 占用。
2. **赛博敲饭盆与三阶功德进化**
   - 10 连击喜剧弧线：第 1–5 击轻松敲盆飘字（写代码自动混入 `Bug -1`、`编译必过`），第 6 击大圆白眼（`O_O`），第 7 击眼角飙泪，第 8–9 击河豚气鼓鼓红温，第 10 击连跺三脚 + 4.4 倍高清铁盆砸屏 + 3 秒转背生闷气（期间点击回头吐舌 `略略略！`）。
   - 里程碑解锁：累计 **100 功德**解锁 24K 镀金传说铁盆；**500 功德**解锁 12 帧预渲染赛博 RGB 霓虹幻彩铁盆；**1000 功德**解锁脑后旋转金光功德佛轮。
3. **三层 Windows 打字焦点追踪（5 方位偷看）**
   - 结合 `GetGUIThreadInfo`、后台非阻塞 `IUIAutomation`（`TextPattern2::GetCaretRange`）与点击坐标回退，实时感知输入框位置：鼠标在上方时趴下偷看（`peek_down`）、在左右侧时探头张望（`peek_side`）、在下方时举铁盆接住打字掉落的白米饭粒（`peek_up`）。
4. **桌面情境梗与微物理小剧场**
   - **「⚠ 服务器繁忙，请稍后再试」过载彩蛋**：系统 `Wait` 转圈卡顿 ≥ 2 秒或极速打字/滚轮过载时触发冒烟震动宕机，敲一下铁盆即可物理重启。
   - **45 秒闲置窗口顶边 / 任务栏溜达**：发呆满 45 秒自动跳离光标（并自动浮现原生指针），在当前浮动窗口标题栏顶边或最大化窗口底部任务栏上边缘散步、趴窗偷看、梳头干饭；一动鼠标立即受惊带星尘拖尾 0.18s 滑铲归位。
   - **甩鼠标防丢晕船 & 屏幕边缘撞墙**：左右狂甩鼠标临时放大 1.42x 并头顶三颗金星转圈（`晕船啦~`）；高速撞击屏幕边框触发果冻回弹与扣盆护头（`咚！`）。
   - **幼态变身 & 打工人日报**：鼠标中键或原地画圈“撸头”变身吐泡泡小蓝鲸（`幼态过重`）；内置 11:29 开饭 / 17:29 下班倒计时与托盘「今日含鱼量」搬砖日报。
5. **一键抓拍「违规证件照」写入剪贴板（`Ctrl + Alt + P`）**
   - 实时定格当前滑稽姿态并框入蓝底/红底证件照报告卡，自动盖上 `-13°` 倾斜合规红/绿章（12 种场景判词 + 底部实时功德与含鱼量战绩），直接以 24 位 `CF_DIB` 写入 Windows 剪贴板，可在微信 / QQ / 飞书直接 `Ctrl + V` 粘贴分享。

## 快速构建与运行

环境要求：Windows 10/11 + Rust (`cargo`)。

```powershell
# 1. 直接源码运行（自动加载 assets/fat_fish 皮肤）
cargo run --release --bin mage_cursor

# 2. 编译零外部依赖的单文件 GUI 版 .exe（内嵌全部 512x512 素材）
cargo build --release --bin mage_cursor --features embed-fat-fish

# 3. 运行单元测试
cargo test --lib --features embed-fat-fish

# 4. 生成可分享的独立压缩包（dist\DeepSeek大肥鱼光标.zip）
powershell -ExecutionPolicy Bypass -File .\pack_release.ps1
```

可选启动参数：
- `--skin <目录>`：加载自定义皮肤目录
- `--size <96..220>`：自定义逻辑尺寸（默认 152）
- `--fps <30..144>`：上限帧率（默认 60）
- `--no-hide`：调试预览模式（不隐藏系统原生指针）
- `--no-fullscreen-pause`：关闭全屏视频/游戏自动暂停
- `--no-muyu`：启动时默认关闭赛博敲饭盆模式

## 制作或打包自定义 Nano Banana 3 皮肤

- **本地零 API 打包**（用网页版 Nano Banana 3 生成 PNG 放入皮肤目录后运行）：
  ```powershell
  cargo run --release --bin gen_mage -- --pack-only --out assets/<your_skin>
  ```
- **API 自动生成**（需 Paid-Tier `GEMINI_API_KEY`，复制 `.env.example` 为 `.env` 后运行）：
  ```powershell
  cargo run --release --bin gen_mage -- --out assets/mage --size 1K
  ```
- 提示词模板详见 [FAT_FISH_PROMPTS.md](FAT_FISH_PROMPTS.md) 与 [BANANA3_PROMPTS.md](BANANA3_PROMPTS.md)。

## 全局快捷键与防丢鼠标安全机制

- **`Ctrl + Alt + M`**：随时切换「大肥鱼光标 / Windows 原生指针」（双击托盘图标亦可）
- **`Ctrl + Alt + K`**：开启 / 关闭「赛博敲饭盆」模式
- **`Ctrl + Alt + P`**：一键抓拍当前状态生成「违规证件照」写入剪贴板
- **`Ctrl + Alt + Q`**：安全退出并通过 `SPI_SETCURSORS` 立即还原系统原生指针
- **多层兜底防护**：单实例互斥防冲突、`panic` / 控制台退出自动恢复原生光标、资源管理器重启自动恢复托盘图标、浏览器全屏视频 / 全屏游戏自动暂停、以及 UAC 提权置顶窗口悬停自动浮现原生指针。
