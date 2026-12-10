param(
    [string]$Runtime = $env:NEXUS_OPTI_RUNTIME,
    [string]$VerifiedPackageDirectory
)
$ErrorActionPreference = 'Stop'
$bin = Join-Path (Resolve-Path -LiteralPath $Runtime).Path 'bin'
if (!(Test-Path -LiteralPath (Join-Path $bin 'larp.exe') -PathType Leaf)) { throw 'LARP bin not found.' }
$stage = Join-Path $bin ('.nexus-opti-' + [Guid]::NewGuid().ToString('N'))
$lockPath = Join-Path $bin '.nexus-opti-install.lock'
$lock = [IO.File]::Open($lockPath,'OpenOrCreate','ReadWrite','None')
$installed = [Collections.Generic.List[string]]::new()
function Get-VerifiedPackage($file, $uri, $digest) {
    if ($VerifiedPackageDirectory) {
        $archive = Join-Path $VerifiedPackageDirectory $file
    } else {
        $archive = Join-Path $stage $file
        $curl = Join-Path ([Environment]::SystemDirectory) 'curl.exe'
        & $curl --fail --location --silent --show-error --retry 2 --connect-timeout 15 --max-time 900 --output $archive $uri
        if ($LASTEXITCODE) { throw "Download failed: $file" }
    }
    $stream = [IO.File]::OpenRead($archive)
    $sha = [Security.Cryptography.SHA256]::Create()
    try { $actual = [BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-','') }
    finally { $stream.Dispose(); $sha.Dispose() }
    if ($actual -ne $digest) { throw "SHA-256: $file" }
    return $archive
}
function Test-GameClosed {
    if (Get-Process -Name larp,game_scarlett_master,doomsday -ErrorAction SilentlyContinue) {
        throw 'Feche o jogo antes de instalar o OptiScaler / Close the game before installing OptiScaler.'
    }
}
try {
    Test-GameClosed
    foreach ($name in 'OptiScaler','dxgi.dll','OptiScaler.ini') {
        if (Test-Path -LiteralPath (Join-Path $bin $name)) { throw "Instalação existente / Existing file: $name" }
    }
    [IO.Directory]::CreateDirectory($stage) | Out-Null
    $opti = Get-VerifiedPackage 'opti.7z' 'https://github.com/optiscaler/OptiScaler-nightly/releases/download/nightly-20261209/OptiScaler_v10.0.0-pre1_20261209_a00b7229.7z' '717750ef1c23dba7ce973deb406a1722ac6a4c2a4391a08af010ae038c6145cb'
    $sl = Get-VerifiedPackage 'sl.zip' 'https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip' '32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b'
    $tar = Join-Path ([Environment]::SystemDirectory) 'tar.exe'
    & $tar -xf $opti -C $stage OptiScaler OptiScaler.ini OptiScaler.dll Licenses
    if ($LASTEXITCODE) { throw 'OptiScaler extraction failed.' }
    & $tar -xf $sl -C $stage --include 'bin/x64/*.dll' --include 'bin/x64/*.txt' --exclude 'bin/x64/*/*'
    if ($LASTEXITCODE) { throw 'Streamline extraction failed.' }
    $package = Join-Path $stage 'OptiScaler'
    [IO.Directory]::Move((Join-Path $stage 'Licenses'),(Join-Path $package 'Licenses'))
    Move-Item -LiteralPath (Join-Path $stage 'bin/x64') -Destination (Join-Path $package 'streamline')
    foreach ($name in 'libxess_fg.dll','libxell.dll','streamline/sl.interposer.dll','streamline/nvngx_dlss.dll','streamline/nvngx_dlssg.dll') {
        if (!(Test-Path -LiteralPath (Join-Path $package $name) -PathType Leaf)) { throw "Missing component: $name" }
    }
    $ini = Join-Path $stage 'OptiScaler.ini'
    $section = ''
    $settings = @{'Upscalers/Dx12Upscaler'='auto';'FrameGen/Enabled'='true';'FrameGen/FGInput'='upscaler';'FrameGen/FGOutput'='xefg';'Libraries/NvngxDlssPath'='.\OptiScaler\streamline';'Menu/OverlayMenu'='true'}
    $lines = [IO.File]::ReadAllLines($ini)
    for ($i = 0; $i -lt $lines.Length; $i++) {
        if ($lines[$i] -match '^\s*\[([^\]]+)\]') { $section = $matches[1] }
        elseif ($lines[$i] -match '^\s*(\w+)\s*=') {
            $key = $matches[1]
            $qualified = "$section/$key"
            if ($settings.ContainsKey($qualified)) {
                $lines[$i] = "$key = " + $settings[$qualified]
                $settings.Remove($qualified)
            }
        }
    }
    if ($settings.Count) { throw 'Unexpected OptiScaler.ini schema.' }
    [IO.File]::WriteAllLines($ini, $lines, [Text.UTF8Encoding]::new($false))
    Rename-Item -LiteralPath (Join-Path $stage 'OptiScaler.dll') -NewName 'dxgi.dll'
    Test-GameClosed
    foreach ($name in 'OptiScaler','OptiScaler.ini','dxgi.dll') {
        $dest = Join-Path $bin $name
        if ($name -eq 'OptiScaler') { [IO.Directory]::Move($package,$dest) }
        else { [IO.File]::Move((Join-Path $stage $name),$dest) }
        $installed.Add($dest)
    }
} catch {
    foreach ($path in $installed) {
        if ([IO.Path]::GetDirectoryName($path) -ne $bin) { throw 'Unexpected installation path.' }
        Remove-Item -LiteralPath $path -Recurse -Force
    }
    throw
} finally {
    if ((Split-Path -Parent $stage) -eq $bin -and (Test-Path -LiteralPath $stage)) { Remove-Item -LiteralPath $stage -Recurse -Force }
    $lock.Dispose()
    Remove-Item -LiteralPath $lockPath -Force -ErrorAction SilentlyContinue
}
