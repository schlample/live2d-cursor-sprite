---
name: cursor-skin-studio
description: >-
  End-to-end production pipeline for generating complete, pixel-aligned 2D Live2D-style
  layered desktop cursor pet skins (full 28-sprite pack or fast core pack) for this Rust
  mage_cursor engine using the built-in image-generator (Banana 3) subagent, automated
  transparent matting (skin_prep), and gen_mage packing. Use whenever the user asks to
  create, generate, adapt, or batch-build a new cursor/pet skin pack from a reference image
  or character description.
---

# Cursor Skin Studio — 套选皮肤快速生成流水线

本 Skill 将 `mage_cursor` 引擎的 28 图分层套选皮肤制作流程固化为标准化、可高度并行的 6 阶段流水线，借助内置 `image-generator`（Banana 3）、独立 Go 去背质检工具 [`skin_prep.exe`](./scripts/skin_prep.exe) 与 `gen_mage --pack-only` 实现从参考图/角色描述到可运行皮肤包的一站式交付。

## 模式选择

- **满血套选档（Full Pack，默认，29 张图）**：1 张 `base.png` + 6 个核心物理层（`tail`、`back_hair`、`body`、`head_idle`、`bowl`、`spoon`）+ 7 套头部表情差分 + 3 套身体姿态差分 + 9 张情景彩蛋（含幼态变身）+ 4 帧侧身走路循环。
- **极速试玩档（Core Pack，11 张图）**：当用户要求“先快速出一版预览/精简版”时，只跑主立绘 + 6 个核心物理层 + 4 套高频表情（`head_blink`、`head_laugh`、`head_panic`、`head_bonk`），后续可随时增量补全其余槽位。

---

## 阶段 0：提取 Character DNA（角色特征锁死卡）

在调用任何生图子代理之前，先从用户上传的参考图或文本描述中提取一份固定的英文 **Character DNA**，并贯穿写入后续每一条 Prompt，防止并行生成时发生画风漂移或左右反转：

1. `skin_id`：英文蛇形目录名（如 `hajimi`、`miku_maid`），素材原稿存至 `assets/<skin_id>/raw/`，成品输出至 `assets/<skin_id>/`。
2. `display_name`：写入 `manifest.json` 的中文显示名（如 `"哈基米猫娘 (Banana 3 完整拆层 + 铁盆专武)"`）。
3. `hair_and_ears`：发色渐变、卷度、呆毛、耳朵造型与颜色。
4. `hair_accessories`：不对称发饰必须明确标注 **`viewer's left`** 或 **`viewer's right`**。
5. `eyes`：瞳色与高光；若是异色瞳，必须在每一条含面部的 Prompt 中写死 `viewer's left eye <color A>, viewer's right eye <color B>`。
6. `outfit`：服装主体、领口/胸口徽章、袖型、裙摆、袜子与鞋子。
7. `tail_or_back_prop`：尾巴或背后独立挂件（用于 `tail.png` 强弹簧物理摆动）。
8. `spoon_motif`：饭勺木鱼棒上的角色主题小图案（如猫爪、小鲸鱼、星星等）。
9. `baby_form`：幼态变身（`baby_whale.png` 槽位）对应的 Q 萌动物/团子形态。

完整槽位矩阵与全部 28 条英文 Prompt 模板见 [slot_matrix.md](./references/slot_matrix.md)。

---

## 并发限流原则（重要）

- 每次并行调用 `image-generator`（Banana 3）**单批严格控制在 5~6 路以内**；切勿跨阶段叠加 15~20 路并发，否则易触发服务端 `HTTP 503 (No capacity available)`。
- 若个别子代理撞 503，等待当前批次收敛后再单独补发即可，勿在高峰期立刻重试。

## 阶段 1：生成并锁定主立绘 `base.png`（硬门禁 #1）

1. 调用单个 `image-generator` 子代理生成 `base.png`：
   - 传入用户参考图路径 + 构图比例模板 `assets/fat_fish/base.png`。
   - 强制要求：**1:1 正方形、纯白底 `#FFFFFF`、无阴影/无地板/无文字、2 头身 Q 版正面双手叉腰站姿、深色连续闭合勾线（特别是白发/白衣角色绝不能有断线或淡出白边）、四周约 18% 留白（头顶留足空间扣铁盆）**。
2. **硬门禁验收**：用 `read_file` 肉眼查看生成的 `base` 图，确认角色还原度、异色瞳方位、发饰位置与留白无误后，归档至 `assets/<skin_id>/raw/base.png`（若不满意则先微调重出，切勿在有缺陷的主立绘上继续拆层）。

---

## 阶段 2：并行拆解 6 大核心物理层 + 专武（硬门禁 #2）

