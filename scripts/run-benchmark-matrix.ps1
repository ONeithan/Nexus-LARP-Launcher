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
    $idx = [int][Math]::Ceiling($SortedValues.Count * $Pct / 100.0) - 1
    if ($idx -lt 0) { $idx = 0 }
    if ($idx -ge $SortedValues.Count) { $idx = $SortedValues.Count - 1 }
    return [Math]::Round($SortedValues[$idx], 2)
}

function Parse-LarpPlayLog {
    param([string]$Path)

    $sources = @($Path)
    if (Test-Path -LiteralPath "$Path.err" -PathType Leaf) { $sources += "$Path.err" }
    $lines = Get-Content -LiteralPath $sources -Encoding UTF8 -ErrorAction Stop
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

    $pipelineStart = $null
    $pipelineWorkers = $null
    $pipelineRuns = [Collections.Generic.List[object]]::new()
    $engine = $null
    $xeFgActivated = $false
    $minHeadroom = $null
    $peakShared = $null
    $gpuWaitSamples = New-Object System.Collections.Generic.List[double]
    foreach ($rawLine in $lines) {
        $line = $rawLine -replace '\x1b\[[0-9;]*m',''
        if ($line -match '^(?<ts>\S+).*host pipeline workers: started workers=(?<n>\d+)') {
            $pipelineStart = [DateTimeOffset]::Parse($Matches.ts, [cultureinfo]::InvariantCulture)
            $pipelineWorkers = [int]$Matches.n
        }
        if ($line -match '^(?<ts>\S+).*pipelines: every queued one is made') {
            $end = [DateTimeOffset]::Parse($Matches.ts, [cultureinfo]::InvariantCulture)
            $pipeline = [ordered]@{ Workers = $pipelineWorkers; StartToReadySeconds = $null }
            if ($null -ne $pipelineStart -and $end -ge $pipelineStart) {
                $pipeline.StartToReadySeconds = [math]::Round(($end - $pipelineStart).TotalSeconds, 3)
            }
            foreach ($pair in [regex]::Matches($line, '(?<key>[a-z_]+)=(?<value>\d+(?:\.\d+)?)')) {
                $pipeline[$pair.Groups['key'].Value] = [double]::Parse($pair.Groups['value'].Value, [cultureinfo]::InvariantCulture)
            }
            $pipelineRuns.Add($pipeline)
            $pipelineStart = $null
            $pipelineWorkers = $null
        }
        if ($line -match 'larp build (\S+)') { $engine = $Matches[1] }
        if ($line -match 'XeFG_Dx12::Activate SetEnabled: true, result: XEFG_SWAPCHAIN_RESULT_SUCCESS') { $xeFgActivated = $true }
        if ($line -match "card's own in use (\d+) MB of a budget of (\d+) MB.*shared with the card in use (\d+) MB") {
            $headroom = [int]$Matches[2] - [int]$Matches[1]
            if ($null -eq $minHeadroom -or $headroom -lt $minHeadroom) { $minHeadroom = $headroom }
            if ($null -eq $peakShared -or [int]$Matches[3] -gt $peakShared) { $peakShared = [int]$Matches[3] }
            $vramMbSamples.Add([double]$Matches[1])
        }
        if ($line -match 'in use [\d.]+ MB of a ([\d.]+) MB budget') { $streamPoolMb = [double]$Matches[1] }
        if ($line -match '([\d.]+) ms on the GPU') { $gpuWaitSamples.Add([double]$Matches[1]) }
        if ($line -match '([\d.]+) ms preparing') { $prepMsSamples.Add([double]$Matches[1]) }
        if ($line -match 'the card about (\d+)% busy') { $gpuBusySamples.Add([double]$Matches[1]) }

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
        if ($line -match '(\d+(?:\.\d+)?)\s*fps\s*(?:,\s*|\()(\d+(?:\.\d+)?)\s*ms') {
            $fpsSamples.Add([double]$Matches[1])
            $frameMsSamples.Add([double]$Matches[2])
        }
        if ($line -match 'preparing\s+(\d+(?:\.\d+)?)\s*ms') {
            $prepMsSamples.Add([double]$Matches[1])
        }
        if ($line -match 'GPU\s+(\d+(?:\.\d+)?)%') {
            $gpuBusySamples.Add([double]$Matches[1])
        }
        if ($line -match 'VRAM (?:usage|used)[^\d]*(\d+(?:\.\d+)?)\s*MB') {
            $vramMbSamples.Add([double]$Matches[1])
        }
    }

    $sortedMs = @($frameMsSamples | Sort-Object)

    $avgFps = if ($fpsSamples.Count -gt 0) { [Math]::Round(($fpsSamples | Measure-Object -Average).Average, 2) } else { $null }
    $avgPrep = if ($prepMsSamples.Count -gt 0) { [Math]::Round(($prepMsSamples | Measure-Object -Average).Average, 2) } else { $null }
    $avgGpu = if ($gpuBusySamples.Count -gt 0) { [Math]::Round(($gpuBusySamples | Measure-Object -Average).Average, 1) } else { $null }
    $maxVram = if ($vramMbSamples.Count -gt 0) { [Math]::Round(($vramMbSamples | Measure-Object -Maximum).Maximum, 0) } else { $null }

    return [PSCustomObject]@{
        File            = [System.IO.Path]::GetFileName($Path)
        PipelineRuns    = $pipelineRuns.ToArray()
        Engine          = $engine
        XeFgActivationObserved = $xeFgActivated
        MinimumLocalHeadroomMb = $minHeadroom
        PeakSharedMb = $peakShared
        AvgGpuTimeMs = if ($gpuWaitSamples.Count) { [Math]::Round(($gpuWaitSamples | Measure-Object -Average).Average,2) } else { $null }
        Samples         = $fpsSamples.Count
        CardTimesMode   = $cardTimesActive
        RenderRes       = if ($renderRes) { $renderRes } else { "n/a" }
        SwapChainRes    = if ($swapChainRes) { $swapChainRes } else { "n/a" }
        StreamBudgetMb  = $streamPoolMb
        MaxPagerRefusal = $maxRefusals
        AvgBaseFps      = $avgFps
        # LARP reports intervals averaging many frames. A frame-level low requires capture data.
        Fps1PctLow      = $null
        Fps01PctLow     = $null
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

    $apps = @($rows | Where-Object { $_.PSObject.Properties['Application'] } | ForEach-Object Application | Sort-Object -Unique)
    if ($apps.Count -gt 1) { throw "Capture com múltiplos aplicativos em $Path. Filtre a captura pelo processo da sessão." }
    foreach ($row in $rows) {
        if ($row.PSObject.Properties.Match('MsBetweenPresents').Count -gt 0 -and $row.MsBetweenPresents) {
            [double]$val = 0
            if ([double]::TryParse($row.MsBetweenPresents, [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$val) -and $val -gt 0) {
                $msList.Add($val)
            }
        } elseif ($row.PSObject.Properties.Match('FrameTime').Count -gt 0 -and $row.FrameTime) {
            [double]$val = 0
            if ([double]::TryParse($row.FrameTime, [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$val) -and $val -gt 0) {
                $msList.Add($val)
            }
        }
        if ($row.PSObject.Properties.Match('MsGPUBusy').Count -gt 0 -and $row.MsGPUBusy) {
            [double]$gval = 0
            if ([double]::TryParse($row.MsGPUBusy, [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$gval) -and $gval -ge 0) {
                $gpuBusyList.Add($gval)
            }
        }
    }

    if ($msList.Count -eq 0) { return $null }
    $sortedMs = @($msList | Sort-Object)
    $avgMs = ($msList | Measure-Object -Average).Average
    $avgFps = if ($avgMs -gt 0) { [Math]::Round(1000.0 / $avgMs, 2) } else { $null }
    $p99Ms = Get-Percentile -SortedValues $sortedMs -Pct 99.0
    $slow1 = $sortedMs | Select-Object -Last ([math]::Ceiling($sortedMs.Count * 0.01)) | Measure-Object -Average
    $slow01 = $sortedMs | Select-Object -Last ([math]::Ceiling($sortedMs.Count * 0.001)) | Measure-Object -Average

    return [PSCustomObject]@{
        File            = [System.IO.Path]::GetFileName($Path)
        Frames          = $msList.Count
        AvgFps          = $avgFps
        Fps1PctLow      = [Math]::Round(1000.0 / $slow1.Average, 2)
        Fps01PctLow     = [Math]::Round(1000.0 / $slow01.Average, 2)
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
    [void]$sb.AppendLine("FPS base e percentis abaixo resumem intervalos do log. Lows de quadros individuais exigem captura por frame. A ativação do XeFG é um evento observado na sessão.")
    [void]$sb.AppendLine("")
    [void]$sb.AppendLine("| Arquivo | CardTimes | Render -> Swap | Pool MB | Max Recusas Pager | FPS base médio das amostras | Ativação XeFG registrada | P50 ms | P95 ms | P99 ms | Prep CPU ms | GPU Busy % | Pico VRAM MB |")
    [void]$sb.AppendLine("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    foreach ($r in $results) {
        $ct = if ($r.CardTimesMode) { "SIM (diag)" } else { "Não" }
        [void]$sb.AppendLine("| $($r.File) | $ct | $($r.RenderRes) -> $($r.SwapChainRes) | $($r.StreamBudgetMb) | $($r.MaxPagerRefusal) | $($r.AvgBaseFps) | $($r.XeFgActivationObserved) | $($r.FrametimeP50Ms) | $($r.FrametimeP95Ms) | $($r.FrametimeP99Ms) | $($r.AvgPrepMs) | $($r.AvgGpuBusyPct) | $($r.PeakVramMb) |")
    }
}

if (@($results | Where-Object { $_.PipelineRuns.Count -gt 0 }).Count) {
    [void]$sb.AppendLine("")
    [void]$sb.AppendLine("## Cache de pipelines no carregamento")
    [void]$sb.AppendLine("")
    [void]$sb.AppendLine("Tempo decorrido vai da abertura dos workers até a fila ficar pronta. Trabalho acumulado soma o tempo das threads. Pipelines residentes é uma contagem.")
    [void]$sb.AppendLine("")
    [void]$sb.AppendLine("| Arquivo | Workers | Decorrido (s) | Trabalho acumulado (s) | Shaders hits / misses | Pipelines com blob / sem blob | Pulados com blob | Residentes |")
    [void]$sb.AppendLine("|---|---:|---:|---:|---|---|---:|---:|")
    foreach ($r in $results) {
        foreach ($q in $r.PipelineRuns) {
            [void]$sb.AppendLine("| $($r.File) | $($q.Workers) | $($q.StartToReadySeconds) | $($q['workers_making_s']) | $($q['shader_cache_hits']) / $($q['shader_cache_misses']) | $($q['loaded_with_blob']) / $($q['created_without_blob']) | $($q['skipped_with_blob']) | $($q['resident_graphics']) |")
        }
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
