
$ErrorActionPreference = "Stop"

$root = $PSScriptRoot

$dllSource = Join-Path $root `
    "target\x86_64-pc-windows-gnullvm\release\olm_smoother.dll"

$repoPlugin = Join-Path $root `
    "krita-plugin\python\olm_smoother\olm_smoother.dll"

Write-Host "Building Krita DLL..." -ForegroundColor Cyan

Push-Location $root

try {
    cargo build --release -p olm-krita --target x86_64-pc-windows-gnullvm

    if ($LASTEXITCODE -ne 0) {
        throw "Krita DLL build failed."
    }
}
finally {
    Pop-Location
}

if (!(Test-Path $dllSource)) {
    throw "Built DLL not found: $dllSource"
}

New-Item -ItemType Directory -Force -Path (Split-Path $repoPlugin) | Out-Null

Write-Host "Copying DLL into repository plugin..." -ForegroundColor Cyan

Copy-Item $dllSource $repoPlugin -Force

Write-Host ""
Write-Host "Krita DLL built and copied successfully." -ForegroundColor Green
