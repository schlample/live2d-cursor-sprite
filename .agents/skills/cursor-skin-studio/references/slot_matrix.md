# 套选皮肤槽位矩阵与 Banana 3 提示词模板

所有模板均假设使用内置 `image-generator`（Banana 3）生成 **1:1 纯白底 (`#FFFFFF`) 图像**，再由 `scripts/skin_prep.exe` 自动转为真透明 RGBA PNG。

使用前请先填好以下占位符：
- `{NAME}`：角色英文/拼音名（如 `Hajimi`）
- `{HAIR_EARS}`：发型发色渐变、呆毛、耳朵（如 `periwinkle-blue to lavender-pink gradient wavy long hair, top curved ahoge, fluffy periwinkle cat ears with pink inner ears`）
- `{ACCESSORIES}`：发饰及严格视角方向（如 `iridescent four-point star hairpins (one large + two tiny stars) on the viewer's right side`）
- `{EYES}`：瞳色及严格视角方向（如 `heterochromia eyes (viewer's left eye ruby pink-magenta, viewer's right eye warm golden amber)`）
- `{OUTFIT}`：完整服装、袖子、裙摆、袜子、鞋子
- `{TAIL}`：尾巴或背后独立挂件描述
- `{SPOON_MOTIF}`：木饭勺上的主题小图标（如 `pastel lavender-pink cat paw and tiny four-point star motif`）
- `{BABY_FORM}`：幼态变身团子形态描述

---

## 一、全部 29 张槽位速查表

| 阶段 | 文件名（不含后缀） | 引擎角色 / 槽位 | 强依赖参考图 | 备注 |
| :--- | :--- | :--- | :--- | :--- |
| 1 | `base` | 主立绘基准 | 用户参考图 + `assets/fat_fish/base.png` | 仅做基准不直接入 manifest |
| 2 | `tail` | `layers[role=tail]` | `raw/base.*` | z=10，强弹簧甩尾 |
| 2 | `back_hair` | `layers[role=back_hair]` | `raw/base.*` | z=15，后发飘动 |
| 2 | `body` | `layers[role=body]` | `raw/base.*` | z=20，无头叉腰躯干 |
| 2 | `head_idle` | `layers[role=head]` + `head_variants.idle` | `raw/base.*` | z=30，默认待机头 |
| 2 | `bowl` | `layers[role=bowl]` | `raw/base.*` + `assets/fat_fish/bowl.png` | z=50，不锈钢铁盆专武 |
| 2 | `spoon` | `layers[role=spoon]` | `raw/base.*` + `assets/fat_fish/spoon.png` | z=60，赛博敲盆木鱼棒 |
| 3 | `head_laugh` | `head_variants.laugh` | `raw/head_idle.*` | 疾走/连击大笑 |
| 3 | `head_blink` | `head_variants.blink` | `raw/head_idle.*` | 眨眼/摸鱼闭眼 |
| 3 | `head_smug` | `head_variants.smug` | `raw/head_idle.*` | 发呆/右键傲娇半月眼 |
| 3 | `head_loading` | `head_variants.loading` | `raw/head_idle.*` | 点击/忙碌星星眼 |
| 3 | `head_panic` | `head_variants.panic` | `raw/head_idle.*` | 拖拽/惊醒/扣盆流汗 |
| 3 | `head_bonk` | `head_variants.bonk` | `raw/head_idle.*` | 敲击震傻大圆白眼 `O_O` |
| 3 | `head_angry` | `head_variants.angry` | `raw/head_idle.*` | 气鼓鼓红温青筋脸 |
| 3 | `body_eat` | `body_variants.eat` | `raw/body.*` + `raw/bowl.*` | 双手端盛满白米饭铁盆 |
| 3 | `body_hold_bowl` | `body_variants.hold_bowl` | `raw/body.*` | 双手高举过肩+单脚微抬 |
| 3 | `body_sleep` | `body_variants.sleep` | `raw/body.*` | 抱手缩坐打盹（颈口锁死） |
| 4 | `peek_down` | `peek_poses.down` | `raw/base.*` | 鼠标在输入框上方趴下偷看 |
| 4 | `peek_side` | `peek_poses.side` | `raw/base.*` | 面向左探头偷看（右侧自动镜像） |
| 4 | `peek_up` | `peek_poses.up` | `raw/base.*` + `raw/bowl.*` | 仰头高举铁盆接白米饭 |
| 4 | `sleep_flat` | `peek_poses.sleep_flat` | `raw/base.*` | 30 秒不动彻底瘫平摆烂睡 |
| 4 | `baby_whale` | `peek_poses.baby_whale` | 用户参考图（若有幼态）+ `raw/base.*` | 中键/画圈撸头幼态变身 |
| 4 | `sulk_back` | `peek_poses.sulk_back` | `raw/base.*` | 扔盆后 3 秒 180° 转背生闷气 |
| 4 | `tease_tongue` | `peek_poses.tease_tongue` | `raw/base.*` | 吐舌鬼脸「略略略！」 |
| 4 | `idle_comb` | `peek_poses.idle_comb` | `raw/base.*` | 闲置拿木梳梳头 |
| 4 | `idle_yawn` | `peek_poses.idle_yawn` | `raw/base.*` | 犯困打大哈欠 |
| 4 | `walk_side_1` | `peek_poses.walk_1` | `raw/base.*` + `assets/fat_fish/walk_side_1.png` | 面向左迈步（左脚前） |
| 4 | `walk_side_2` | `peek_poses.walk_2` | `raw/walk_side_1.*` + `assets/fat_fish/walk_side_2.png` | 面向左过渡步（并脚） |
| 4 | `walk_side_3` | `peek_poses.walk_3` | `raw/walk_side_1.*` + `assets/fat_fish/walk_side_3.png` | 面向左反向迈步（右脚前） |
| 4 | `walk_side_4` | `peek_poses.walk_4` | `raw/walk_side_1.*` + `assets/fat_fish/walk_side_4.png` | 面向左反向过渡步（并脚） |

