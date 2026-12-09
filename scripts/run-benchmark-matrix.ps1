<#
.SYNOPSIS
    Analisador reproduzível de logs do LARP e CSVs do PresentMon para matriz de benchmarks A/B.
.DESCRIPTION
    Lê logs de sessão (`play*.log`) e CSVs opcionais do PresentMon sem alterar saves ou configurações
    do usuário, gerando relatório comparativo em Markdown + JSON com FPS base, percentis de frametime,
    recusas do pager, uso de VRAM e estatísticas de GPU/CPU.
#>
param(
    [Parameter(Mandatory = $false)]
    [string]$LogDir = ".\bench_logs",

    [Parameter(Mandatory = $false)]
    [string]$PresentMonDir = "",

    [Parameter(Mandatory = $false)]
    [string]$OutMarkdown = ".\BENCHMARK_RESULTS.md",

    [Parameter(Mandatory = $false)]
    [string]$OutJson = ""
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Get-Percentile {
    param([double[]]$SortedValues, [double]$Pct)
    if ($null -eq $SortedValues -or $SortedValues.Count -eq 0) { return $null }
    $idx = [int][Math]::Floor(($SortedValues.Count - 1) * ($Pct / 100.0))
    if ($idx -lt 0) { $idx = 0 }
    if ($idx -ge $SortedValues.Count) { $idx = $SortedValues.Count - 1 }
    return [Math]::Round($SortedValues[$idx], 2)
}

function Parse-LarpPlayLog {
    param([string]$Path)

    $lines = Get-Content -Path $Path -Encoding UTF8 -ErrorAction Stop
    $fpsSamples = New-Object System.Collections.Generic.List[double]
    $frameMsSamples = New-Object System.Collections.Generic.List[double]
    $prepMsSamples = New-Object System.Collections.Generic.List[double]
    $gpuBusySamples = New-Object System.Collections.Generic.List[double]
    $vramMbSamples = New-Object System.Collections.Generic.List[double]
    $maxRefusals = 0
    $streamPoolMb = $null
    $swapChainRes = ""
    $renderRes = ""
    $cardTimesActive = $false

    foreach ($line in $lines) {
        if ($line -match 'LARP_CARD_TIMES\s*=\s*1' -or $line -match 'between lists') {
            $cardTimesActive = $true
        }
        if ($line -match 'stream[_ ]budget[^\d]*(\d+)\s*MB' -or $line -match 'pager.*limit[^\d]*(\d+(?:\.\d+)?)\s*MB') {
            $streamPoolMb = [double]$Matches[1]
        }
        if ($line -match 'in use\s+\d+(?:\.\d+)?\s*/\s*(\d+(?:\.\d+)?)\s*MB') {
            $streamPoolMb = [double]$Matches[1]
        }
        if ($line -match '(\d+)\s+refusals') {
            $r = [int64]$Matches[1]
            if ($r -gt $maxRefusals) { $maxRefusals = $r }
        }
        if ($line -match 'render\s*=\s*(\d+x\d+)') {
            $renderRes = $Matches[1]
        }
        if ($line -match 'output\s*=\s*(\d+x\d+)' -or $line -match 'swap chain\s+(\d+x\d+)') {
            $swapChainRes = $Matches[1]
        }
        if ($line -match '(\d+(?:\.\d+)?)\s*fps\s*\((\d+(?:\.\d+)?)\s*ms') {
            $fpsSamples.Add([double]$Matches[1])
            $frameMsSamples.Add([double]$Matches[2])
        }
        if ($line -match 'preparing\s+(\d+(?:\.\d+)?)\s*ms') {
            $prepMsSamples.Add([double]$Matches[1])
        }
        if ($line -match 'GPU\s+(\d+(?:\.\d+)?)%') {
            $gpuBusySamples.Add([double]$Matches[1])
        }
        if ($line -match 'VRAM[^\d]*(\d+(?:\.\d+)?)\s*MB') {
            $vramMbSamples.Add([double]$Matches[1])
        }
    }

    $sortedMs = @($frameMsSamples | Sort-Object)
    $sortedFps = @($fpsSamples | Sort-Object)
    $avgFps = if ($fpsSamples.Count -gt 0) { [Math]::Round(($fpsSamples | Measure-Object -Average).Average, 2) } else { $null }
    $avgPrep = if ($prepMsSamples.Count -gt 0) { [Math]::Round(($prepMsSamples | Measure-Object -Average).Average, 2) } else { $null }
    $avgGpu = if ($gpuBusySamples.Count -gt 0) { [Math]::Round(($gpuBusySamples | Measure-Object -Average).Average, 1) } else { $null }
    $maxVram = if ($vramMbSamples.Count -gt 0) { [Math]::Round(($vramMbSamples | Measure-Object -Maximum).Maximum, 0) } else { $null }

    return [PSCustomObject]@{
        File            = [System.IO.Path]::GetFileName($Path)
        Samples         = $fpsSamples.Count
        CardTimesMode   = $cardTimesActive
        RenderRes       = if ($renderRes) { $renderRes } else { "n/a" }
        SwapChainRes    = if ($swapChainRes) { $swapChainRes } else { "n/a" }
        StreamBudgetMb  = $streamPoolMb
        MaxPagerRefusal = $maxRefusals
        AvgBaseFps      = $avgFps
        Fps1PctLow      = if ($sortedFps.Count -gt 0) { Get-Percentile -SortedValues $sortedFps -Pct 1.0 } else { $null }
        Fps01PctLow     = if ($sortedFps.Count -gt 0) { Get-Percentile -SortedValues $sortedFps -Pct 0.1 } else { $null }
        FrametimeP50Ms  = Get-Percentile -SortedValues $sortedMs -Pct 50.0
        FrametimeP95Ms  = Get-Percentile -SortedValues $sortedMs -Pct 95.0
        FrametimeP99Ms  = Get-Percentile -SortedValues $sortedMs -Pct 99.0
        AvgPrepMs       = $avgPrep
        AvgGpuBusyPct   = $avgGpu
        PeakVramMb      = $maxVram
    }
}

function Parse-PresentMonCsv {
    param([string]$Path)

    $rows = Import-Csv -Path $Path -ErrorAction Stop
    $msList = New-Object System.Collections.Generic.List[double]
    $gpuBusyList = New-Object System.Collections.Generic.List[double]

    foreach ($row in $rows) {
        if ($row.PSObject.Properties.Match('MsBetweenPresents').Count -gt 0 -and $row.MsBetweenPresents) {
            [double]$val = 0
            if ([double]::TryParse($row.MsBetweenPresents, [ref]$val) -and $val -gt 0) {
                $msList.Add($val)
            }
        } elseif ($row.PSObject.Properties.Match('FrameTime').Count -gt 0 -and $row.FrameTime) {
            [double]$val = 0
            if ([double]::TryParse($row.FrameTime, [ref]$val) -and $val -gt 0) {
                $msList.Add($val)
            }
        }
        if ($row.PSObject.Properties.Match('MsGPUBusy').Count -gt 0 -and $row.MsGPUBusy) {
            [double]$gval = 0
            if ([double]::TryParse($row.MsGPUBusy, [ref]$gval) -and $gval -ge 0) {
                $gpuBusyList.Add($gval)
            }
        }
    }

    if ($msList.Count -eq 0) { return $null }
    $sortedMs = @($msList | Sort-Object)
    $avgMs = ($msList | Measure-Object -Average).Average
    $avgFps = if ($avgMs -gt 0) { [Math]::Round(1000.0 / $avgMs, 2) } else { $null }
    $p99Ms = Get-Percentile -SortedValues $sortedMs -Pct 99.0
    $p999Ms = Get-Percentile -SortedValues $sortedMs -Pct 99.9

    return [PSCustomObject]@{
        File            = [System.IO.Path]::GetFileName($Path)
        Frames          = $msList.Count
        AvgFps          = $avgFps
        Fps1PctLow      = if ($p99Ms -and $p99Ms -gt 0) { [Math]::Round(1000.0 / $p99Ms, 2) } else { $null }
        Fps01PctLow     = if ($p999Ms -and $p999Ms -gt 0) { [Math]::Round(1000.0 / $p999Ms, 2) } else { $null }
        FrametimeP50Ms  = Get-Percentile -SortedValues $sortedMs -Pct 50.0
        FrametimeP95Ms  = Get-Percentile -SortedValues $sortedMs -Pct 95.0
        FrametimeP99Ms  = $p99Ms
        AvgGpuBusyMs    = if ($gpuBusyList.Count -gt 0) { [Math]::Round(($gpuBusyList | Measure-Object -Average).Average, 2) } else { $null }
    }
}

$results = @()
if (Test-Path $LogDir) {
    $logs = Get-ChildItem -Path $LogDir -Filter "*.log" -File | Sort-Object Name
    foreach ($f in $logs) {
        $results += Parse-LarpPlayLog -Path $f.FullName
    }
}

$pmResults = @()
if ($PresentMonDir -and (Test-Path $PresentMonDir)) {
    $csvs = Get-ChildItem -Path $PresentMonDir -Filter "*.csv" -File | Sort-Object Name
    foreach ($c in $csvs) {
        $parsed = Parse-PresentMonCsv -Path $c.FullName
        if ($null -ne $parsed) { $pmResults += $parsed }
    }
}

$sb = New-Object System.Text.StringBuilder
[void]$sb.AppendLine("# Resultados da Matriz de Benchmark A/B")
[void]$sb.AppendLine("")
[void]$sb.AppendLine("Gerado em: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')")
[void]$sb.AppendLine("")

if ($results.Count -eq 0) {
    [void]$sb.AppendLine("> Nenhum arquivo ``.log`` encontrado em ``$LogDir``. Capture logs seguindo ``docs/BENCHMARK_PROTOCOL_V11.md`` antes de executar este script.")
} else {
    [void]$sb.AppendLine("## Logs LARP Analisados (``$LogDir``)")
    [void]$sb.AppendLine("")
    [void]$sb.AppendLine("| Arquivo | CardTimes | Render -> Swap | Pool MB | Max Recusas Pager | Avg FPS | 1% Low | P50 ms | P95 ms | P99 ms | Prep CPU ms | GPU Busy % | Pico VRAM MB |")
    [void]$sb.AppendLine("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    foreach ($r in $results) {
        $ct = if ($r.CardTimesMode) { "SIM (diag)" } else { "Não" }
        [void]$sb.AppendLine("| $($r.File) | $ct | $($r.RenderRes) -> $($r.SwapChainRes) | $($r.StreamBudgetMb) | $($r.MaxPagerRefusal) | $($r.AvgBaseFps) | $($r.Fps1PctLow) | $($r.FrametimeP50Ms) | $($r.FrametimeP95Ms) | $($r.FrametimeP99Ms) | $($r.AvgPrepMs) | $($r.AvgGpuBusyPct) | $($r.PeakVramMb) |")
    }
}

if ($pmResults.Count -gt 0) {
    [void]$sb.AppendLine("")
    [void]$sb.AppendLine("## Capturas PresentMon CLI (``$PresentMonDir``)")
    [void]$sb.AppendLine("")
    [void]$sb.AppendLine("| Arquivo | Frames | Avg FPS | 1% Low | 0.1% Low | P50 ms | P95 ms | P99 ms | Avg GPU Busy ms |")
    [void]$sb.AppendLine("|---|---|---|---|---|---|---|---|---|")
    foreach ($p in $pmResults) {
        [void]$sb.AppendLine("| $($p.File) | $($p.Frames) | $($p.AvgFps) | $($p.Fps1PctLow) | $($p.Fps01PctLow) | $($p.FrametimeP50Ms) | $($p.FrametimeP95Ms) | $($p.FrametimeP99Ms) | $($p.AvgGpuBusyMs) |")
    }
}

$outParent = [System.IO.Path]::GetDirectoryName([System.IO.Path]::GetFullPath($OutMarkdown))
if ($outParent -and -not (Test-Path $outParent)) {
    New-Item -ItemType Directory -Path $outParent -Force | Out-Null
}
Set-Content -Path $OutMarkdown -Value $sb.ToString() -Encoding UTF8

if ($OutJson) {
    $payload = [PSCustomObject]@{
        generated_at = (Get-Date).ToString("o")
        larp_logs    = $results
        presentmon   = $pmResults
    } | ConvertTo-Json -Depth 5
    Set-Content -Path $OutJson -Value $payload -Encoding UTF8
}

Write-Output "Benchmark summary written to $OutMarkdown (logs=$($results.Count), presentmon=$($pmResults.Count))."
