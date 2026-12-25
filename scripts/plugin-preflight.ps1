param([switch]$Fix)
$ErrorActionPreference = "Stop"
$Toolchain = "1.100.0"
$Target = "wasm32-wasip2"

if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) {
  Write-Error "rustup is required. Install with: winget install --id Rustlang.Rustup -e"
}

$toolchains = rustup toolchain list
if (-not ($toolchains | Select-String -Pattern "^$([regex]::Escape($Toolchain))(-|\s)")) {
  if (-not $Fix) { Write-Error "Rust $Toolchain is missing. Fix: rustup toolchain install $Toolchain --profile minimal" }
  rustup toolchain install $Toolchain --profile minimal
}

$targets = rustup target list --toolchain $Toolchain --installed
if ($targets -notcontains $Target) {
  if (-not $Fix) { Write-Error "Target $Target is missing. Fix: rustup target add $Target --toolchain $Toolchain" }
  rustup target add $Target --toolchain $Toolchain
}

$cargo = rustup which cargo --toolchain $Toolchain
$rustc = rustup which rustc --toolchain $Toolchain
Write-Host "Plugin toolchain OK"
Write-Host "  cargo: $cargo"
Write-Host "  rustc: $rustc"
Write-Host "  target: $Target (installed)"
rustup run $Toolchain rustc --version
rustup run $Toolchain cargo --version
