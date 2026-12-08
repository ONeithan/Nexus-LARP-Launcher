param(
  [string]$OutDir = ""
)

$ErrorActionPreference = "Stop"

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$launcherDir = Split-Path -Parent $scriptDir
$repoRoot = Split-Path -Parent $launcherDir
$standaloneDir = Join-Path $launcherDir "standalone-exe"
$payloadZip = Join-Path $standaloneDir "payload.zip"

$tauriTargetDir = if ($env:CARGO_TARGET_DIR) {
  $env:CARGO_TARGET_DIR
} else {
  Join-Path $launcherDir "src-tauri\target"
}

$cfgToml = Join-Path $launcherDir "src-tauri\.cargo\config.toml"
if ((-not $env:CARGO_TARGET_DIR) -and (Test-Path -LiteralPath $cfgToml)) {
  $match = Select-String -LiteralPath $cfgToml -Pattern 'target-dir\s*=\s*"([^"]+)"' | Select-Object -First 1
  if ($match) {
    $tauriTargetDir = $match.Matches[0].Groups[1].Value -replace '/', '\'
  }
}

Write-Host "[1/3] Building Tauri release core (--no-bundle)..."
Push-Location $launcherDir
try {
  npm run tauri build -- --no-bundle
  if ($LASTEXITCODE -ne 0) { throw "tauri build failed with exit code $LASTEXITCODE" }
} finally {
  Pop-Location
}

$releaseDir = Join-Path $tauriTargetDir "release"
$coreExe = Join-Path $releaseDir "nexus-larp-launcher.exe"
$wv2Dll = Join-Path $releaseDir "WebView2Loader.dll"

if (-not (Test-Path -LiteralPath $coreExe)) { throw "Missing $coreExe" }
if (-not (Test-Path -LiteralPath $wv2Dll)) { throw "Missing $wv2Dll" }

Write-Host "[2/3] Packing compressed payload ($payloadZip)..."
if (Test-Path -LiteralPath $payloadZip) { Remove-Item -LiteralPath $payloadZip -Force }
Compress-Archive -Path $coreExe, $wv2Dll -DestinationPath $payloadZip -CompressionLevel Optimal

Write-Host "[3/3] Compiling standalone Nexus-LARP-Launcher.exe..."
Push-Location $standaloneDir
try {
  cargo build --release
  if ($LASTEXITCODE -ne 0) { throw "standalone cargo build failed with exit code $LASTEXITCODE" }
} finally {
  Pop-Location
}

$standaloneTargetDir = if ($env:CARGO_TARGET_DIR) {
  $env:CARGO_TARGET_DIR
} else {
  Join-Path $standaloneDir "target"
}
$builtExe = Join-Path $standaloneTargetDir "release\Nexus-LARP-Launcher.exe"

if (-not (Test-Path -LiteralPath $builtExe)) { throw "Missing $builtExe" }

if ($OutDir) {
  New-Item -ItemType Directory -Path $OutDir -Force | Out-Null
  $destExe = Join-Path $OutDir "Nexus-LARP-Launcher.exe"
  Copy-Item -LiteralPath $builtExe -Destination $destExe -Force
  Write-Host "Standalone exe copied to: $destExe"
} else {
  Write-Host "Standalone exe built at: $builtExe"
}