以 `assets/<skin_id>/raw/base.png` 为唯一 1:1 像素对齐基准，**同时并行调用 6 个 `image-generator` 子代理**（提示词模板见 [slot_matrix.md](./references/slot_matrix.md#核心-6-层提示词模板)）：

- `tail`（仅尾巴，原地补全裙后根部）
- `back_hair`（仅长后发，补全躯干遮挡区）
- `body`（仅无头身体与服饰，补全颈口）
- `head_idle`（仅日常微笑头部、刘海、耳朵、发饰，去除后发与身体）
- `bowl`（仅不锈钢铁盆专武，附带 `assets/hajimi/bowl.png` 作为水平居中风格参考，严禁倾斜）
- `spoon`（仅主题木饭勺，附带 `assets/fat_fish/spoon.png` 作为角度与坐标参考）

完成后将 6 张原图归档至 `assets/<skin_id>/raw/`，运行去背与合层校验：

```powershell
.\.agents\skills\cursor-skin-studio\scripts\skin_prep.exe `
  -in "assets\<skin_id>\raw" `
  -out "assets\<skin_id>" `
  -size 1024 -tol 22 -defringe 2 -check-rig -sheet
```

**硬门禁验收**：
1. 检查终端输出的 `bbox`：`back_hair`、`body`、`head_idle` 的外边界应与 `base.png` 误差 ≤ 2px，且 `head_idle` 底部与 `body` 颈口自然衔接。
2. 用 `read_file` 查看 `assets/<skin_id>/_check_rig.png`（暗色棋盘格 6 层合图），确认无错位、无白晕、无腋下白洞残留、发丝高光未被误抠。

---

## 阶段 3：分两批生成表情差分 + 身体姿态差分（10 张）

阶段 2 通过后，按每批 **5 路并发**分两批启动 10 个 `image-generator` 子代理（模板见 [slot_matrix.md](./references/slot_matrix.md)）：

- **第 3A 批（5 张）**：`head_laugh`、`head_blink`、`head_smug`、`head_loading`、`head_panic`（全部锁死 `assets/<skin_id>/raw/head_idle.*`）
- **第 3B 批（5 张）**：`head_bonk`、`head_angry`（锁死 `raw/head_idle.*`）+ `body_eat`（锁死 `raw/body.*` + `raw/bowl.*`）、`body_hold_bowl`、`body_sleep`（锁死 `raw/body.*`）

归档至 `raw/` 后可立即跑一次 `skin_prep.exe` 核对：8 张 `head_*.png` 的透明占比与 `bbox` 应几乎完全一致（误差 ≤ 2px）。

---

## 阶段 4：分批生成情景彩蛋 + 两步锚定四帧走路（13 张）

同样遵循 **5 路并发上限**分三批完成：

1. **第 4A 批（5 张）**：`peek_down`、`peek_side`、`peek_up`（附 `raw/bowl.*`）、`sleep_flat`、`baby_whale`
2. **第 4B 批（5 张）**：`sulk_back`、`tease_tongue`、`idle_comb`、`idle_yawn` + 锚定帧 `walk_side_1`（传入 `raw/base.*` + `assets/fat_fish/walk_side_1.png`）
3. **第 4C 批（3 张）**：先肉眼确认 `walk_side_1` 的脚底基线与头身比，再以 `raw/walk_side_1.*` 为锁死锚点，分别结合 `assets/fat_fish/walk_side_{2,3,4}.png` 并行生成 `walk_side_2`、`walk_side_3`、`walk_side_4`。

---

## 阶段 5：全量去背、打包与视觉终验

1. 将全部原图归档至 `assets/<skin_id>/raw/`，执行全量去背、合层检验与总览拼图：
   ```powershell
   .\.agents\skills\cursor-skin-studio\scripts\skin_prep.exe `
     -in "assets\<skin_id>\raw" `
     -out "assets\<skin_id>" `
     -size 1024 -tol 22 -defringe 2 -check-rig -sheet
   ```
2. 执行 Rust 打包器自动测算弹簧枢轴、写入 `manifest.json` 并生成 4 张引擎实渲预览图：
   ```powershell
   .\target\release\gen_mage.exe --pack-only --out "assets\<skin_id>" --name "<display_name>"
   ```
   （若 `target\release\gen_mage.exe` 不存在，先运行 `cargo build --release --bin gen_mage`。）
3. **最终视觉验收（必须执行）**：
   - 用 `read_file` 查看 `assets/<skin_id>/_sheet_all.png` 逐格巡检全部 29/30 张图（重点检查：`head_bonk` 白眼是否完整、腋下/发隙无白块、4 帧步态左右腿相位清晰、异色瞳/发饰全套一致）；
   - 用 `read_file` 查看 4 张引擎实渲图：`_preview_idle.png`、`_preview_bowl_panic.png`、`_preview_muyu_bonk.png`、`_preview_bowl_throw.png`；
   - 检查 `assets/<skin_id>/manifest.json` 确认 `name`、6 个 `layers`、8 个 `head_variants`、3 个 `body_variants`、13 个 `peek_poses` 全部就绪。
4. 交付运行命令给用户：
   ```powershell
   .\target\release\mage_cursor.exe --skin assets\<skin_id>
   ```

若遇到去背瑕疵、子代理路径偏移或工具重编问题，查阅 [troubleshooting.md](./references/troubleshooting.md)。
