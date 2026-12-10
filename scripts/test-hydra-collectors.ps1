param([string]$PresentMon = "E:\Nexus-LARP\toolchain\presentmon\PresentMon-2.6.1-x64.exe")
$ErrorActionPreference = "Stop"
$output = Join-Path $env:TEMP ("hydra-preflight-" + [guid]::NewGuid() + ".csv")
try {
    if (!(Test-Path -LiteralPath $PresentMon)) { throw "PresentMon ausente." }
    $gpu = & nvidia-smi --query-gpu=utilization.gpu,temperature.gpu --format=csv,noheader,nounits
    if ($LASTEXITCODE -or !($gpu -match '[0-9]+,\s*[0-9]+')) { throw "NVIDIA-SMI sem amostra válida." }
    & $PresentMon --session_name ("HydraProbe" + $PID) --timed 5 --terminate_after_timed --output_file $output
    if ($LASTEXITCODE -or !(Test-Path -LiteralPath $output)) { throw "ETW não gerou arquivo. Confira as permissões de Performance Log Users." }
    $valid = @(Import-Csv -LiteralPath $output | Where-Object { $_.ProcessID -match '^[1-9][0-9]*$' })
    if ($valid.Count -lt 2) { throw "ETW iniciou sem amostras suficientes de apresentação do desktop." }
    Write-Output "Preflight aprovado: $($valid.Count) apresentações de desktop e uma leitura NVIDIA."
} finally {
    if (Test-Path -LiteralPath $output) { Remove-Item -LiteralPath $output }
}
