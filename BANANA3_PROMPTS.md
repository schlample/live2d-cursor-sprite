# Banana 3 网页端双角色作图与拆层 Prompt 指南

程序引擎支持多皮肤热切换，将两套图分别放到对应目录即可：
- **第一套（蓝紫异色瞳猫娘魔法师）**：`f:\code\mouse\assets\cat_mage\`
- **第二套（魔法大肥鱼）**：`f:\code\mouse\assets\fat_fish\`

---

# 第一套：蓝紫异色瞳猫娘魔法师（`assets\cat_mage\`）

> **关键保留特征（来自你的参考图）**：蓝紫到粉紫渐变大卷长发、两侧小丸子头、头顶呆毛、蓝紫粉内耳猫耳、蓬松蓝紫粉尖大猫尾、**异色瞳（图左侧粉红眼、图右侧金黄眼）**。为适配魔法师主题并避免网页端生图安全拦截，Prompt 会为她换上完整的星光小魔法师服装。

## 1.1 生成主立绘（保存为 `assets\cat_mage\base_mage.png`）
> **操作**：在 Banana 3 网页端**上传你的猫娘参考图**，开启 **1:1 比例 + 透明背景（Transparent PNG）**，粘贴下方 Prompt：

```text
Transform the catgirl character from the uploaded reference image into a 2D anime cel-shaded chibi game sprite dressed as a cute starlight apprentice mage, designed as an interactive Live2D desktop mouse cursor.
STRICT CHARACTER FIDELITY (keep all signature traits from reference):
- Same blue-violet to pink-lavender gradient wavy long hair, small twin side hair buns, top ahoge strand, fluffy blue-purple cat ears with pink inner ears, and big fluffy blue-to-pink cat tail.
- EXACT heterochromia eyes: viewer's left eye ruby pink-magenta, viewer's right eye warm golden amber, with a cute confident smile.
- Dress her in a full adorable SFW starlight mage outfit: deep navy-purple ruffled mage dress with gold star trim, short starry capelet, cute boots, and a small tilted pointed witch hat perched neatly between/beside her cat ears without hiding the cat ears.
STRICT CURSOR COMPOSITION:
- Full-body 2-head-tall chibi proportions floating cleanly in the lower-right 65% of the 1:1 square canvas.
- Holding an ornate golden-starlight magic wand diagonally toward the upper-left corner so the bright glowing star crystal at the wand tip sits clearly around 18%-22% from top and 18%-22% from left.
- Crisp dark anime outlines, vibrant cel shading readable at 128px, completely transparent background, ZERO drop shadow, ZERO floor, ZERO text, ZERO watermark.
```

## 1.2 上传 `base_mage.png` 拆为 5 层透明 PNG
> 同一对话上传刚才生成的 `base_mage.png`：

### 单轮 5 层版（支持一次出多图时使用）
```text
Decompose this 2D chibi catgirl mage sprite into 5 separate full-canvas registered transparent PNG layers for Live2D rigging.
CRITICAL RULE: DO NOT re-center, crop, or scale ANY layer; every output PNG MUST keep exact 1:1 pixel alignment with the input image and cleanly inpaint occluded areas behind overlapping parts.
Output 5 transparent PNG layers in this exact order:
1) cloak.png — ONLY the flowing blue-to-pink wavy back hair AND the fluffy blue-to-pink cat tail behind the character (cleanly inpainted behind the body).
2) body.png — ONLY the mage dress torso, sleeves, boots, and hands (WITHOUT head, hat, back hair, cat tail, or wand; cleanly inpainted neck/shoulders).
3) head.png — ONLY the chibi head, heterochromia eyes (left pink, right gold), face, front bangs, twin side hair buns, ahoge, and cat ears (WITHOUT witch hat, body, back hair, or wand; cleanly inpainted top hair under the hat).
4) hat.png — ONLY the small tilted pointed wizard hat.
5) wand.png — ONLY the starlight magic wand pointing upper-left with its glowing star tip (cleanly inpainted grip behind the hand).
```

### 逐张提取版（如果网页端每次只出 1 张，均附带 `base_mage.png`）
1. **`cloak.png`**（渐变长卷后发 + 蓬松大猫尾，移动时自动强弹簧甩动）：
```text
Extract ONLY the flowing blue-to-pink wavy back hair and the fluffy blue-to-pink cat tail from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Cleanly inpaint the hidden areas behind the torso. Remove body, head, cat ears, hat, and wand completely.
```
2. **`body.png`**（魔法袍身体与手脚）：
```text
Extract ONLY the chibi mage outfit torso, capelet, sleeves, hands, and legs/boots from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Cleanly inpaint the neck/shoulder area hidden behind the head and wand. Remove back hair, tail, head, hat, and wand completely.
```
3. **`head.png`**（异色瞳头部 + 丸子头 + 呆毛 + 猫耳）：
```text
Extract ONLY the chibi catgirl head, heterochromia face (left eye pink, right eye gold), front hair bangs, twin side buns, top ahoge, and cat ears from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Cleanly inpaint the top hair hidden under the hat. Remove witch hat, back long hair, tail, body, and wand completely.
```
4. **`hat.png`**（迷你尖顶魔法帽）：
```text
Extract ONLY the small tilted pointed starlight wizard hat from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Remove head, cat ears, hair, body, and wand completely.
```
5. **`wand.png`**（斜指左上角的星光魔杖）：
```text
Extract ONLY the starlight magic wand with its glowing star crystal tip pointing upper-left from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Cleanly inpaint the handle hidden behind the hand. Remove hands, body, head, hair, hat, and tail completely.
```

## 1.3 可选：3 张表情差分（上传 `head.png` 逐张生成）
1. **`head_blink.png`**（眨眼 / 15s 打盹）：
```text
Edit ONLY the eyes on this isolated chibi catgirl head so both eyes are gently closed in a peaceful blink/sleep expression with a soft smile. Keep EXACT 1:1 pixel alignment, cat ears, twin buns, ahoge, hair strands, and shading on the transparent canvas. DO NOT crop, scale, or shift anything.
```
2. **`head_happy.png`**（冲刺 / 连点星星眼，保留左粉右金异色瞳）：
```text
Edit ONLY the face expression on this isolated chibi catgirl head to excited sparkling starry heterochromia eyes (left eye pink-magenta, right eye golden amber) and a cheerful open cat-smile (:3). Keep EXACT 1:1 pixel alignment, cat ears, twin buns, ahoge, hair, and shading on the transparent canvas. DO NOT crop, scale, or shift anything.
```
3. **`head_cast.png`**（点击施法 / 长按拖拽专注脸，保留左粉右金异色瞳）：
```text
Edit ONLY the face expression on this isolated chibi catgirl head to a focused spell-casting look with determined glowing heterochromia eyes (left eye pink-magenta, right eye golden amber) and a small chanting 'o' mouth. Keep EXACT 1:1 pixel alignment, cat ears, twin buns, ahoge, hair, and shading on the transparent canvas. DO NOT crop, scale, or shift anything.
```

---

# 第二套：DeepSeek 网传「大肥鱼」人形（鲸鱼娘，`assets\fat_fish\`）

> **社区公认核心特征**：蓝色渐变长发 + 呆毛 + 头部两侧小蓝鲸鳍装饰 + **深蓝与纯白配色女仆装**（白蕾丝荷叶边围裙、女仆发带、白丝袜/玛丽珍鞋）+ 身后一条**圆滚滚软乎乎的深蓝色大鲸鱼尾巴** + 略带傲娇/软萌偷懒的神情。为完美适配替代光标的点击热点，手里握着一根斜指左上角的**蓝白鲸鱼水晶魔杖**。
> **物理映射**：圆滚滚大鲸尾 + 蓝长后发放进 `cloak.png`（移动鼠标时大鲸尾随惯性摆动），女仆头饰放 `hat.png`，傲娇小脸放 `head.png`，魔杖放 `wand.png`。

## 2.1 生成主立绘（保存为 `assets\fat_fish\base_mage.png`）
> **操作**：新开对话（如果你手头有喜欢的网传大肥鱼女仆参考图，也可以直接上传参考图再发下方 Prompt），开启 **1:1 比例 + 透明背景（Transparent PNG）**：

```text
2D anime cel-shaded chibi game sprite of the viral Chinese internet "DeepSeek Big Fat Fish" whale-girl maid personification (DeepSeek-chan), designed as an interactive Live2D desktop mouse cursor.
STRICT CHARACTER DESIGN (canonical community traits):
- Cute slightly tsundere yet soft anime whale-girl with flowing deep-blue to sky-blue gradient long hair, a bouncy top ahoge, small adorable blue whale fin ear ornaments on the sides of her head, and bright expressive sapphire-blue eyes with a cute smug/tsundere little smile.
- Wearing a classic deep-blue and crisp-white maid dress with frilly white apron, white lace maid headband (headpiece), white thigh-high socks, and dark blue Mary Jane shoes.
- A big, plump, squishy, rounded deep-blue whale tail curving out prominently behind her.
STRICT CURSOR COMPOSITION:
- Full-body 2-head-tall chibi proportions floating cleanly in the lower-right 65% of the 1:1 square canvas.
- Holding a sleek blue-and-white miniature whale-crystal magic wand diagonally toward the upper-left corner so the bright glowing cyan-gold star tip at the wand end sits clearly around 18%-22% from top and 18%-22% from left.
- Crisp dark anime outlines, vibrant cel shading readable at 128px cursor size, completely transparent background, ZERO drop shadow, ZERO floor, ZERO border, ZERO text, ZERO watermark.
```

## 2.2 上传 `base_mage.png` 拆为 5 层透明 PNG

### 单轮 5 层版（支持一次出多图时使用）
```text
Decompose this 2D chibi blue whale-girl maid sprite into 5 separate full-canvas registered transparent PNG layers for Live2D rigging.
CRITICAL RULE: DO NOT re-center, crop, or scale ANY layer; every output PNG MUST keep exact 1:1 pixel alignment with the input image and cleanly inpaint occluded areas behind overlapping parts.
Output 5 transparent PNG layers in this exact order:
1) cloak.png — ONLY the flowing blue gradient back hair AND the big plump rounded deep-blue whale tail behind her (cleanly inpainted behind the maid dress).
2) body.png — ONLY the deep-blue and white maid dress torso, white frilly apron, sleeves, hands, white socks, and shoes (WITHOUT head, maid headband, back hair, whale tail, or wand; cleanly inpainted neck/shoulders).
3) head.png — ONLY the chibi head, sapphire eyes, cute tsundere face, front blue hair bangs, top ahoge, and side whale-fin ear ornaments (WITHOUT white maid headband, back hair, whale tail, body, or wand; cleanly inpainted top hair under the headband).
4) hat.png — ONLY the frilly white lace maid headband headpiece.
5) wand.png — ONLY the blue-and-white whale-crystal magic wand pointing upper-left with its glowing star tip (cleanly inpainted handle behind the hand).
```

### 逐张提取版（每次只出 1 张时，均附带 `base_mage.png`）
1. **`cloak.png`**（蓝长后发 + 圆滚滚深蓝大鲸尾，移动时强弹簧甩尾）：
```text
Extract ONLY the flowing blue gradient back hair and the big plump rounded deep-blue whale tail from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Cleanly inpaint the hidden areas behind the maid dress. Remove body, head, whale-fin ear ornaments, maid headband, and wand completely.
```
2. **`body.png`**（深蓝白女仆装身体 + 围裙 + 手脚）：
```text
Extract ONLY the chibi deep-blue and white maid dress torso, frilly white apron, sleeves, hands, white socks, and shoes from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Cleanly inpaint the neck/shoulder area hidden behind the head and wand. Remove back hair, whale tail, head, maid headband, and wand completely.
```
3. **`head.png`**（蓝眸傲娇萌脸 + 蓝刘海 + 呆毛 + 鲸鱼小头鳍）：
```text
Extract ONLY the chibi whale-girl head, sapphire-blue eyes, cute tsundere face, front blue hair bangs, top ahoge, and small side whale-fin ear ornaments from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Cleanly inpaint the top hair hidden under the maid headband. Remove white lace maid headband, back long hair, whale tail, body, and wand completely.
```
4. **`hat.png`**（白色蕾丝女仆发带头饰）：
```text
Extract ONLY the frilly white lace maid headband headpiece from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Remove head, hair, whale-fin ornaments, body, tail, and wand completely.
```
5. **`wand.png`**（斜指左上角的蓝白鲸鱼水晶魔杖）：
```text
Extract ONLY the blue-and-white whale-crystal magic wand with its glowing star tip pointing upper-left from this reference image on a transparent PNG background. Keep EXACT 1:1 pixel alignment on the same 1:1 canvas (DO NOT crop, scale, or re-center). Cleanly inpaint the handle hidden behind the hand. Remove hands, body, head, hair, headband, and whale tail completely.
```

## 2.3 可选：3 张表情差分（上传 `head.png` 逐张生成）
1. **`head_blink.png`**（眨眼 / 15 秒摸鱼打盹睡觉脸）：
```text
Edit ONLY the face on this isolated chibi blue whale-girl head so both eyes are peacefully closed in a sleepy slacking-off nap expression with a relaxed tiny smile. Keep EXACT 1:1 pixel alignment, blue bangs, ahoge, side whale-fin ornaments, and shading on the transparent canvas. DO NOT crop, scale, or shift anything.
```
2. **`head_happy.png`**（冲刺 / 连点干饭星星眼）：
```text
Edit ONLY the face on this isolated chibi blue whale-girl head to excited sparkling starry sapphire eyes and a super happy cheerful smile (as if just fed delicious rice/tokens). Keep EXACT 1:1 pixel alignment, blue bangs, ahoge, side whale-fin ornaments, and shading on the transparent canvas. DO NOT crop, scale, or shift anything.
```
3. **`head_cast.png`**（点击施法 / 长按拖拽傲娇鼓腮认真脸）：
```text
Edit ONLY the face on this isolated chibi blue whale-girl head to a cute tsundere pouting/focused expression with puffed cheeks, determined bright blue eyes, and a tiny serious 'o' mouth. Keep EXACT 1:1 pixel alignment, blue bangs, ahoge, side whale-fin ornaments, and shading on the transparent canvas. DO NOT crop, scale, or shift anything.
```

---

# 打包与切换两套皮肤的命令

```powershell
# 打包并启动第一套：蓝紫异色瞳猫娘魔法师
.\target\release\gen_mage.exe --pack-only --out assets\cat_mage
.\target\release\mage_cursor.exe --skin assets\cat_mage

# 打包并启动第二套：DeepSeek 大肥鱼人形（鲸鱼娘女仆）
.\target\release\gen_mage.exe --pack-only --out assets\fat_fish
.\target\release\mage_cursor.exe --skin assets\fat_fish
```
