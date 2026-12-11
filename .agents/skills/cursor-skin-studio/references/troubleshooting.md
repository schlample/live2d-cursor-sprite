# 实战排错与防坑指南

## 1. `image-generator` 输出格式与路径陷阱
- **不透明纯白底 & `.jpg` 扩展名**：内置 `image-generator` 调用 Banana 3 时会输出无 Alpha 通道的纯白底 `#FFFFFF` `.jpg` 或 `.png`，绝不能直接跳过 `skin_prep.exe` 交给 `gen_mage --pack-only`（`gen_mage` 只清理 `alpha < 16`，不负责去白底）。
- **子代理汇报路径偏差**：子代理偶尔会在回复文本里误把路径写成本身子会话的 `brain/<subagent-id>/...`，而真实生成文件始终保存在**主对话**的 `brain/<main-conversation-id>/` 下。归档脚本如遇路径不存在，直接在主对话 artifact 目录按文件名通配符查找即可。

## 2. 去背与内洞清理（`skin_prep.exe`）
- **为什么用纯白底而不是绿幕**：二次元浅色/渐变发丝在绿幕下极易产生难以清除的绿色反光溢色；纯白底配合闭合深色勾线 + 四边 Flood-Fill + 2 轮抗锯齿反白晕（`-defringe 2`）边缘最干净。
- **封闭背景内洞（如双手叉腰腋下三角区 vs 白色系角色白袜）**：`skin_prep.exe` 已内置严格死白内洞清理（像素 `>=252`、连通域均值 `>=253.5`、面积 `>=140px`、3px 暗轮廓占比 `>=68%`），并自动对 `head_bonk` / `head_panic` 豁免。实测既能保护白发/白裙/小白袜角色（如 `dragon_girl`）零误抠，也能清理大块纯白背景孔洞。
- **白色/浅色系角色防漏水**：白发、白角、白裙角色必须在 Prompt 中强制写明 `continuous dark outer outlines (NO broken outlines or white fade-out edges)`，确保外部 Flood-Fill 遇到闭合深色线稿即止。
- 若某角色拥有纯白服饰紧贴深色粗线导致被误抠，可针对该单文件执行关闭内洞模式的单图重处理：
  ```powershell
  .\.agents\skills\cursor-skin-studio\scripts\skin_prep.exe -file "assets\<skin>\raw\xxx.jpg" -file-out "assets\<skin>\xxx.png" -size 1024 -tol 20 -defringe 2 -cut-holes=false
  ```
- 如需修改或重编 `skin_prep.exe`（需 Go 1.24+）：
  ```powershell
  Push-Location ".agents\skills\cursor-skin-studio\scripts\skin_prep"
  go build -o "..\skin_prep.exe" .
  Pop-Location
  ```

## 3. 异色瞳与单侧发饰左右反转
- 永远不要只写 `left eye pink, right eye gold`（模型容易混淆“角色自身左眼”与“画面左侧眼睛”）。
- 必须在所有含面部的 Prompt 中统一写明 **`viewer's left eye <A>, viewer's right eye <B>`**，并在 `_sheet_all.png` 终检时逐格核对。

## 4. 四帧走路防抖动
- 切勿一次性把 `walk_side_1..4` 全部直接从 `base.png` 并行生成（四张图的头身缩放和脚底 Y 坐标会各自漂移，走起来上下乱跳）。
- 必须先出 `walk_side_1` 并确认其 Y 轴脚底基线（`bbox.maxY` 约在 `940~955` @ 1024px），再把 `walk_side_1` 作为共同锚点并行生成 `walk_side_2~4`。

## 5. 并发限流与 503 容量上限
- Banana 3（`image-generator`）同时发起超过 15~20 路并发时极易触发 `HTTP 503: No capacity available`。
- 始终将单批并发控制在 **5~6 路**，等当前批次全部收敛后再发下一批。

## 6. `gen_mage --pack-only` 皮肤名与预览图
- 打包时务必携带 `--name "<中文展示名>"`，否则非 `fat_fish` 目录会自动按目录名生成默认名。
- `gen_mage --pack-only` 会自动调用 Rust 真实渲染管线生成 4 张 `_preview_*.png`，务必用 `read_file` 肉眼确认铁盆高度、饭勺敲击点与左上角迷你箭头是否协调。