---

## 二、核心 6 层提示词模板

### 1. 主立绘 `base`
```text
Generate a 1:1 square pure-white-background (#FFFFFF) master chibi sprite for a desktop cursor pet based on the character in the reference image:
Reference image: <USER_REF_PATH>
Framing & proportions template: f:/code/mouse/assets/fat_fish/base.png

CHARACTER DESIGN:
- 2-head-tall chibi anime character ("{NAME}") standing facing directly forward with hands cheerfully resting on hips (same confident cute standing pose and proportions as fat_fish/base.png).
- {HAIR_EARS}, {ACCESSORIES}.
- EXACT {EYES}, rosy blush cheeks, and a cute confident smiling cat mouth (:3).
- Outfit: {OUTFIT}.
- {TAIL} curving out playfully behind her lower-right skirt (clearly visible and separable as its own tail layer).

STRICT COMPOSITION:
- 1:1 square canvas, solid pure white (#FFFFFF) background, ZERO checkerboard, ZERO drop shadow, ZERO floor, ZERO text, ZERO watermark.
- Center neatly with ~18% empty margin on all four sides (generous space above the head for a metal bowl helmet).
- Crisp dark anime outlines, vibrant cel-shading readable at 152px.
```

### 2. `tail`
```text
Extract ONLY the {TAIL} from this reference image onto a clean solid pure-white (#FFFFFF) 1:1 square canvas:
Reference image: <SKIN_RAW_DIR>/base.png
CRITICAL RIGGING RULES:
- Keep EXACT 1:1 pixel alignment, scale, and canvas position (DO NOT crop, scale, shift, or re-center).
- Cleanly inpaint the hidden root where it attaches behind the skirt with crisp dark outlines matching base.png.
- COMPLETELY REMOVE the body, dress, legs, arms, hair, head, and everything else.
- Pure solid white (#FFFFFF) background, ZERO shadow, ZERO text.
```

