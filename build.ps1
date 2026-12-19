# Builds Phone Audio.exe, the installer, and installs it on this PC
$ErrorActionPreference = 'Stop'
$proj = $PSScriptRoot
Set-Location $proj
$env:Path += ";$env:USERPROFILE\.cargo\bin"
# share Phone Mirror's build folder when it sits next to this one (much faster builds), else use our own
if (-not $env:CARGO_TARGET_DIR) {
  $shared = Join-Path $proj '..\Phone Mirror\tauri\target'
  $env:CARGO_TARGET_DIR = if (Test-Path $shared) { (Resolve-Path $shared).Path } else { Join-Path $proj 'target' }
}
$ver = ((Get-Content -Raw tauri.conf.json) | ConvertFrom-Json).version
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
Copy-Item -Force "$env:CARGO_TARGET_DIR\release\phone-audio.exe" "stage\Phone Audio.exe"
& "$env:LOCALAPPDATA\KURU-build\InnoSetup\ISCC.exe" /Q "/DAppVer=$ver" installer.iss
if ($LASTEXITCODE -ne 0) { throw "installer build failed" }
$p = Start-Process -PassThru "dist\PhoneAudio-Setup.exe" -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/TASKS=desktopicon'; $p.WaitForExit()
"BUILD OK $ver"
