param(
  [string]$Repository = $env:INKVAULT_REPOSITORY,
  [string]$Destination = $(if ($env:INKVAULT_INSTALL_DIR) { $env:INKVAULT_INSTALL_DIR } else { (Get-Location).Path }),
  [string]$Tag = $(if ($env:INKVAULT_RELEASE_TAG) { $env:INKVAULT_RELEASE_TAG } else { "latest" })
)
$ErrorActionPreference = "Stop"
if (-not $Repository) { throw "Set INKVAULT_REPOSITORY=owner/repository or pass -Repository owner/repository." }

$arch = switch ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()) {
  "X64" { "x86_64" }
  "Arm64" { "arm64" }
  default { throw "Unsupported architecture: $($_)" }
}
$asset = "InkVault-windows-$arch.zip"
$base = if ($Tag -eq "latest") { "https://github.com/$Repository/releases/latest/download" } else { "https://github.com/$Repository/releases/download/$Tag" }
$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("inkvault-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
  $archive = Join-Path $tmp $asset
  $checksum = "$archive.sha256"
  Invoke-WebRequest -UseBasicParsing "$base/$asset" -OutFile $archive
  Invoke-WebRequest -UseBasicParsing "$base/$asset.sha256" -OutFile $checksum
  $expected = ((Get-Content $checksum -Raw).Trim() -split '\s+')[0].ToLowerInvariant()
  $actual = (Get-FileHash -Algorithm SHA256 $archive).Hash.ToLowerInvariant()
  if ($actual -ne $expected) { throw "SHA-256 mismatch for $asset" }
  New-Item -ItemType Directory -Force -Path $Destination | Out-Null
  Expand-Archive -Force -Path $archive -DestinationPath $Destination
  Write-Host "Installed portable InkVault to $Destination\InkVault"
} finally {
  Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $tmp
}