### 3. `back_hair`
```text
Extract ONLY the flowing long back hair behind the shoulders and outfit from this reference image onto a clean solid pure-white (#FFFFFF) 1:1 square canvas:
Reference image: <SKIN_RAW_DIR>/base.png
CRITICAL RIGGING RULES:
- Keep EXACT 1:1 pixel alignment, scale, and canvas position (DO NOT crop, scale, shift, or re-center).
- Cleanly inpaint the occluded middle area hidden behind the torso and shoulders so there is no blank hole behind the body.
- COMPLETELY REMOVE the head, face, front bangs, cheek-framing side locks, ears, hair accessories, ahoge, entire body, outfit, limbs, and tail.
- Pure solid white (#FFFFFF) background, ZERO shadow, ZERO text.
```

### 4. `body`
```text
Extract ONLY the headless chibi body and outfit ({OUTFIT}, hands-on-hips arms, legs, shoes) from this reference image onto a clean solid pure-white (#FFFFFF) 1:1 square canvas:
Reference image: <SKIN_RAW_DIR>/base.png
CRITICAL RIGGING RULES:
- Keep EXACT 1:1 pixel alignment, scale, and canvas position (DO NOT crop, scale, shift, or re-center).
- Cleanly inpaint the top of the neck/collar opening hidden directly beneath the chin.
- COMPLETELY REMOVE the head, face, all hair, ears, accessories, ahoge, and tail.
- Pure solid white (#FFFFFF) background, ZERO shadow, ZERO text.
```

### 5. `head_idle`
```text
Extract ONLY the chibi head, face ({EYES}, `:3` smile, blush), front bangs, cheek-framing side hair locks, {HAIR_EARS} (head portion only), and {ACCESSORIES} from this reference image onto a clean solid pure-white (#FFFFFF) 1:1 square canvas:
Reference image: <SKIN_RAW_DIR>/base.png
CRITICAL RIGGING RULES:
- Keep EXACT 1:1 pixel alignment, scale, and canvas position (DO NOT crop, scale, shift, or re-center).
- Keep a clean crisp dark chin jawline outline at the bottom of the head.
- COMPLETELY REMOVE the long flowing back hair behind the shoulders, entire body, neck, dress, limbs, and tail.
- Pure solid white (#FFFFFF) background, ZERO shadow, ZERO text.
```

### 6. `bowl` & `spoon`
- **`bowl`**：传入 `<SKIN_RAW_DIR>/base.png` 与 `f:/code/mouse/assets/hajimi/bowl.png`（优先使用水平居中的 `hajimi/bowl.png`，不要继承 `fat_fish/bowl.png` 的轻微右倾），明确要求 `PERFECTLY LEVEL (0-degree horizontal rim, centered on X=50%)`，在头顶 1:1 对应位置仅输出悬浮不锈钢圆铁盆（纯白底、完全去除角色）。
- **`spoon`**：传入 `<SKIN_RAW_DIR>/base.png` 与 `f:/code/mouse/assets/fat_fish/spoon.png`，要求按 `fat_fish/spoon.png` 完全一致的右上角斜向位置输出木质奶油色饭勺（勺面印 `{SPOON_MOTIF}`），纯白底、去除角色与铁盆。

---

## 三、头部 7 表情 & 身体 3 姿态提示词要点

