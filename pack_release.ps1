# [Tag: 打包 DeepSeek 大肥鱼替代光标独立分享包 (< 3 MB)]
param(
    [string]$SkinDir = "assets\fat_fish",
    [string]$OutRoot = "dist\DeepSeek大肥鱼光标",
    [string]$ZipPath = "dist\DeepSeek大肥鱼光标.zip",
    [int]$PackPngSize = 512
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

if (-not (Test-Path "target\release\mage_cursor.exe")) {
    throw "未找到 target\release\mage_cursor.exe，请先执行 cargo build --release"
}
if (-not (Test-Path (Join-Path $SkinDir "manifest.json"))) {
    throw "未找到 $SkinDir\manifest.json，请先执行 gen_mage.exe --pack-only --out $SkinDir"
}

# Clean output folder
if (Test-Path $OutRoot) { Remove-Item -Recurse -Force $OutRoot }
$dstSkin = Join-Path $OutRoot $SkinDir
New-Item -ItemType Directory -Force -Path $dstSkin | Out-Null

# 1. Copy standalone single-file exe
Copy-Item "target\release\mage_cursor.exe" (Join-Path $OutRoot "DeepSeek大肥鱼光标.exe") -Force

# 2. Copy manifest & high-quality downscale only referenced PNG layers to 512x512 RGBA
$manifest = Get-Content (Join-Path $SkinDir "manifest.json") -Raw -Encoding UTF8 | ConvertFrom-Json
$pngFiles = New-Object System.Collections.Generic.HashSet[string]
foreach ($layer in $manifest.layers) { [void]$pngFiles.Add($layer.file) }
if ($manifest.head_variants) {
    foreach ($prop in $manifest.head_variants.PSObject.Properties) {
        [void]$pngFiles.Add([string]$prop.Value)
    }
}
if ($manifest.body_variants) {
    foreach ($prop in $manifest.body_variants.PSObject.Properties) {
        [void]$pngFiles.Add([string]$prop.Value)
    }
}
if ($manifest.peek_poses) {
    foreach ($prop in $manifest.peek_poses.PSObject.Properties) {
        [void]$pngFiles.Add([string]$prop.Value)
    }
}

foreach ($fname in $pngFiles) {
    $src = Join-Path $SkinDir $fname
    $dst = Join-Path $dstSkin $fname
    if (-not (Test-Path $src)) { continue }

    $srcImg = [System.Drawing.Bitmap]::new((Resolve-Path $src).Path)
    $dstImg = [System.Drawing.Bitmap]::new($PackPngSize, $PackPngSize, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($dstImg)
    $g.Clear([System.Drawing.Color]::Transparent)
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
    $g.DrawImage($srcImg, 0, 0, $PackPngSize, $PackPngSize)
    $g.Dispose()
    $srcImg.Dispose()
    $dstImg.Save($dst, [System.Drawing.Imaging.ImageFormat]::Png)
    $dstImg.Dispose()
}

$manifest.canvas_size = $PackPngSize
$utf8NoBom = [System.Text.UTF8Encoding]::new($false)
[System.IO.File]::WriteAllText((Join-Path $dstSkin "manifest.json"), ($manifest | ConvertTo-Json -Depth 10), $utf8NoBom)

# 3. Create friendly double-click launchers & readme
@"
@echo off
cd /d "%~dp0"
start "" "DeepSeek大肥鱼光标.exe" --skin assets\fat_fish
"@ | Set-Content (Join-Path $OutRoot "启动大肥鱼光标.bat") -Encoding Default

@"
========================================================
   DeepSeek 大肥鱼 2D Live 替代光标（纯视觉无黑框版）
========================================================

【怎么启动】
直接双击「DeepSeek大肥鱼光标.exe」（或「启动大肥鱼光标.bat」）。
无黑框 CMD 后台，启动后在右下角任务栏托盘显示大肥鱼迷你头像。

【核心互动与扩展玩法】
1. 赛博敲饭盆与三阶功德进化：
   - 前 5 下轻敲：饭勺敲铁盆 + 功德/白饭/Token +1（写代码自动混入 Bug -1 / 代码 +1 / 编译必过！）
   - 第 6~9 下：大圆白眼 (O_O) → 左右眼角飙泪 → 河豚气鼓鼓红温！
   - 第 10 下：连跺 3 下脚 → 4.4倍高清铁盆糊脸砸屏 → 静默 3 秒转背赌气（再点回头吐舌「略略略！」）！
   - 功德里程碑：100 击解锁「24K 镀金铁盆」｜500 击解锁「赛博 RGB 霓虹幻彩盆」｜1000 击解锁「旋转金光佛轮」！

2. 五大趣味彩蛋与桌面物理剧场：
   - 经典本命梗「⚠ 服务器繁忙，请稍后再试」：极速打字/滚轮过载或系统转圈卡顿 2 秒触发冒烟宕机，敲一下铁盆即可物理重启！
   - 闲置窗口顶边溜达：鼠标静止满 45 秒自动跳上当前窗口标题栏（或任务栏顶边）散步、趴着偷看、梳头干饭；一动鼠标立刻受惊滑铲归位！
   - 一键抓拍「违规证件照」表情包 (Ctrl + Alt + P)：随时定格当下搞怪瞬间，自动盖上红色违规章并写入剪贴板，直接在微信/飞书 Ctrl+V 发送！
   - 甩鼠标防丢晕船 & 屏幕撞墙：左右快甩鼠标临时放大 1.4 倍并冒金星「晕船啦~」；高速冲撞屏幕边缘触发果冻挤压「咚！」。
   - 幼态变身与含鱼量日报：中键或画圈撸头变身小蓝鲸；托盘实时统计「今日含鱼量 XX%」搬砖日报；11:29 开饭 / 17:29 下班打卡倒计时。

【安全控制（任何时候绝不会弄丢鼠标）】
- 右键右下角大肥鱼托盘图标：查看含鱼量日报、切铁盆外观/金轮、一键抓拍证件照、安全退出
- Ctrl + Alt + M ：一键切回 Windows 原生鼠标 / 恢复大肥鱼
- Ctrl + Alt + K ：开启 / 关闭「赛博敲饭盆」模式
- Ctrl + Alt + P ：一键抓拍「违规证件照」写入剪贴板
- Ctrl + Alt + Q ：安全退出并自动还原 Windows 原生鼠标
"@ | Set-Content (Join-Path $OutRoot "玩法说明.txt") -Encoding UTF8

# 4. Create compact zip archive
if (Test-Path $ZipPath) { Remove-Item -Force $ZipPath }
Compress-Archive -Path $OutRoot -DestinationPath $ZipPath -CompressionLevel Optimal

$zipInfo = Get-Item $ZipPath
Write-Output ("独立包生成成功: {0} ({1} MB)" -f $zipInfo.FullName, [math]::Round($zipInfo.Length / 1MB, 2))
