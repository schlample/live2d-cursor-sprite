# [Tag: 打包三合一单文件桌宠光标可执行程序]
param(
    [string]$OutExe = "dist\桌宠光标_三合一单文件版.exe",
    [switch]$Rebuild
)

$ErrorActionPreference = "Stop"

if ($Rebuild -or -not (Test-Path "target\release\mage_cursor.exe")) {
    cargo build --release --bin mage_cursor --features embed-all-skins
    if ($LASTEXITCODE -ne 0) { throw "cargo build 失败" }
}

$outDir = Split-Path -Parent $OutExe
if ($outDir) {
    New-Item -ItemType Directory -Force -Path $outDir | Out-Null
}

Copy-Item "target\release\mage_cursor.exe" $OutExe -Force

$info = Get-Item $OutExe
Write-Output ("三合一单文件版已生成: {0} ({1} MB)" -f $info.FullName, [math]::Round($info.Length / 1MB, 2))
