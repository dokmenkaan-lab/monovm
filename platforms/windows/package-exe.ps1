$ErrorActionPreference = "Stop"
$RootDir = Resolve-Path "$PSScriptRoot\..\.."
$DistDir = Join-Path $RootDir "dist"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

Write-Host "==> Building monovm.exe for Windows"
cargo build --manifest-path "$RootDir\Cargo.toml" --release --bin monovm

if (Get-Command makensis -ErrorAction SilentlyContinue) {
    Write-Host "==> Building NSIS installer monovm-windows-x86_64.exe"
    makensis "$PSScriptRoot\installer.nsi"
} else {
    Write-Host "==> NSIS not found; copying standalone monovm-windows-x86_64.exe"
    Copy-Item "$RootDir\target\release\monovm.exe" "$DistDir\monovm-windows-x86_64.exe" -Force
}