- **7 套表情统一前缀**：
  `Edit ONLY the eyes, eyebrows, and mouth on this isolated chibi head to <EXPRESSION>. Reference head layer (MUST stay 1:1 pixel-locked): <SKIN_RAW_DIR>/head_idle.*`
  统一后缀：保留头部轮廓、下巴线、刘海、呆毛、耳朵、{ACCESSORIES}、线稿与上色；严禁裁切/缩放/偏移/添加身体或后发；纯白 `#FFFFFF` 底。
  - `head_laugh`：joyful upward curved closed eyes `^^`, rosy cheeks, wide open laughing mouth
  - `head_blink`：peaceful gently closed downward eyelashes, soft blush, tiny calm closed mouth
  - `head_smug`：tsundere half-lidded {EYES} glancing upper-left, cheeky arched brows, smug `:3` smile
  - `head_loading`：huge sparkling {EYES} with bright golden-white four-point stars inside pupils, eager brows, small open `'o'` mouth
  - `head_panic`：wide shaky teary panicked {EYES} with shrunken trembling pupils, worried tilted brows, blue anime sweat drop on temple, wavy flustered open mouth
  - `head_bonk`：huge wide perfectly round blank white cartoon shock eyes (`O_O`, crisp dark outlines, NO colored pupils), raised shocked brows, stunned open wavy mouth
  - `head_angry`：puffed-out chubby rosy blushing cheeks inflated like a pufferfish, sharply furrowed brows, fierce glowing glaring {EYES}, tiny cute red anger vein mark on forehead, tight grumpy pout
- **3 套身体姿态统一原则**：全部锁死 `<SKIN_RAW_DIR>/body.*` 的颈口/领口与脚底 1:1 坐标，无头无发无尾，纯白 `#FFFFFF` 底：
  - `body_eat`（额外附 `raw/bowl.*`）：双手端着装满热腾腾白米饭的不锈钢圆铁盆（必须是不锈钢金属材质而非白瓷）
  - `body_hold_bowl`：双手高举过肩作举盆欲砸状（**不要画出铁盆本身**），一只小脚微抬欲跺脚
  - `body_sleep`：乖巧缩坐/抱手收在腿前打盹，**颈口高度严格与 `body.*` 一致**，防止接上 `head_blink` 后悬空断头

---

## 四、情景彩蛋 9 张 & 侧身 4 帧步态要点

- **9 张彩蛋**（全部以 `raw/base.png` 为角色基准，纯白 `#FFFFFF` 底，无背景道具/无阴影/无文字/无漂浮特效粒子）：
  - `peek_down`：俯趴在隐形边缘托腮向下偷看（{EYES} 略带得意好奇）
  - `peek_side`：向左侧身探头偷看（{EYES} 看向画布左侧，`:3` 俏皮微笑）
  - `peek_up`（附 `raw/bowl.*`）：仰头期待星星眼，双手高举不锈钢铁盆接饭
  - `sleep_flat`：画面中下部横向瘫平融化摆烂睡（脸颊压在手臂上、闭眼安睡、头发和尾巴摊开）
  - `baby_whale`：还原 `{BABY_FORM}`（略紧凑居中、约 24% 留白、面朝微左）
  - `sulk_back`：180° 完整背影生闷气站姿（展示后发、耳朵背面、背后蝴蝶结/服饰细节、生气轻摆的尾巴）
  - `tease_tongue`：吐出小粉舌鬼脸「略略略！」、双手握小拳抬至脸颊旁
  - `idle_comb`：四分之三侧身闭眼微笑，手拿木质椭圆梳慢悠悠梳长发
  - `idle_yawn`：眯眼带困倦泪光、张大 `'O'` 嘴打哈欠、一手轻掩嘴边
- **4 帧侧身步态**（面向左侧 3/4 侧面，脚底基线锁定约 87% 高度）：
  1. `walk_side_1`：参考 `raw/base.png` + `assets/fat_fish/walk_side_1.png`（左脚迈前、右脚后蹬、双臂张开摆动）
  2. `walk_side_2`：锁死 `raw/walk_side_1.*` + `assets/fat_fish/walk_side_2.png`（双脚垂直并拢过渡、双臂自然下垂）
  3. `walk_side_3`：锁死 `raw/walk_side_1.*` + `assets/fat_fish/walk_side_3.png`（右脚迈前、左脚后蹬、反向摆臂）
  4. `walk_side_4`：锁死 `raw/walk_side_1.*` + `assets/fat_fish/walk_side_4.png`（反向并脚过渡、双臂自然下垂）
