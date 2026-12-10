# Build Butt.clap and Butt.vst3 for Windows (x86_64) into target\bundled-butt.
# The editor is drawn in Rust (egui), so there is no web page to build first.
#
#   crates\butt-plugin\windows\build.ps1            build only
#   crates\butt-plugin\windows\build.ps1 -Install   build, then copy into your user plugin folders
param([switch]$Install)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..\..")

cargo build --release -p butt-plugin
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

$dll = "target\release\butt_plugin.dll"
if (-not (Test-Path $dll)) { throw "missing $dll" }

$out = "target\bundled-butt"
Remove-Item -Recurse -Force $out -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force "$out\Butt.vst3\Contents\x86_64-win" | Out-Null

Copy-Item $dll "$out\Butt.clap"
Copy-Item $dll "$out\Butt.vst3\Contents\x86_64-win\Butt.vst3"
Write-Host "built $out"

if ($Install) {
    $clapDir = Join-Path $env:LOCALAPPDATA "Programs\Common\CLAP"
    $vst3Dir = Join-Path $env:LOCALAPPDATA "Programs\Common\VST3"
    New-Item -ItemType Directory -Force $clapDir, $vst3Dir | Out-Null
    Copy-Item "$out\Butt.clap" $clapDir -Force
    Remove-Item -Recurse -Force "$vst3Dir\Butt.vst3" -ErrorAction SilentlyContinue
    Copy-Item "$out\Butt.vst3" $vst3Dir -Recurse -Force
    Write-Host "installed into $clapDir and $vst3Dir"
    Write-Host "Rescan plugins in your DAW."
}

