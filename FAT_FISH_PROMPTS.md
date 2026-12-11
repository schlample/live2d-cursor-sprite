# DeepSeek 大肥鱼（含铁盆专武）Banana 3 网页端拆层与多表情作图命令

所有导出的透明底 PNG 请统一保存至：`f:\code\mouse\assets\fat_fish\`

---

## 一、多套表情与「铁盆专武」在鼠标状态中的触发设计

| 鼠标状态 | 表情图层 | 铁盆专武 (`bowl.png`) | 动态表现 |
| :--- | :--- | :--- | :--- |
| **常规待机 / 慢速移动 (`Idle` / `Move`)** | `head_idle.png`（亮蓝睁眼微得意） | 隐藏 | 呼吸上下浮动 + 尾巴与蓝长发轻摆 + 定时随机眨眼 |
| **自然眨眼 / 15秒摸鱼打盹 (`Blink` / `Sleep`)** | `head_blink.png`（安详闭眼小睡） | 隐藏 | 呼吸变慢 + 头部微低 + 头顶飘 `Zzz` |
| **5~15秒发呆偷懒 (`Fidget`) / 右键 (`RightClick`)** | `head_smug.png`（半月眼傲娇盯） | 右键瞬间扣盆弹一下 | 左右歪头张望，右键弹出紫蓝色符文环 |
| **左键点击 (`LeftClick`) / 系统加载 (`Wait`)** | `head_loading.png`（干饭星星眼/思考） | 点击瞬间轻晃 | Q 弹挤压回弹 + 热点星爆环 / 加载时旋转法阵 |
| **疾走甩鼠标 (`Dash`) / 连续点击 (`Combo`)** | `head_laugh.png`（原图同款叉腰狂笑） | **高速冲锋时自动扣盆！** | 身体大幅前倾 + 蓝发鲸尾剧烈甩动 + 急停过冲回弹 |
| **长按拖拽 (`Drag`) / 打盹惊醒 (`Startled`) / 禁止 (`No`)** | `head_panic.png`（慌张流汗/护头） | **立刻“咚”地扣上铁盆护头！** | 铁盆带重力砸落弹簧回弹 + 身体微抖 |

---

## 二、Banana 3 网页端执行顺序（直接复制粘贴）

### 第 0 步：把左右双人白底图规范成 1:1 单人透明主图（保存为 `base.png`）
> **操作**：在 Banana 3 网页端**上传你这张双人参考图**，开启 **1:1 比例 + 透明背景（Transparent PNG）**，发送：

```text
Extract ONLY the left chibi whale-girl maid character ("拟人化", WITHOUT the metal bowl on her head and WITHOUT any text) from this reference image onto a clean 1:1 square transparent PNG canvas.
STRICT RULES:
- Keep the exact same chibi anime art style, proportions, dark crisp outlines, blue-to-cyan gradient wavy hair, top ahoge, white frilly maid headband, blue side ribbons, whale-fin ears, laughing face, hands-on-hips dark-navy maid dress, white apron with the blue whale logo, white socks, dark shoes, and blue whale tail.
- Center the character neatly with roughly 18% empty transparent margin on all four sides (especially generous space above the head so a metal bowl helmet can fit later without cropping).
- Completely transparent background, ZERO white background, ZERO drop shadow, ZERO text, ZERO watermark.
```

---

### 第 1 步：把 `base.png` 拆成 5 个像素对齐的主体图层 + 1 个铁盆专武层

> **操作**：新开一轮（或在同一对话里）**上传刚才第 0 步得到的 `base.png`**，确保输出 **1:1 + 透明背景**。

#### 1A. 如果网页端支持单轮输出多张透明层（一次拆 4 个主体层）
```text
Decompose this 2D chibi whale-girl maid sprite into 4 separate full-canvas registered transparent PNG layers for Live2D rigging.
CRITICAL RULE: DO NOT re-center, crop, or scale ANY layer; every single output PNG MUST preserve exact 1:1 pixel alignment with the input image and cleanly inpaint occluded areas behind overlapping parts.
Output 4 transparent PNG layers in this exact order:
1) tail.png — ONLY the deep-blue whale tail behind her (cleanly inpainted where it attaches behind the skirt).
2) back_hair.png — ONLY the flowing blue-to-cyan wavy back hair behind her shoulders and dress (WITHOUT head, face, bangs, whale-fin ears, maid headband, body, or tail; cleanly inpainted behind the torso).
3) body.png — ONLY the dark-navy maid dress torso, collar bow, hands-on-hips arms, white apron with the blue whale logo, white socks, and shoes (WITHOUT head, hair, whale tail, or headband; cleanly inpainted neck area).
4) head_laugh.png — ONLY the chibi head, laughing face, front blue bangs, side face-framing hair strands, top ahoge, blue side ribbons, whale-fin ears, and white frilly maid headband (WITHOUT back long hair, body, or tail).
```

#### 1B. 如果网页端每次只出 1 张图（最稳，逐条复制发送，均附带 `base.png`）

1. **保存为 `tail.png`（大鲸鱼尾巴 —— 独立强弹簧甩尾）**：
```text
Extract ONLY the deep-blue whale tail from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Cleanly inpaint the base of the tail hidden behind the dress. Remove the entire character body, hair, head, and clothing completely.
```

2. **保存为 `back_hair.png`（蓝青渐变大卷后发 —— 独立物理飘动）**：
```text
Extract ONLY the flowing blue-to-cyan wavy back hair falling behind the character's shoulders and dress from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Cleanly inpaint the hidden middle area behind the torso. Remove the head, face, front bangs, whale-fin ears, headband, body, dress, and whale tail completely.
```

3. **保存为 `body.png`（叉腰女仆装身体 + 蓝鲸围裙 + 腿脚 —— 呼吸与点击 Q 弹）**：
```text
Extract ONLY the chibi body, dark-navy maid dress, collar bow with blue gem, hands-on-hips arms, white apron with the blue whale logo, white socks, and dark Mary Jane shoes from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Cleanly inpaint the neck/collar top hidden behind the chin. Remove head, all hair, whale-fin ears, headband, and whale tail completely.
```

4. **保存为 `head_laugh.png`（原图大笑头部 + 刘海 + 呆毛 + 鲸鱼鳍耳 + 女仆发带）**：
```text
Extract ONLY the chibi head, blushing laughing face, front blue bangs, side hair locks framing the cheeks, top ahoge, blue side ribbons, whale-fin ears, and white frilly maid headband from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Remove the long back hair behind the shoulders, the entire body/dress, and the whale tail completely.
```

#### 1C. 单独生成「不锈钢铁盆专武」层（保存为 `bowl.png`）
> **操作**：同时上传 **`base.png`** 和 **你原来的双人参考图**（用来参考右图铁盆的材质和扣法），发送：
```text
Generate ONLY the shiny silver stainless-steel round metal basin/bowl helmet ("专武" from the right side of the reference sheet) placed at the EXACT 1:1 pixel position where it sits snugly over the top of the character's head in base.png, on a completely transparent PNG background.
STRICT RULES:
- Match the exact 2D anime cel-shaded lineart and metallic highlight style of the right character's metal bowl helmet.
- Keep EXACT 1:1 pixel alignment with base.png (DO NOT crop, scale, or re-center).
- Output ONLY the floating metal bowl helmet itself; remove the character's head, hair, ears, body, and everything else completely so this PNG can be dropped cleanly onto her head as a separate animation layer.
```

---

### 第 2 步：基于 `head_laugh.png` 生成其余 5 套像素锁位表情

> **操作**：每次都**只上传第 1 步得到的 `head_laugh.png`**（锁定头部外轮廓、发带、呆毛、鲸鱼鳍耳、刘海丝毫不偏移！），开启 **1:1 + 透明背景**，逐条发送：

1. **保存为 `head_idle.png`（默认日常睁眼 —— 亮蓝大眼 + 自信小微笑）**：
```text
Edit ONLY the eyes, eyebrows, and mouth on this isolated chibi whale-girl head to a cute everyday idle expression: big glossy bright sapphire-blue open eyes looking slightly upper-left, soft relaxed eyebrows, rosy blush, and a cute confident little cat-like smile (mouth closed).
CRITICAL: Keep EXACT 1:1 pixel alignment, head silhouette, front bangs, ahoge, blue ribbons, whale-fin ears, white maid headband, lineart thickness, and shading. DO NOT crop, scale, or shift anything. Transparent PNG background.
```

2. **保存为 `head_blink.png`（自然眨眼 / 15 秒摸鱼打盹闭眼）**：
```text
Edit ONLY the eyes, eyebrows, and mouth on this isolated chibi whale-girl head to a peaceful sleepy slacking-off expression: both eyes gently closed in downward curved sleeping lines, relaxed eyebrows, soft blush, and a tiny relaxed closed/murmuring mouth.
CRITICAL: Keep EXACT 1:1 pixel alignment, head silhouette, front bangs, ahoge, blue ribbons, whale-fin ears, white maid headband, and shading. DO NOT crop, scale, or shift anything. Transparent PNG background.
```

3. **保存为 `head_smug.png`（发呆偷懒 / 右键 —— 傲娇半月眼盯视）**：
```text
Edit ONLY the eyes, eyebrows, and mouth on this isolated chibi whale-girl head to a classic tsundere smug half-lidded expression ("盯——" / jijii-me): half-closed sapphire-blue eyes glancing sideways toward upper-left, slightly arched cheeky eyebrows, light blush, and a smug wavy cat smile (:3).
CRITICAL: Keep EXACT 1:1 pixel alignment, head silhouette, front bangs, ahoge, blue ribbons, whale-fin ears, white maid headband, and shading. DO NOT crop, scale, or shift anything. Transparent PNG background.
```

4. **保存为 `head_loading.png`（点击施法 / 系统忙碌 —— 干饭星星眼 / 思考）**：
```text
Edit ONLY the eyes, eyebrows, and mouth on this isolated chibi whale-girl head to an excited shiny starry-eyed expression: huge sparkling sapphire-blue eyes with bright four-point golden-white stars inside the pupils, eager eyebrows, rosy cheeks, and a cute small open 'o' mouth.
CRITICAL: Keep EXACT 1:1 pixel alignment, head silhouette, front bangs, ahoge, blue ribbons, whale-fin ears, white maid headband, and shading. DO NOT crop, scale, or shift anything. Transparent PNG background.
```

5. **保存为 `head_panic.png`（长按拖拽 / 惊醒 / 扣铁盆护头 —— 慌张流汗萌脸）**：
```text
Edit ONLY the eyes, eyebrows, and mouth on this isolated chibi whale-girl head to a comical panicked expression (for hiding under her metal bowl helmet): wide shaky spiral/teary anime eyes (>< or wide panicked blue eyes with tiny white highlight), worried tilted eyebrows, a small anime sweat drop on the cheek, and a tiny wavy flustered open mouth.
CRITICAL: Keep EXACT 1:1 pixel alignment, head silhouette, front bangs, ahoge, blue ribbons, whale-fin ears, white maid headband, and shading. DO NOT crop, scale, or shift anything. Transparent PNG background.
```

---

## 三、做完之后怎么交付给我

最终 `f:\code\mouse\assets\fat_fish\` 里会有这些透明 PNG（哪怕先只做出前 5 个核心层 + 铁盆 + 2~3 个表情也没问题）：
- 核心层：`tail.png`、`back_hair.png`、`body.png`、`head_laugh.png`、`bowl.png`
- 表情层：`head_idle.png`、`head_blink.png`、`head_smug.png`、`head_loading.png`、`head_panic.png`

放进去告诉我一声，我会：
1. 逐张检查你的图有没有透明杂边或微偏；
2. 把 Rust 引擎升级支持 **`bowl.png` 铁盆专武动态砸落/弹起** + **6 套表情全自动切换** + **无魔杖清晰左上角光标指针**，直接编译跑起来给你体验。

---

## 四、赛博敲木鱼扩展：「饭勺木鱼棒」图层（保存为 `spoon.png`）

> **操作**：在 Banana 3 网页端同时上传 **`base.png`** 和 **`bowl.png`**，开启 **1:1 比例 + 透明背景（Transparent PNG）**，粘贴下方 Prompt。下载后重命名为 `spoon.png` 放到 `f:\code\mouse\assets\fat_fish\spoon.png`，再执行 `.\target\release\gen_mage.exe --pack-only --out assets\fat_fish` 即可自动完成饭勺枢轴绑定！

```text
Generate ONLY a cute 2D anime cel-shaded wooden/cream rice paddle spoon ("饭勺", used like a wooden-fish mallet to bonk the metal bowl) on a completely transparent 1:1 PNG canvas, positioned in EXACT 1:1 pixel alignment with base.png and bowl.png.
STRICT PLACEMENT & ANGLE:
- Position the rice paddle diagonally near the upper-right side of the metal bowl helmet in bowl.png: the rounded paddle head aims toward the top-center/top-right dome of the metal bowl (just barely hovering above/touching the bowl top), while the spoon handle extends downward-right into the upper-right empty space beside her head (around 72%-86% X, 18%-38% Y).
- Match the EXACT crisp dark anime outlines and soft cel-shaded art style of base.png and bowl.png (cute warm cream-wood or white-and-blue whale-themed rice scoop).
- Keep EXACT 1:1 full-canvas coordinates (DO NOT crop, scale, or re-center).
- Output ONLY the floating rice spoon itself; completely remove the character, metal bowl, hands, and background so it can swing down independently to bonk the bowl on click.
```

---

## 五、敲木鱼进阶表情（补齐 2 张，上传 `head_laugh.png` 逐张生成）

1. **保存为 `head_bonk.png`（敲击瞬间 —— 眼睛变大变圆变白的震傻漫画脸）**：
```text
Edit ONLY the eyes, eyebrows, and mouth on this isolated chibi whale-girl head to a hilarious comical anime "bonked on the head" shock expression: huge wide perfectly round blank white circle eyes (cartoon white-out shock eyes O_O with crisp dark outlines and NO blue pupils inside), raised shocked eyebrows, rosy blush, and a stunned open wavy mouth.
CRITICAL: Keep EXACT 1:1 pixel alignment, head silhouette, front bangs, ahoge, blue ribbons, whale-fin ears, white maid headband, lineart thickness, and shading. DO NOT crop, scale, or shift anything. Transparent PNG background.
```

2. **保存为 `head_angry.png`（敲 3 次触发 + 敲 10 次暴走 —— 气鼓鼓的大肥鱼脸）**：
```text
Edit ONLY the eyes, eyebrows, cheeks, and mouth on this isolated chibi whale-girl head to an adorable furious puffed-up angry expression ("气鼓鼓的大肥鱼"): puffed-out chubby blushing cheeks inflated like a pufferfish, sharply furrowed angry eyebrows, fierce glowing sapphire-blue glaring eyes, a tiny cute red anime anger vein mark on the forehead/temple, and a tightly pouting grumpy mouth.
CRITICAL: Keep EXACT 1:1 pixel alignment, head silhouette, front bangs, ahoge, blue ribbons, whale-fin ears, white maid headband, lineart thickness, and shading. DO NOT crop, scale, or shift anything. Transparent PNG background.
```

---

## 六、扩展 1：3 套身体姿态差分（上传 `body.png` 与 `base.png`，1:1 + 透明背景）

> 放入 `f:\code\mouse\assets\fat_fish\` 并运行 `.\target\release\gen_mage.exe --pack-only --out assets\fat_fish` 即可自动生效，彻底突破叉腰单一站姿！
> **关键原则**：只改变身体和手臂姿态，**颈口位置与 `body.png` 保持 1:1 像素对齐**（不含头部、后发和尾巴），这样 8 套头部表情依然无缝对接！

1. **保存为 `body_eat.png`（打字 / 发呆干饭姿 —— 双手端着装满热腾腾白米饭的不锈钢圆铁盆）**：
> **操作**：同时上传 **`body.png`**、**`base.png`** 与 **`bowl.png`**（参考不锈钢铁盆材质），开启 1:1 + 透明背景：
```text
Edit ONLY the arms and pose of this isolated chibi whale-girl maid body (from body.png, WITHOUT head, WITHOUT hair, WITHOUT whale tail) so both hands are happily holding up a shiny silver stainless-steel round metal rice basin/bowl (matching the exact metallic stainless-steel material, rim, and anime cel-shaded highlights of bowl.png — NOT white ceramic!) heaped with fluffy steaming white rice right in front of her blue-whale apron!
CRITICAL RULES:
- Keep the EXACT same 1:1 canvas position for the neck/collar opening, shoulders, dark-navy maid dress, white frilly apron with blue whale logo, white socks, dark shoes, crisp dark anime outlines, and cel shading.
- DO NOT add a head, hair, or tail; DO NOT crop, scale, or shift the neck position so all existing head layers align 1:1. Transparent PNG background.
```

2. **保存为 `body_hold_bowl.png`（敲 10 下暴走举盆姿 —— 双手高举过肩准备把铁盆砸出去）**：
```text
Edit ONLY the arms and stance of this isolated chibi whale-girl maid body (from body.png, WITHOUT head, WITHOUT hair, WITHOUT whale tail, WITHOUT the metal bowl itself) so both cute chibi arms and little hands are raised high upward beside/above where her head sits (in an angry "lifting a heavy bowl overhead to throw it!" pose), with one little foot slightly lifted as if about to stomp!
CRITICAL RULES:
- Keep the EXACT same 1:1 canvas position for the neck/collar opening, torso, dark-navy maid dress, white frilly apron with blue whale logo, crisp dark anime outlines, and cel shading.
- DO NOT draw the head, hair, tail, or metal bowl; DO NOT crop, scale, or shift the neck position. Transparent PNG background.
```

3. **保存为 `body_sleep.png`（15 秒摸鱼打盹姿 —— 抱膝蹲坐/软绵绵缩成一团打瞌睡）**：
```text
Edit this isolated chibi whale-girl maid body (from body.png, WITHOUT head, WITHOUT hair, WITHOUT whale tail) into a cute sleepy resting/hunched sitting maid dress body posture with arms tucked cozily in front of her white whale-logo apron as if dozing off while slacking at work.
CRITICAL RULES:
- Keep the EXACT same 1:1 canvas position for the neck/collar opening so the sleeping head (head_blink.png) still aligns seamlessly on top of the neck!
- Keep the exact dark-navy maid dress, white frilly apron with blue whale logo, crisp dark anime outlines, and cel shading.
- DO NOT draw the head, hair, or tail; DO NOT crop, scale, or shift the neck position. Transparent PNG background.
```

---

## 七、5 方位焦点监工偷看整图（只需 3 张，上传 `base.png`，1:1 + 透明背景）

> 这 3 张是完整全身情景整图（无需拆头身），放进 `f:\code\mouse\assets\fat_fish\` 后运行 `gen_mage.exe --pack-only --out assets\fat_fish` 即可自动生效。打字时大肥鱼会自动追踪你的输入框焦点位置切换方位！

1. **保存为 `peek_down.png`（鼠标在打字区上方 —— 趴在上面向下偷看监工）**：
```text
Transform the chibi blue whale-girl maid from base.png into a full-body 2D anime cel-shaded sprite lying flat on her tummy / leaning down over an invisible ledge, propping her chin on her cute hands (or resting forearms neatly) and peering straight DOWNWARD with curious, slightly smug big sapphire-blue eyes as if supervising someone typing right below her!
STRICT FIDELITY & COMPOSITION:
- Keep the EXACT same chibi art style, dark crisp outlines, blue-to-cyan gradient wavy hair, top ahoge, white frilly maid headband, blue side ribbons, whale-fin ears, deep-navy maid dress, white whale-logo apron, and deep-blue whale tail flicking playfully behind her.
- Center neatly in the 1:1 transparent PNG canvas with ~18% breathing margin on all sides (matching the exact scale of base.png).
- Completely transparent background, ZERO ledge/table drawn, ZERO drop shadow, ZERO text, ZERO watermark.
```

2. **保存为 `peek_side.png`（鼠标在打字区右侧 —— 侧身向左探头偷看；在左侧时程序自动水平镜像复用！）**：
```text
Transform the chibi blue whale-girl maid from base.png into a full-body 2D anime cel-shaded sprite leaning sideways to the LEFT in a sneaky, curious peeking pose, tilting her head and glancing sharply toward the LEFT edge of the canvas with bright curious sapphire-blue eyes and a playful cat-smile (:3), as if peeking at someone typing to her left!
STRICT FIDELITY & COMPOSITION:
- Keep the EXACT same chibi art style, dark crisp outlines, blue-to-cyan gradient wavy hair, top ahoge, white frilly maid headband, blue side ribbons, whale-fin ears, deep-navy maid dress, white whale-logo apron, white socks, shoes, and deep-blue whale tail swinging behind.
- Center neatly in the 1:1 transparent PNG canvas with ~18% breathing margin on all sides (matching the exact scale of base.png).
- Completely transparent background, ZERO wall/pillar drawn, ZERO drop shadow, ZERO text, ZERO watermark.
```

3. **保存为 `peek_up.png`（鼠标在打字区下方 —— 方案 A：仰头高举不锈钢铁盆接白饭 / 接 Token！）**：
> **操作**：同时上传 **`base.png`** 与 **`bowl.png`**（锁定不锈钢铁盆专武材质），开启 1:1 + 透明背景：
```text
Transform the chibi blue whale-girl maid from base.png into a full-body 2D anime cel-shaded sprite standing excitedly while tilting her head UPWARD looking straight UP at the sky with huge sparkling starry sapphire-blue eyes and a happy open expectant mouth, lifting her iconic shiny silver stainless-steel round metal rice basin/bowl (matching the exact metallic stainless-steel material, rolled rim, and cel-shaded specular highlights of bowl.png — NOT a white ceramic bowl!) high up with both hands in front of/above her face as if eagerly waiting to catch falling white rice grains and tokens from someone typing directly above her!
STRICT FIDELITY & COMPOSITION:
- Keep the EXACT same chibi art style, dark crisp outlines, blue-to-cyan gradient wavy hair, top ahoge, white frilly maid headband, blue side ribbons, whale-fin ears, deep-navy maid dress, white whale-logo apron, white socks, dark shoes, and deep-blue whale tail.
- Center neatly in the 1:1 transparent PNG canvas with ~18% breathing margin on all sides (matching the exact scale of base.png).
- Completely transparent background, ZERO falling particles drawn (particles are rendered dynamically by code), ZERO drop shadow, ZERO text, ZERO watermark.
```

4. **保存为 `sleep_flat.png`（30 秒不动彻底瘫平摆烂睡 —— 整只融化横躺摸鱼咸鱼姿！）**：
```text
Transform the chibi blue whale-girl maid from base.png into a full-body 2D anime cel-shaded sprite completely flopped flat and melted horizontally on the ground like a lazy boneless salted fish ("瘫着躺平摆烂睡觉"): lying flat sprawled out on her tummy/side with her little arms and legs splayed lazily, her cheek squished softly against her folded arm, eyes peacefully closed in deep slacking-off sleep with a cute relaxed open tiny mouth, blue wavy hair spread around her, and her deep-blue whale tail flopped lazily behind!
STRICT FIDELITY & COMPOSITION:
- Keep the EXACT same chibi art style, dark crisp outlines, blue-to-cyan gradient wavy hair, top ahoge, white frilly maid headband, blue side ribbons, whale-fin ears, deep-navy maid dress, white whale-logo apron, white socks, shoes, and deep-blue whale tail.
- Place her neatly in the lower-middle of the 1:1 transparent PNG canvas (horizontally wider, clearly low and flat so it looks unmistakably different from standing!) with ~16% transparent margin around.
- Completely transparent background, ZERO pillow/floor/bed/Zzz text drawn (Zzz bubbles are rendered dynamically by code), ZERO drop shadow, ZERO watermark.
```


---

## 八、幼态变身 + 静默转背/吐舌 + 梳头/打哈欠 5 张新彩蛋整图（上传 `base.png`，可选附带大肥鱼证件照参考图，1:1 + 透明背景）

> 这 5 张均为完整全身透明 PNG（无需拆头身），放进 `f:\code\mouse\assets\fat_fish\` 后运行 `gen_mage.exe --pack-only --out assets\fat_fish` 即可全部自动绑定生效！

1. **保存为 `baby_whale.png`（「幼态过重」退化形态 —— 戴女仆发带的圆滚滚小蓝鲸团子，中键 / 原地画圈撸头触发）**：
```text
Transform the chibi blue whale-girl maid from base.png into an ultra-cute, plump, round chubby baby blue whale mascot plushie ("幼态过重" cute baby whale creature form): a squishy round deep-blue-and-white little whale body facing slightly to the LEFT, wearing ONLY her signature white frilly maid headband with the top ahoge curl and little blue side ribbons on top of its round head, with big glossy sparkling blue anime eyes, rosy cheeks, tiny `:3` cat mouth, stubby cute side flippers, and a plump blue whale tail fin!
STRICT FIDELITY & COMPOSITION:
- Match the EXACT crisp dark anime outlines, cel-shading, and sapphire-blue color palette of base.png.
- Center neatly in the 1:1 transparent PNG canvas (slightly smaller/chubbier footprint than humanoid form, ~24% empty transparent margin around).
- Completely transparent background, ZERO water bubbles drawn (bubbles are rendered dynamically by code), ZERO drop shadow, ZERO text, ZERO watermark.
```

2. **保存为 `sulk_back.png`（敲 10 下扔盆后 3 秒静默期 —— 转过身背对你生闷气的全身背影）**：
```text
Transform the chibi blue whale-girl maid from base.png into a full-body BACK-VIEW 2D anime cel-shaded sprite standing turned completely away from the viewer (sulking and refusing to look at you!): showing the back of her white frilly maid headband, top ahoge, twin blue side ribbons, whale-fin ears from behind, lush flowing blue-to-cyan gradient wavy back hair cascading down her back, the back of her dark-navy maid dress with white bow/frills, white socks, dark shoes, and her deep-blue whale tail flicking grumpily behind her.
STRICT FIDELITY & COMPOSITION:
- Keep the EXACT same chibi proportions, dark crisp outlines, cel-shading, and scale as base.png (~18% transparent margin on all four sides).
- Completely transparent background, ZERO anger symbols or text drawn, ZERO drop shadow, ZERO watermark.
```

3. **保存为 `tease_tongue.png`（静默期继续点她 / 禁用态 —— 眯眼吐舌鬼脸「略略略！」嘲讽全身图）**：
```text
Transform the chibi blue whale-girl maid from base.png into a full-body 2D anime cel-shaded sprite making a playful cheeky teasing face ("略略略"): happy tightly squeezed `><` or curved closed eyes, rosy cheeks, cute pink tongue sticking playfully out of her mouth, leaning slightly forward with both cute little fists raised playfully near her cheeks in a mischievous mocking pose!
STRICT FIDELITY & COMPOSITION:
- Keep the EXACT same chibi art style, dark crisp outlines, blue-to-cyan gradient wavy hair, top ahoge, white frilly maid headband, blue side ribbons, whale-fin ears, deep-navy maid dress, white whale-logo apron, white socks, dark shoes, and deep-blue whale tail as base.png.
- Center neatly in the 1:1 transparent PNG canvas with ~18% transparent margin on all four sides.
- Completely transparent background, ZERO drop shadow, ZERO text, ZERO watermark.
```

4. **保存为 `idle_comb.png`（闲置 5.5~11.5 秒 —— 拿木梳慢悠悠梳蓝长发的全身图）**：
```text
Transform the chibi blue whale-girl maid from base.png into a full-body 2D anime cel-shaded sprite standing in a relaxed three-quarter side pose, eyes gently closed in a serene content smile, holding a cute warm wooden oval hairbrush/comb in her little hand to gently brush through her long flowing blue-to-cyan wavy hair while slacking off!
STRICT FIDELITY & COMPOSITION:
- Keep the EXACT same chibi art style, dark crisp outlines, blue-to-cyan gradient wavy hair, top ahoge, white frilly maid headband, blue side ribbons, whale-fin ears, deep-navy maid dress, white whale-logo apron, white socks, dark shoes, and deep-blue whale tail as base.png.
- Center neatly in the 1:1 transparent PNG canvas with ~18% transparent margin on all four sides.
- Completely transparent background, ZERO motion lines or sparkles drawn, ZERO drop shadow, ZERO text, ZERO watermark.
```

5. **保存为 `idle_yawn.png`（闲置 11.5~15 秒 —— 犯困打大哈欠的全身图，无缝衔接坐睡与躺平）**：
```text
Transform the chibi blue whale-girl maid from base.png into a full-body 2D anime cel-shaded sprite standing sleepily while letting out a huge adorable yawn: eyes squeezed tightly shut in curved lines with tiny sleepy glossy tear glints, rosy cheeks, wide round open yawning 'O' mouth, one cute little hand raised politely near her mouth/cheek and the other arm slightly stretched lazily as she gets drowsy!
STRICT FIDELITY & COMPOSITION:
- Keep the EXACT same chibi art style, dark crisp outlines, blue-to-cyan gradient wavy hair, top ahoge, white frilly maid headband, blue side ribbons, whale-fin ears, deep-navy maid dress, white whale-logo apron, white socks, dark shoes, and deep-blue whale tail as base.png.
- Center neatly in the 1:1 transparent PNG canvas with ~18% transparent margin on all four sides.
- Completely transparent background, ZERO sleepy bubbles or Zzz text drawn, ZERO drop shadow, ZERO watermark.
```



---

## 九、顶部溜达「侧身一步步走」双帧迈步差分（上传 `base.png`，1:1 + 透明背景）

> 这 2 张均为 **面向左侧（90° / 四分之三侧面）的完整全身透明 PNG**，向右走时程序会自动水平镜像并按每走 `18px` 切换步态（彻底消除滑步）。生成后保存为 `walk_side_1.png` 和 `walk_side_2.png` 放入 `f:\code\mouse\assets\fat_fish\`，运行 `.\target\release\gen_mage.exe --pack-only --out assets\fat_fish` 即可自动识别生效！

1. **保存为 `walk_side_1.png`（侧身迈步第 1 帧 —— 面向左侧，左脚向前迈出、右脚在后蹬地）**：
```text
Transform the chibi blue whale-girl maid from base.png into a full-body 2D anime cel-shaded SIDE-PROFILE walking sprite (Frame 1 of a 2-frame walk cycle), facing strictly to the LEFT in a lively three-quarter side profile: she is mid-stride walking cheerfully to the left with her LEFT leg stepped clearly forward and her RIGHT leg extended backward pushing off, her arms swinging naturally in opposition (right arm swinging forward, left arm swinging back), her cute smiling face turned toward the left with bright sapphire eyes, her wavy blue-to-cyan hair and plump deep-blue whale tail trailing gracefully behind her to the right!
STRICT FIDELITY & GROUNDING:
- Keep the EXACT same 2-head-tall chibi proportions, crisp dark outlines, cel-shading, white frilly maid headband, top ahoge, blue side ribbons, whale-fin ears, dark-navy maid dress, white whale-logo apron, white socks, and dark shoes as base.png.
- CRITICAL ALIGNMENT: Keep the character centered horizontally and keep the bottom of her walking shoes grounded at the EXACT same baseline height (~87% down from the top of the 1:1 canvas, ~18% transparent margin above her head) so Frame 1 and Frame 2 align seamlessly with zero vertical jumping!
- Completely transparent background, ZERO floor line, ZERO motion blur, ZERO drop shadow, ZERO text, ZERO watermark.
```

2. **保存为 `walk_side_2.png`（侧身迈步第 2 帧 —— 同机位上传 `base.png` 与刚才生成的 `walk_side_1.png`，面向左侧，右脚向前迈出、左脚在后）**：
```text
Using walk_side_1.png as the exact scale, position, and style reference, create Frame 2 of the 2-frame side-profile chibi walking cycle facing strictly to the LEFT: keep her head position, canvas scale, ground baseline (~87% down from the top), and art style 100% locked to walk_side_1.png, but SWAP her stride to the opposite step — her RIGHT leg is now stepped clearly forward while her LEFT leg is extended backward, her LEFT arm swings forward while her RIGHT arm swings back, and her frilly maid skirt, blue wavy hair tips, and plump deep-blue whale tail bounce slightly in the opposite phase of the walk cycle!
STRICT FIDELITY & GROUNDING:
- Pixel-consistent chibi proportions, dark crisp outlines, colors, white frilly maid headband, whale-fin ears, deep-navy maid dress, white apron, white socks, and dark shoes identical to walk_side_1.png and base.png.
- Ground baseline of shoes MUST match walk_side_1.png (~87% from top of the 1:1 canvas) so alternating Frame 1 and Frame 2 looks like smooth step-by-step walking along a window titlebar.
- Completely transparent background, ZERO floor line, ZERO motion lines, ZERO drop shadow, ZERO text, ZERO watermark.
```
