use std::fs;
use std::path::Path;
use std::process::Command;

use chrono::DateTime;
use regex::Regex;
use serde::Serialize;
use walkdir::WalkDir;

use crate::atomic::atomic_write_str;
use crate::cache::query_nv_shader_heap;
use crate::config::launcher_log_file;
use crate::error::{AppError, AppResult};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize)]
pub struct DiagnosticFinding {
    pub id: String,
    pub severity: String, // "critical" | "warning" | "info"
    pub status: String,   // "active_confirmed" | "historical" | "mitigation_applied" | "awaiting_validation" | "info"
    pub status_label: String,
    pub category: String, // "gpu" | "vram" | "memory" | "pipeline" | "shader" | "storage" | "controls" | "audio" | "save"
    pub title: String,
    pub observed_facts: Vec<String>,
    pub hypotheses: Vec<String>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TelemetrySample {
    pub index: usize,
    pub timestamp: Option<String>,
    pub elapsed_sec: u64,
    pub fps: f64,
    pub frametime_ms: f64,
    pub gpu_busy_pct: Option<u64>,
    pub pipelines_being_made: Option<u64>,
    pub vram_used_mb: Option<u64>,
    pub vram_budget_mb: Option<u64>,
    pub shared_ram_mb: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TelemetryAggregates {
    pub sample_count: usize,
    pub session_duration_sec: Option<u64>,
    pub avg_fps: Option<f64>,
    pub min_fps: Option<f64>,
    pub max_fps: Option<f64>,
    pub p95_frametime_ms: Option<f64>,
    pub peak_vram_mb: Option<u64>,
    pub peak_shared_ram_mb: Option<u64>,
    pub avg_gpu_busy_pct: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PipelineCacheMetrics {
    pub on_disk_blob_files: Option<u64>,
    pub listed: Option<u64>,
    pub queued: Option<u64>,
    pub quad_mask_variants: Option<u64>,
    pub without_stored_shader: Option<u64>,
    pub queue_ms: Option<u64>,
    pub made: Option<u64>,
    pub resident_graphics: Option<u64>,
    pub loaded_with_blob: Option<u64>,
    pub skipped_with_blob: Option<u64>,
    pub created_without_blob: Option<u64>,
    pub being_made_last_frame: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StreamedMemoryMetrics {
    pub original_budget_mb: Option<u64>,
    pub active_budget_mb: Option<f64>,
    pub is_auto_budget: bool,
    pub refusals_count: Option<u64>,
    pub refused_mb: Option<f64>,
    pub in_use_mb: Option<f64>,
    pub refusals_per_minute: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LogTelemetrySummary {
    pub last_fps: Option<f64>,
    pub last_frametime_ms: Option<f64>,
    pub vram_used_mb: Option<u64>,
    pub vram_budget_mb: Option<u64>,
    pub shared_ram_used_mb: Option<u64>,
    pub process_private_mb: Option<u64>,
    pub streamed_refusals_count: Option<u64>,
    pub dstorage_entries: Option<u64>,
    pub dstorage_mb: Option<u64>,
    pub shader_replacements_loaded: Option<u64>,
    pub pipelines_cached_count: usize,
    pub pipelines_rebuilt_count: usize,
    pub pipelines_building_pending: Option<u64>,
    pub pipeline_metrics: PipelineCacheMetrics,
    pub streamed_metrics: StreamedMemoryMetrics,
    pub aggregates: TelemetryAggregates,
    pub samples: Vec<TelemetrySample>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AudioDeviceInfo {
    pub name: String,
    pub status: String,
    pub manufacturer: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TimelineEvent {
    pub timestamp: String,
    pub unix_ts: Option<i64>,
    pub kind: String, // "crash" | "session" | "mitigation" | "warning"
    pub title: String,
    pub details: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiagnosticsReport {
    pub analyzed_at: String,
    pub play_log_exists: bool,
    pub play_err_exists: bool,
    pub crashes_log_exists: bool,
    pub last_session_started_at: Option<String>,
    pub last_session_ended_at: Option<String>,
    pub last_crash_unix: Option<i64>,
    pub nv_heap_mb: Option<u32>,
    pub active_issue_count: usize,
    pub historical_crash_count: usize,
    pub audio_devices: Vec<AudioDeviceInfo>,
    pub telemetry: LogTelemetrySummary,
    pub findings: Vec<DiagnosticFinding>,
    pub crash_entries: Vec<String>,
    pub timeline: Vec<TimelineEvent>,
}

pub fn redact_username(text: &str) -> String {
    let mut out = text.to_string();
    if let Ok(user) = std::env::var("USERNAME") {
        if !user.trim().is_empty() {
            out = out.replace(&user, "<USER>");
        }
    }
    out
}

pub fn strip_ansi(text: &str) -> String {
    if let Ok(re) = Regex::new(r"\x1b\[[0-9;]*m") {
        re.replace_all(text, "").into_owned()
    } else {
        text.to_string()
    }
}

#[cfg(windows)]
pub fn query_windows_audio_devices() -> Vec<AudioDeviceInfo> {
    let script = "Get-CimInstance Win32_SoundDevice -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'OK' } | Select-Object -First 8 Name, Status, Manufacturer | ForEach-Object { \"$($_.Name)|$($_.Status)|$($_.Manufacturer)\" }";
    let mut cmd = Command::new("powershell");
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.args(["-NoProfile", "-Command", script]);
    let mut out = Vec::new();
    if let Ok(res) = cmd.output() {
        let text = String::from_utf8_lossy(&res.stdout);
        for line in text.lines() {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() >= 2 && !parts[0].trim().is_empty() {
                out.push(AudioDeviceInfo {
                    name: parts[0].trim().to_string(),
                    status: parts[1].trim().to_string(),
                    manufacturer: parts.get(2).map_or("", |s| s.trim()).to_string(),
                });
            }
        }
    }
    out
}

#[cfg(not(windows))]
pub fn query_windows_audio_devices() -> Vec<AudioDeviceInfo> {
    Vec::new()
}

fn count_on_disk_blobs(effective_cache_dir: &str) -> Option<u64> {
    let pipe_dir = Path::new(effective_cache_dir).join("pipelines");
    if !pipe_dir.is_dir() {
        return None;
    }
    let mut count = 0u64;
    for entry in WalkDir::new(&pipe_dir).into_iter().flatten() {
        if entry.file_type().is_file() {
            count += 1;
        }
    }
    Some(count)
}

fn parse_line_rfc3339_unix(line: &str) -> Option<(String, i64)> {
    let token = line.split_whitespace().next()?;
    let dt = DateTime::parse_from_rfc3339(token).ok()?;
    Some((token.to_string(), dt.timestamp()))
}

pub fn analyze_logs(
    larp_dir: &str,
    effective_data_dir: &str,
    effective_cache_dir: &str,
    title_id: &str,
) -> DiagnosticsReport {
    let larp_path = Path::new(larp_dir);
    let mut play_log = larp_path.join("logs").join("play.log");
    let mut play_err = larp_path.join("logs").join("play.log.err");
    if !play_log.is_file() && !play_err.is_file() {
        // Suporte a logs com carimbo de data/hora do Doomsday (`logs\<stamp>\play-err.log`)
        if let Ok(entries) = fs::read_dir(larp_path.join("logs")) {
            let mut subdirs: Vec<std::path::PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            subdirs.sort();
            if let Some(latest) = subdirs.last() {
                let p_l = latest.join("play.log");
                let p_e = latest.join("play-err.log");
                if p_l.is_file() || p_e.is_file() {
                    play_log = p_l;
                    play_err = p_e;
                }
            }
        }
    }
    let crashes_log = Path::new(effective_data_dir).join(title_id).join("crashes.log");

    let play_text = strip_ansi(&fs::read_to_string(&play_log).unwrap_or_default());
    let err_text = strip_ansi(&fs::read_to_string(&play_err).unwrap_or_default());
    let combined_play = if err_text.is_empty() {
        play_text.clone()
    } else if play_text.is_empty() {
        err_text.clone()
    } else {
        format!("{play_text}\n{err_text}")
    };
    let crashes_text = fs::read_to_string(&crashes_log).unwrap_or_default();

    let nv_status = query_nv_shader_heap(&larp_path.join("bin").join("larp.exe"));
    let nv_heap_mb = nv_status.as_ref().and_then(|s| s.heap_mb);

    let on_disk_blobs = count_on_disk_blobs(effective_cache_dir);
    let telemetry = extract_telemetry(&combined_play, on_disk_blobs);

    let mut session_first_ts: Option<(String, i64)> = None;
    let mut session_last_ts: Option<(String, i64)> = None;
    for line in combined_play.lines() {
        if let Some((s, u)) = parse_line_rfc3339_unix(line) {
            if session_first_ts.is_none() {
                session_first_ts = Some((s.clone(), u));
            }
            session_last_ts = Some((s, u));
        }
    }

    let crash_entries: Vec<String> = crashes_text
        .split("unix time ")
        .filter(|s| !s.trim().is_empty())
        .map(|s| redact_username(&format!("unix time {}", s.trim())))
        .collect();

    let mut crash_timestamps: Vec<i64> = Vec::new();
    if let Ok(re_ts) = Regex::new(r"unix time\s+(\d+)") {
        for cap in re_ts.captures_iter(&crashes_text) {
            if let Ok(ts) = cap[1].parse::<i64>() {
                crash_timestamps.push(ts);
            }
        }
    }
    let last_crash_unix = crash_timestamps.iter().copied().max();
    let last_session_end_unix = session_last_ts.as_ref().map(|x| x.1);
    let last_session_after_last_crash = match (last_session_end_unix, last_crash_unix) {
        (Some(s), Some(c)) => s > c,
        _ => false,
    };

    let audio_devices = query_windows_audio_devices();
    let mut findings = Vec::new();
    let all_text = format!("{combined_play}\n{crashes_text}");

    // 1. DXGI_ERROR_DEVICE_REMOVED (0x887A0005)
    if all_text.contains("0x887A0005") || all_text.contains("-2005270523") {
        let mut facts = vec![format!(
            "Registrado erro DXGI_ERROR_DEVICE_REMOVED (0x887A0005) {} em crashes.log.",
            if crash_entries.is_empty() {
                "nos logs".to_string()
            } else {
                format!("({} ocorrência(s) histórica(s))", crash_entries.len())
            }
        )];
        if all_text.contains("no breadcrumbs: device-removed data is off") {
            facts.push(
                "DRED estava desativado na execução da falha (`LARP_D3D12_DRED=1` não estava ativo)."
                    .to_string(),
            );
        }
        if let Some(mb) = nv_heap_mb {
            facts.push(format!(
                "Verificação atual via `larp.exe nv-profile`: Shader Heap NVIDIA = {mb} MiB."
            ));
        }
        if last_session_after_last_crash {
            facts.push(
                "A sessão mais recente registrada em `play.log` ocorreu APÓS o último crash em `crashes.log` sem reincidência."
                    .to_string(),
            );
        }
        if let (Some(u), Some(b)) = (telemetry.vram_used_mb, telemetry.vram_budget_mb) {
            facts.push(format!(
                "Telemetria VRAM observada na última sessão: {u} MB de {b} MB (pico {} MB).",
                telemetry.aggregates.peak_vram_mb.unwrap_or(u)
            ));
        }

        let is_mitigated = nv_heap_mb == Some(2048) || nv_heap_mb == Some(1024);
        let crash_only_in_history = !combined_play.contains("0x887A0005");
        let (severity, status, status_label) = if !crash_only_in_history {
            (
                "critical".to_string(),
                "active_confirmed".to_string(),
                "Ativo na última sessão".to_string(),
            )
        } else if is_mitigated {
            (
                "info".to_string(),
                "mitigation_applied".to_string(),
                "Histórico — Mitigação aplicada (aguardando validação)".to_string(),
            )
        } else {
            (
                "warning".to_string(),
                "historical".to_string(),
                "Histórico — Sem mitigação confirmada".to_string(),
            )
        };

        let hypotheses = vec![
            "Crashes anteriores com 0x887A0005 ocorreram tipicamente antes do ajuste do Shader Heap NVIDIA de 512 MiB para 2048 MiB.".to_string(),
            "Em GPU de 8 GB VRAM, aproximações extremas do orçamento ou Frame Generation em certas áreas também podem contribuir para TDR.".to_string(),
        ];

        let mut recs = vec![
            "Valide em gameplay com o perfil Series S e Shader Heap de 2048 MiB já ativo.".to_string(),
            "Somente se o erro voltar a acontecer, habilite `LARP_D3D12_DRED=1` na aba Diagnóstico para capturar a fila/endereço exato.".to_string(),
        ];
        if all_text.contains("a host command list did not reset")
            || all_text.contains("host GPU device removed after")
        {
            recs.insert(
                0,
                "Mantenha o Escudo Anti-Crash (`DOOMSDAY_ONE_QUEUE=1`) ativado em Mods & Boost e defina `async_compute_enabled = off` (ou ative o Modo Ultra 40+ FPS).".to_string(),
            );
        }
        if !is_mitigated {
            recs.insert(
                0,
                "Aplique o Shader Heap NVIDIA de 2048 MiB na aba Cache e Shaders.".to_string(),
            );
        }

        findings.push(DiagnosticFinding {
            id: "dxgi-0x887a0005".into(),
            severity,
            status,
            status_label,
            category: "gpu".into(),
            title: "DXGI_ERROR_DEVICE_REMOVED (0x887A0005)".into(),
            observed_facts: facts,
            hypotheses,
            recommendations: recs,
        });
    }

    // 2. DXGI_ERROR_DEVICE_HUNG (0x887A0006)
    if all_text.contains("0x887A0006") || all_text.contains("-2005270522") {
        let active = combined_play.contains("0x887A0006") || combined_play.contains("-2005270522");
        let is_doomsday_amd = all_text.contains("doomsday_gpu::")
            && (all_text.to_ascii_lowercase().contains("amd=true")
                || all_text.to_ascii_lowercase().contains("radeon"));
        if is_doomsday_amd {
            findings.push(DiagnosticFinding {
                id: "dxgi-0x887a0006-doomsday-amd".into(),
                severity: if active { "critical" } else { "warning" }.into(),
                status: if active { "active_confirmed" } else { "historical" }.into(),
                status_label: if active { "Ativo (Doomsday AMD)" } else { "Histórico" }.into(),
                category: "gpu".into(),
                title: "Doomsday 0.7.1-amd: DXGI_ERROR_DEVICE_HUNG (0x887A0006) em RDNA".into(),
                observed_facts: vec![
                    "Detectado DXGI_ERROR_DEVICE_HUNG (0x887A0006) em execução do Doomsday em GPU AMD Radeon.".into(),
                    "Logs indicam padrão conhecido do Doomsday 0.7.1-amd (falha de leitura de descriptor VA / mesh/compute em RDNA 2/3/4).".into(),
                ],
                hypotheses: vec![
                    "Falha documentada da build pré-compilada Doomsday 0.7.1-amd (hash b99f876b) ao carregar o mundo em placas RX 6000/9000.".into(),
                ],
                recommendations: vec![
                    "Para estabilidade imediata em AMD Radeon, alterne no topo da Tela Inicial para **LARP + AMD (`iceboerg00/larp-amd`)** com Compiler Guard ativo.".into(),
                    "Se quiser capturar log de diagnóstico no Doomsday, ative `DRED` na aba Diagnóstico e gere o report.zip.".into(),
                ],
            });
        } else {
            findings.push(DiagnosticFinding {
                id: "dxgi-0x887a0006".into(),
                severity: if active { "critical" } else { "warning" }.into(),
                status: if active { "active_confirmed" } else { "historical" }.into(),
                status_label: if active { "Ativo" } else { "Histórico" }.into(),
                category: "gpu".into(),
                title: "DXGI_ERROR_DEVICE_HUNG (0x887A0006)".into(),
                observed_facts: vec![
                    "Registrado DXGI_ERROR_DEVICE_HUNG (0x887A0006): a GPU ultrapassou o tempo limite de resposta (TDR).".into(),
                ],
                hypotheses: vec![
                    "Uma submissão de shader ou comando de Ray Tracing excedeu o TdrDelay do driver.".into(),
                ],
                recommendations: vec![
                    "Ative `LARP_D3D12_DRED=1`, reduza a resolução ou qualidade de sombras RT e confirme o Shader Heap NVIDIA.".into(),
                ],
            });
        }
    }

    // 2b. Doomsday Copy Queue Hang ("no list for the copy queue")
    let all_text_lower = all_text.to_lowercase();
    if all_text_lower.contains("no list for the copy queue") {
        let active = combined_play.to_lowercase().contains("no list for the copy queue");
        findings.push(DiagnosticFinding {
            id: "doomsday-copy-queue-hang".into(),
            severity: if active { "critical" } else { "warning" }.into(),
            status: if active { "active_confirmed" } else { "historical" }.into(),
            status_label: if active { "Ativo (Copy Queue)" } else { "Histórico" }.into(),
            category: "gpu".into(),
            title: "Doomsday: Falha na fila de cópia (`no list for the copy queue`)".into(),
            observed_facts: vec![
                "Detectado erro `no list for the copy queue` acompanhado de `0x887A0006`.".into(),
            ],
            hypotheses: vec![
                "A fila de cópia assíncrona separada do D3D12 travou ou perdeu sincronização no host GPU.".into(),
            ],
            recommendations: vec![
                "Mantenha ativado o **Escudo de Filas Seguras** em Mods & Boost (`DOOMSDAY_COPIES_ON_GRAPHICS=1` + `DOOMSDAY_ONE_QUEUE=1`) para unificar cópias e compute na fila gráfica.".into(),
            ],
        });
    }

    // 3. Access Violation (0xC0000005) & AMD Shader Compiler (`amdxc64.dll`)
    if all_text_lower.contains("0xc0000005") || all_text.contains("-1073741819") {
        let is_amd = all_text_lower.contains("amdxc64.dll");
        let active = combined_play.to_lowercase().contains("0xc0000005")
            || combined_play.contains("-1073741819");
        if is_amd {
            findings.push(DiagnosticFinding {
                id: "amdxc64-access-violation".into(),
                severity: if active { "critical" } else { "warning" }.into(),
                status: if active { "active_confirmed" } else { "historical" }.into(),
                status_label: if active { "Ativo (amdxc64.dll)" } else { "Histórico" }.into(),
                category: "gpu".into(),
                title: "Driver AMD (`amdxc64.dll`) Access Violation (0xC0000005)".into(),
                observed_facts: vec![
                    "Exceção `0xc0000005` detectada diretamente em `amdxc64.dll` durante execução/compilação de shaders.".into(),
                ],
                hypotheses: vec![
                    "O compilador do driver Adrenalin falhou ao compilar um pipeline gráfico em tempo real ou após versão antiga no cache.".into(),
                ],
                recommendations: vec![
                    "Pré-compile os pipelines antes de jogar na aba Atualizações, mantenha `LARP_COMPILER_GUARD=1` (em `larp-amd`) e atualize o driver AMD Adrenalin.".into(),
                ],
            });
        } else {
            findings.push(DiagnosticFinding {
                id: "access-violation-0xc0000005".into(),
                severity: if active { "critical" } else { "warning" }.into(),
                status: if active { "active_confirmed" } else { "historical" }.into(),
                status_label: if active { "Ativo" } else { "Histórico" }.into(),
                category: "memory".into(),
                title: "Access Violation (0xC0000005)".into(),
                observed_facts: vec![
                    "Exceção de violação de acesso de memória (0xC0000005) registrada.".into(),
                ],
                hypotheses: vec![
                    "Leitura/escrita inválida em memória alocada do título ou hook incompatível.".into(),
                ],
                recommendations: vec![
                    "Gere o pacote `zip-logs`, desative mods em `mods\\` temporariamente e valide os arquivos do jogo.".into(),
                ],
            });
        }
    }

    // 4. WaterTarget / Commit Limit (0xC0000409)
    if all_text.contains("WaterTarget") || all_text.contains("0xC0000409") || all_text.contains("-1073740791") {
        let active = combined_play.contains("WaterTarget") || combined_play.contains("0xC0000409");
        findings.push(DiagnosticFinding {
            id: "watertarget-0xc0000409".into(),
            severity: if active { "critical" } else { "warning" }.into(),
            status: if active { "active_confirmed" } else { "historical" }.into(),
            status_label: if active { "Ativo" } else { "Histórico" }.into(),
            category: "vram".into(),
            title: "Abort WaterTarget / Pressão de Memória (0xC0000409)".into(),
            observed_facts: vec![
                "Ocorrência de falha na alocação de cópia host para WaterTarget (0xC0000409).".into(),
            ],
            hypotheses: vec![
                "Roteamento para iGPU ou esgotamento de commit virtual/VRAM.".into(),
            ],
            recommendations: vec![
                "Defina `larp.exe` como Alto Desempenho no Windows, use Series S com `stream_budget = 2000` e mantenha paginação gerenciada no SSD.".into(),
            ],
        });
    }

    // 5. Breakpoint / Assert (0x80000003)
    if all_text.contains("0x80000003") || all_text.contains("-2147483645") {
        let mut facts = vec!["Assert / breakpoint do título (0x80000003) encontrado.".to_string()];
        let mut recs = vec!["Verifique a tabela de offsets em `crashes.log`.".to_string()];
        if all_text.contains("+0x3e42541") {
            facts.push("Offset `+0x3e42541` corresponde à ausência de `data\\ttdb\\graphics\\ttdb_graphics.ttpf`.".into());
            recs.push("Verifique se `ttdb_graphics.ttpf` (34.411.776 bytes) está presente na pasta do jogo.".into());
        } else if all_text.contains("+0x2219650") {
            facts.push("Offset `+0x2219650` ocorre no boot do Series S com `upscaler_mode = native`.".into());
            recs.push("Altere `upscaler_mode` para `quality`, `balanced` ou `performance`.".into());
        } else if all_text.contains("+0x2215c35") || all_text.contains("+0x23cf683") {
            facts.push("Offset indica disparo do watchdog de 30 segundos do título.".into());
            recs.push("Reinicie aproveitando os pipelines já compilados em cache.".into());
        }
        let active = combined_play.contains("0x80000003");
        findings.push(DiagnosticFinding {
            id: "title-assert-0x80000003".into(),
            severity: if active { "critical" } else { "warning" }.into(),
            status: if active { "active_confirmed" } else { "historical" }.into(),
            status_label: if active { "Ativo" } else { "Histórico" }.into(),
            category: "storage".into(),
            title: "Breakpoint / Assert Interno do Título (0x80000003)".into(),
            observed_facts: facts,
            hypotheses: vec!["Arquivo do jogo ausente/corrompido, preset incompatível ou stall de compilação.".into()],
            recommendations: recs,
        });
    }

    // 6. Streamed memory throttling (controle normal em GPU de 8 GB)
    if let Some(refusals) = telemetry.streamed_metrics.refusals_count {
        let mut facts = vec![format!(
            "O módulo `larp_gpu::pager` registrou {refusals} recusas pontuais de alocação no pool de streaming{}.",
            telemetry
                .streamed_metrics
                .refused_mb
                .map_or(String::new(), |m| format!(" ({m:.1} MB solicitados além do limite instantâneo)"))
        )];
        if let (Some(orig), Some(active)) = (
            telemetry.streamed_metrics.original_budget_mb,
            telemetry.streamed_metrics.active_budget_mb,
        ) {
            facts.push(format!(
                "O LARP ajustou automaticamente o orçamento de streaming de {orig} MB (padrão do perfil) para {active:.0} MB para proteger uma GPU de 8 GB de VRAM."
            ));
        }
        if let Some(rpm) = telemetry.streamed_metrics.refusals_per_minute {
            facts.push(format!("Taxa observada na sessão: ~{rpm:.0} eventos/min."));
        }
        findings.push(DiagnosticFinding {
            id: "streamed-memory-refusals".into(),
            severity: "info".into(),
            status: "info".into(),
            status_label: "Comportamento normal em 8 GB VRAM".into(),
            category: "vram".into(),
            title: format!("Controle de orçamento de streaming ({refusals} recusas)"),
            observed_facts: facts,
            hypotheses: vec![
                "Não é um erro fatal nem indica travamento: é o mecanismo proposital do `larp_gpu::pager` evitando estourar os 8 GB de VRAM para a RAM do sistema (spill via PCIe) e prevenindo DXGI_ERROR_DEVICE_REMOVED.".into(),
            ],
            recommendations: vec![
                "Comportamento esperado em GPUs de 8 GB de VRAM. Enquanto recusado, o jogo reduz temporariamente nível de LOD/mip. Trade-off: aumentar `--stream-budget` reduz pop-in mas aumenta risco de TDR/spill; diminuir evita pressão de VRAM com possível pop-in adicional.".into(),
            ],
        });
    }

    // 7. Pipeline Cache, DirectStorage e Shaders (usando linhas INFO reais!)
    let pm = &telemetry.pipeline_metrics;
    if pm.listed.is_some()
        || pm.made.is_some()
        || pm.on_disk_blob_files.unwrap_or(0) > 0
        || telemetry.dstorage_entries.is_some()
        || telemetry.shader_replacements_loaded.is_some()
    {
        let mut facts = Vec::new();
        if let (Some(ds_e), Some(ds_m)) = (telemetry.dstorage_entries, telemetry.dstorage_mb) {
            facts.push(format!(
                "Cache DirectStorage carregado: {ds_e} entradas ({ds_m} MB)."
            ));
        }
        if let Some(sr) = telemetry.shader_replacements_loaded {
            facts.push(format!(
                "Shaders de substituição carregados: {sr} arquivos utilizáveis."
            ));
        }
        if let Some(disk_b) = pm.on_disk_blob_files {
            facts.push(format!(
                "Arquivos de pipeline/blobs presentes em disco no diretório de cache: {disk_b}."
            ));
        }
        if let (Some(listed), Some(queued)) = (pm.listed, pm.queued) {
            facts.push(format!(
                "Na inicialização: {listed} pipelines listados, {queued} enfileirados em {} ms (variantes quad-mask: {}).",
                pm.queue_ms.unwrap_or(0),
                pm.quad_mask_variants.unwrap_or(0)
            ));
        }
        if let Some(made) = pm.made {
            facts.push(format!(
                "Resultado da fila de boot: {made} processados — {} carregados via blob, {} pulados (blob já válido em cache), {} criados sem blob.",
                pm.loaded_with_blob.map_or("indisponível".into(), |v| v.to_string()),
                pm.skipped_with_blob.map_or("indisponível".into(), |v| v.to_string()),
                pm.created_without_blob.map_or("indisponível".into(), |v| v.to_string()),
            ));
        }
        findings.push(DiagnosticFinding {
            id: "cache-pipeline-shader-lifecycle".into(),
            severity: "info".into(),
            status: "info".into(),
            status_label: "Saudável / Reaproveitado".into(),
            category: "pipeline".into(),
            title: "Ciclo real de Cache, Pipelines e Shaders".into(),
            observed_facts: facts,
            hypotheses: vec![
                "Um valor de `created_without_blob = 0` combinado com `skipped_with_blob` / `loaded_with_blob` altos confirma que quase todos os PSOs estão sendo reaproveitados do cache persistente.".into(),
            ],
            recommendations: vec![
                "Mantenha o cache persistente fora da pasta substituível do LARP usando o Assistente de Armazenamento.".into(),
            ],
        });
    }

    // 8. Áudio (separando aviso histórico no log do estado atual real de dispositivos do Windows)
    if combined_play.contains("found no audio output it could use") {
        let mut facts = vec![
            "Registro em `play.log`: durante aquela execução, o hook `ISpatialAudioClient` (`larp::hooks`) reportou ausência de saída espacial utilizável pelo título.".into(),
        ];
        if audio_devices.is_empty() {
            facts.push("Consulta atual ao Windows não encontrou dispositivos Win32_SoundDevice com status OK.".into());
        } else {
            facts.push(format!(
                "Consulta AO VIVO no Windows detectou {} dispositivo(s) de som ativos agora: {}.",
                audio_devices.len(),
                audio_devices
                    .iter()
                    .map(|d| d.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        findings.push(DiagnosticFinding {
            id: "audio-no-output".into(),
            severity: if audio_devices.is_empty() { "warning" } else { "info" }.into(),
            status: if audio_devices.is_empty() {
                "awaiting_validation"
            } else {
                "historical"
            }
            .into(),
            status_label: if audio_devices.is_empty() {
                "Sem dispositivo ativo detectado".into()
            } else {
                "Áudio ativo no Windows — aviso de sessão anterior".into()
            },
            category: "audio".into(),
            title: "Saída de áudio espacial do título (`ISpatialAudioClient`)".into(),
            observed_facts: facts,
            hypotheses: vec![
                "No momento daquele log, o dispositivo padrão (como saída HDMI ou headset) pode ter estado suspenso/desconectado ou o Spatial Audio endpoint precisava de re-seleção no Windows.".into(),
            ],
            recommendations: vec![
                "Garanta que o dispositivo de saída desejado (monitor/TV/caixa de som/fone) esteja ativo como padrão antes de abrir o jogo e verifique se o áudio toca normalmente durante o gameplay.".into(),
            ],
        });
    }

    // 9. Controles / SDL3 (contextualizado para XInput e 8BitDo!)
    if combined_play.contains("SDL3.dll not loaded") || combined_play.contains("no controls.ini found") {
        let mut facts = Vec::new();
        if combined_play.contains("SDL3.dll not loaded") {
            facts.push("O log menciona ausência opcional de `bin\\SDL3.dll`. Controles XInput (como 8BitDo Ultimate 2.4G e controles Xbox) NÃO precisam de `SDL3.dll` e usam XInput nativo diretamente.".into());
        }
        if combined_play.contains("no controls.ini found") {
            facts.push("Nenhum `controls.ini` personalizado encontrado; mapeamento padrão de teclado/mouse em uso.".into());
        }
        findings.push(DiagnosticFinding {
            id: "controls-info".into(),
            severity: "info".into(),
            status: "info".into(),
            status_label: "Informativo".into(),
            category: "controls".into(),
            title: "Camada de Entrada: XInput nativo e SDL3 opcional".into(),
            observed_facts: facts,
            hypotheses: vec![
                "Se `LARP_PROMPTS=auto`, o LARP fixa os ícones dos botões uma única vez na inicialização com base nos controles conectados naquele instante.".into(),
            ],
            recommendations: vec![
                "Se você costuma ligar o controle 8BitDo depois de iniciar o jogo, defina `Prompts de botão = Xbox` na aba Controles para manter os ícones de controle ativos mesmo ao conectar depois.".into(),
            ],
        });
    }

    // Contar apenas problemas realmente ativos / não resolvidos (não contar histórico já mitigado ou info).
    let active_issue_count = findings
        .iter()
        .filter(|f| f.status == "active_confirmed" || f.severity == "critical" || f.severity == "warning")
        .count();

    // Linha do tempo cronológica
    let mut timeline = Vec::new();
    for (idx, ts) in crash_timestamps.iter().enumerate() {
        let formatted = DateTime::from_timestamp(*ts, 0)
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_else(|| format!("unix {ts}"));
        timeline.push(TimelineEvent {
            timestamp: formatted,
            unix_ts: Some(*ts),
            kind: "crash".into(),
            title: format!("Crash histórico #{} registrado em crashes.log", idx + 1),
            details: "DXGI_ERROR_DEVICE_REMOVED (0x887A0005)".into(),
        });
    }
    if let Some((ref start_str, start_u)) = session_first_ts {
        timeline.push(TimelineEvent {
            timestamp: start_str.clone(),
            unix_ts: Some(start_u),
            kind: "session".into(),
            title: "Última sessão registrada no play.log".into(),
            details: format!(
                "{} amostras de telemetria coletadas ({} s){}.",
                telemetry.aggregates.sample_count,
                telemetry.aggregates.session_duration_sec.unwrap_or(0),
                if last_session_after_last_crash {
                    " — sem crash posterior"
                } else {
                    ""
                }
            ),
        });
    }
    if nv_heap_mb == Some(2048) {
        timeline.push(TimelineEvent {
            timestamp: chrono::Local::now().to_rfc3339(),
            unix_ts: None,
            kind: "mitigation".into(),
            title: "Mitigação ativa: Shader Heap NVIDIA = 2048 MiB".into(),
            details: "Confirmado via `larp.exe nv-profile` (acima do padrão de 512 MiB).".into(),
        });
    }
    timeline.sort_by(|a, b| a.unix_ts.unwrap_or(i64::MAX).cmp(&b.unix_ts.unwrap_or(i64::MAX)));

    DiagnosticsReport {
        analyzed_at: chrono::Local::now().to_rfc3339(),
        play_log_exists: play_log.is_file(),
        play_err_exists: play_err.is_file(),
        crashes_log_exists: crashes_log.is_file(),
        last_session_started_at: session_first_ts.map(|x| x.0),
        last_session_ended_at: session_last_ts.map(|x| x.0),
        last_crash_unix,
        nv_heap_mb,
        active_issue_count,
        historical_crash_count: crash_entries.len(),
        audio_devices,
        telemetry,
        findings,
        crash_entries,
        timeline,
    }
}

pub fn extract_telemetry(text: &str, on_disk_blob_files: Option<u64>) -> LogTelemetrySummary {
    let re_fps = Regex::new(
        r"(\d+\.\d+)\s+fps,\s+(\d+\.\d+)\s+ms/frame.*?\((\d+)\s+being made\).*?about\s+(\d+)%\s+busy",
    )
    .ok();
    let re_vram = Regex::new(
        r"card's own in use\s+(\d+)\s+MB of a budget of\s+(\d+)\s+MB,\s+the PC's shared with the card in use\s+(\d+)\s+MB",
    )
    .ok();

    let mut samples: Vec<TelemetrySample> = Vec::new();
    let mut first_unix: Option<i64> = None;

    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if let Some(ref rf) = re_fps {
            if let Some(cap) = rf.captures(line) {
                let ts_parsed = parse_line_rfc3339_unix(line);
                let elapsed = match (&ts_parsed, first_unix) {
                    (Some((_, u)), Some(f)) => (*u - f).max(0) as u64,
                    (Some((_, u)), None) => {
                        first_unix = Some(*u);
                        0
                    }
                    _ => (samples.len() as u64) * 5,
                };
                let fps: f64 = cap[1].parse().unwrap_or(0.0);
                let frametime_ms: f64 = cap[2].parse().unwrap_or(0.0);
                let making: Option<u64> = cap[3].parse().ok();
                let busy: Option<u64> = cap[4].parse().ok();

                let mut vram_used = None;
                let mut vram_budget = None;
                let mut shared_mb = None;
                if let (Some(next_line), Some(ref rv)) = (lines.get(i + 1), &re_vram) {
                    if let Some(vc) = rv.captures(next_line) {
                        vram_used = vc[1].parse().ok();
                        vram_budget = vc[2].parse().ok();
                        shared_mb = vc[3].parse().ok();
                    }
                }

                samples.push(TelemetrySample {
                    index: samples.len(),
                    timestamp: ts_parsed.map(|x| x.0),
                    elapsed_sec: elapsed,
                    fps,
                    frametime_ms,
                    gpu_busy_pct: busy,
                    pipelines_being_made: making,
                    vram_used_mb: vram_used,
                    vram_budget_mb: vram_budget,
                    shared_ram_mb: shared_mb,
                });
            }
        }
    }

    let last_sample = samples.last().cloned();
    let sample_count = samples.len();
    let session_duration_sec = samples.last().map(|s| s.elapsed_sec);

    let (avg_fps, min_fps, max_fps, p95_frametime_ms) = if samples.is_empty() {
        (None, None, None, None)
    } else {
        let sum_fps: f64 = samples.iter().map(|s| s.fps).sum();
        let min_f = samples.iter().map(|s| s.fps).fold(f64::INFINITY, f64::min);
        let max_f = samples.iter().map(|s| s.fps).fold(0.0, f64::max);
        let mut fts: Vec<f64> = samples.iter().map(|s| s.frametime_ms).collect();
        fts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let idx95 = ((fts.len() as f64) * 0.95).ceil() as usize;
        let p95 = fts.get(idx95.saturating_sub(1)).copied();
        (
            Some(((sum_fps / sample_count as f64) * 10.0).round() / 10.0),
            Some(min_f),
            Some(max_f),
            p95,
        )
    };

    let peak_vram_mb = samples.iter().filter_map(|s| s.vram_used_mb).max();
    let peak_shared_ram_mb = samples.iter().filter_map(|s| s.shared_ram_mb).max();
    let busy_vals: Vec<u64> = samples.iter().filter_map(|s| s.gpu_busy_pct).collect();
    let avg_gpu_busy_pct = if busy_vals.is_empty() {
        None
    } else {
        Some((busy_vals.iter().sum::<u64>() as f64 / busy_vals.len() as f64).round())
    };

    let mut pipeline_metrics = PipelineCacheMetrics {
        on_disk_blob_files,
        listed: None,
        queued: None,
        quad_mask_variants: None,
        without_stored_shader: None,
        queue_ms: None,
        made: None,
        resident_graphics: None,
        loaded_with_blob: None,
        skipped_with_blob: None,
        created_without_blob: None,
        being_made_last_frame: last_sample.as_ref().and_then(|s| s.pipelines_being_made),
    };

    if let Ok(re_q) = Regex::new(
        r"listed=(\d+)\s+queued=(\d+)\s+quad_mask_variants=(\d+)\s+without_a_stored_shader=(\d+)\s+ms=(\d+)",
    ) {
        if let Some(cap) = re_q.captures_iter(text).last() {
            pipeline_metrics.listed = cap[1].parse().ok();
            pipeline_metrics.queued = cap[2].parse().ok();
            pipeline_metrics.quad_mask_variants = cap[3].parse().ok();
            pipeline_metrics.without_stored_shader = cap[4].parse().ok();
            pipeline_metrics.queue_ms = cap[5].parse().ok();
        }
    }
    if let Ok(re_m) = Regex::new(
        r"made=(\d+)\s+resident_graphics=(\d+)\s+loaded_with_blob=(\d+)\s+skipped_with_blob=(\d+)\s+created_without_blob=(\d+)",
    ) {
        if let Some(cap) = re_m.captures_iter(text).last() {
            pipeline_metrics.made = cap[1].parse().ok();
            pipeline_metrics.resident_graphics = cap[2].parse().ok();
            pipeline_metrics.loaded_with_blob = cap[3].parse().ok();
            pipeline_metrics.skipped_with_blob = cap[4].parse().ok();
            pipeline_metrics.created_without_blob = cap[5].parse().ok();
        }
    }

    let mut streamed_metrics = StreamedMemoryMetrics {
        original_budget_mb: None,
        active_budget_mb: None,
        is_auto_budget: false,
        refusals_count: None,
        refused_mb: None,
        in_use_mb: None,
        refusals_per_minute: None,
    };
    if let Ok(re_sb) = Regex::new(
        r"streamed memory: the title's pool budget lowered from\s+(\d+)\s+MB to\s+(\d+)\s+MB\s*\((auto)",
    ) {
        if let Some(cap) = re_sb.captures_iter(text).last() {
            streamed_metrics.original_budget_mb = cap[1].parse().ok();
            streamed_metrics.active_budget_mb = cap[2].parse().ok();
            streamed_metrics.is_auto_budget = true;
        }
    }
    if let Ok(re_sr) = Regex::new(
        r"streamed memory:\s+(\d+)\s+refusals of\s+(\d+(?:\.\d+)?)\s+MB.*?in use\s+(\d+(?:\.\d+)?)\s+MB of a\s+(\d+(?:\.\d+)?)\s+MB budget",
    ) {
        if let Some(cap) = re_sr.captures_iter(text).last() {
            streamed_metrics.refusals_count = cap[1].parse().ok();
            streamed_metrics.refused_mb = cap[2].parse().ok();
            streamed_metrics.in_use_mb = cap[3].parse().ok();
            streamed_metrics.active_budget_mb = cap[4].parse().ok();
            streamed_metrics.is_auto_budget = text.contains("automatic for this card's memory");
        }
    } else if let Ok(re_ref_simple) = Regex::new(r"streamed memory:\s+(\d+)\s+refusals") {
        if let Some(cap) = re_ref_simple.captures_iter(text).last() {
            streamed_metrics.refusals_count = cap[1].parse().ok();
        }
    }
    if let (Some(cnt), Some(dur)) = (streamed_metrics.refusals_count, session_duration_sec) {
        if dur >= 10 {
            streamed_metrics.refusals_per_minute = Some((cnt as f64) / ((dur as f64) / 60.0));
        }
    }

    let mut process_private_mb = None;
    if let Ok(re_proc) = Regex::new(r"memory: process\s+(\d+)\s+MB private") {
        if let Some(cap) = re_proc.captures_iter(text).last() {
            process_private_mb = cap[1].parse().ok();
        }
    }
    let mut dstorage_entries = None;
    let mut dstorage_mb = None;
    if let Ok(re_ds) = Regex::new(r"dstorage store: read.*?entries=(\d+)\s+mb=(\d+)") {
        if let Some(cap) = re_ds.captures_iter(text).last() {
            dstorage_entries = cap[1].parse().ok();
            dstorage_mb = cap[2].parse().ok();
        }
    }
    let mut shader_replacements_loaded = None;
    if let Ok(re_srep) = Regex::new(r"shader replacements: folder read.*?usable=(\d+)") {
        if let Some(cap) = re_srep.captures_iter(text).last() {
            shader_replacements_loaded = cap[1].parse().ok();
        }
    }

    let pipelines_cached_count = pipeline_metrics
        .loaded_with_blob
        .unwrap_or(0)
        .saturating_add(pipeline_metrics.skipped_with_blob.unwrap_or(0))
        as usize;
    let pipelines_rebuilt_count = pipeline_metrics.created_without_blob.unwrap_or(0) as usize;

    LogTelemetrySummary {
        last_fps: last_sample.as_ref().map(|s| s.fps),
        last_frametime_ms: last_sample.as_ref().map(|s| s.frametime_ms),
        vram_used_mb: last_sample.as_ref().and_then(|s| s.vram_used_mb),
        vram_budget_mb: last_sample.as_ref().and_then(|s| s.vram_budget_mb),
        shared_ram_used_mb: last_sample.as_ref().and_then(|s| s.shared_ram_mb),
        process_private_mb,
        streamed_refusals_count: streamed_metrics.refusals_count,
        dstorage_entries,
        dstorage_mb,
        shader_replacements_loaded,
        pipelines_cached_count,
        pipelines_rebuilt_count,
        pipelines_building_pending: pipeline_metrics.being_made_last_frame,
        pipeline_metrics,
        streamed_metrics,
        aggregates: TelemetryAggregates {
            sample_count,
            session_duration_sec,
            avg_fps,
            min_fps,
            max_fps,
            p95_frametime_ms,
            peak_vram_mb,
            peak_shared_ram_mb,
            avg_gpu_busy_pct,
        },
        samples,
    }
}

pub fn read_raw_log_tail(
    larp_dir: &str,
    effective_data_dir: &str,
    title_id: &str,
    kind: &str,
    max_lines: usize,
) -> Vec<String> {
    let path = match kind {
        "play" => Path::new(larp_dir).join("logs").join("play.log"),
        "play_err" => Path::new(larp_dir).join("logs").join("play.log.err"),
        "crashes" => Path::new(effective_data_dir).join(title_id).join("crashes.log"),
        _ => launcher_log_file(),
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let clean = redact_username(&strip_ansi(&raw));
    let lines: Vec<String> = clean.lines().map(|l| l.to_string()).collect();
    if lines.len() <= max_lines {
        lines
    } else {
        lines[lines.len() - max_lines..].to_vec()
    }
}

pub fn export_technical_report(
    report: &DiagnosticsReport,
    dest_path: &str,
    format: &str,
) -> AppResult<()> {
    let content = if format.eq_ignore_ascii_case("json") {
        redact_username(&serde_json::to_string_pretty(report)?)
    } else {
        let mut md = String::new();
        md.push_str("# Relatório Técnico de Diagnóstico — Nexus LARP Launcher v2.0.0\n\n");
        md.push_str(&format!("- **Gerado em:** {}\n", report.analyzed_at));
        md.push_str(&format!(
            "- **Shader Heap NVIDIA:** {}\n",
            report
                .nv_heap_mb
                .map_or("Desconhecido".into(), |m| format!("{m} MiB"))
        ));
        md.push_str(&format!(
            "- **Último FPS / Frametime:** {:?} fps / {:?} ms\n",
            report.telemetry.last_fps, report.telemetry.last_frametime_ms
        ));
        md.push_str(&format!(
            "- **VRAM observada:** {:?} MB / {:?} MB (pico {:?} MB)\n\n",
            report.telemetry.vram_used_mb,
            report.telemetry.vram_budget_mb,
            report.telemetry.aggregates.peak_vram_mb
        ));
        md.push_str("## Achados\n\n");
        for f in &report.findings {
            md.push_str(&format!(
                "### [{} — {}] {}\n",
                f.severity.to_uppercase(),
                f.status_label,
                f.title
            ));
            md.push_str("**Fatos observados:**\n");
            for x in &f.observed_facts {
                md.push_str(&format!("- {x}\n"));
            }
            md.push_str("**Hipóteses:**\n");
            for x in &f.hypotheses {
                md.push_str(&format!("- {x}\n"));
            }
            md.push_str("**Recomendações:**\n");
            for x in &f.recommendations {
                md.push_str(&format!("- {x}\n"));
            }
            md.push('\n');
        }
        redact_username(&md)
    };

    atomic_write_str(Path::new(dest_path.trim()), &content)
}

pub fn run_official_zip_logs(
    larp_dir: &str,
    effective_data_dir: &str,
    effective_cache_dir: &str,
) -> AppResult<String> {
    let larp_exe = Path::new(larp_dir).join("bin").join("larp.exe");
    if !larp_exe.is_file() {
        return Err(AppError::InvalidPath("bin\\larp.exe não encontrado.".into()));
    }
    let mut cmd = Command::new(&larp_exe);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.current_dir(larp_dir)
        .arg("zip-logs")
        .env("LARP_DATA_DIR", effective_data_dir)
        .env("LARP_CACHE_DIR", effective_cache_dir);
    let out = cmd.output()?;
    if !out.status.success() {
        return Err(AppError::Process(
            String::from_utf8_lossy(&out.stderr).to_string(),
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_info_pipeline_timeseries_and_streamed_memory() {
        let base = std::env::temp_dir().join(format!("nexus-diag2-test-{}", std::process::id()));
        let logs = base.join("logs");
        let data = base.join("data").join("7952987A");
        fs::create_dir_all(&logs).unwrap();
        fs::create_dir_all(&data).unwrap();
        let sample_log = "\
2026-12-07T13:05:00.174973Z  INFO larp_gpu::pager: streamed memory: the title's pool budget lowered from 3977 MB to 2376 MB (auto for this card's memory)
2026-12-07T13:05:02.374228Z  INFO larp_gpu::pipeline::make: pipelines: those of the title's creations in earlier runs are queued listed=88697 queued=88697 quad_mask_variants=447 without_a_stored_shader=0 ms=2198
2026-12-07T13:05:06.161081Z  INFO larp_gpu::host: 71.9 fps, 13.9 ms/frame (0.1 ms preparing), 1 draws/frame; dropped per frame: 0 without a host pipeline (25882 being made), 0 indirect executions; the card about 3% busy
2026-12-07T13:05:06.161249Z  INFO larp_gpu::host:   card memory, the system's count: the card's own in use 559 MB of a budget of 7128 MB, the PC's shared with the card in use 184 MB of 23770 MB
2026-12-07T13:05:12.724404Z  INFO larp_gpu::pipeline::make: pipelines: every queued one is made, the title gets its input made=89144 resident_graphics=3541 loaded_with_blob=6223 skipped_with_blob=82921 created_without_blob=0
2026-12-07T13:06:06.161081Z  INFO larp_gpu::host: 60.0 fps, 16.7 ms/frame (0.1 ms preparing), 120 draws/frame; dropped per frame: 0 without a host pipeline (0 being made), 0 indirect executions; the card about 75% busy
2026-12-07T13:06:06.161249Z  INFO larp_gpu::host:   card memory, the system's count: the card's own in use 6120 MB of a budget of 7128 MB, the PC's shared with the card in use 490 MB of 23770 MB
2026-12-07T13:06:57.775116Z  INFO larp_gpu::pager: streamed memory: 38719 refusals of 6910.1 MB in all for the title's budget (in use 2269.2 MB of a 2376.0 MB budget, automatic for this card's memory)
";
        fs::write(logs.join("play.log.err"), sample_log).unwrap();
        fs::write(
            data.join("crashes.log"),
            "unix time 1796643212, process 36556\n0x887A0005\n",
        )
        .unwrap();

        let rep = analyze_logs(
            &base.to_string_lossy(),
            &base.join("data").to_string_lossy(),
            &base.join("cache").to_string_lossy(),
            "7952987A",
        );
        assert_eq!(rep.telemetry.samples.len(), 2);
        assert_eq!(rep.telemetry.aggregates.peak_vram_mb, Some(6120));
        assert_eq!(rep.telemetry.pipeline_metrics.listed, Some(88697));
        assert_eq!(rep.telemetry.pipeline_metrics.loaded_with_blob, Some(6223));
        assert_eq!(rep.telemetry.pipeline_metrics.skipped_with_blob, Some(82921));
        assert_eq!(rep.telemetry.pipeline_metrics.created_without_blob, Some(0));
        assert_eq!(rep.telemetry.streamed_metrics.refusals_count, Some(38719));
        assert!(rep.last_session_ended_at.is_some());
        let f_dxgi = rep.findings.iter().find(|f| f.id == "dxgi-0x887a0005").unwrap();
        assert_eq!(f_dxgi.status, "historical");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn analyzes_simulated_larp_pipeline_and_stream_logs() {
        let base = std::env::temp_dir().join(format!("nexus-diag-sim-{}", std::process::id()));
        let larp = base.join("larp");
        let data = larp.join("data");
        let cache = larp.join("cache");
        fs::create_dir_all(larp.join("logs")).unwrap();
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&cache).unwrap();
        fs::write(larp.join("logs").join("play.log"), "session started\n").unwrap();
        fs::write(
            larp.join("logs").join("play.log.err"),
            "2026-01-01T00:00:01Z  INFO larp_gpu::pipeline::make: pipelines: those of the title's creations in earlier runs are queued listed=88697 queued=88697 quad_mask_variants=0 without_a_stored_shader=0 ms=120\n2026-01-01T00:00:05Z  INFO larp_gpu::pipeline::make: pipelines: every queued one is made, the title gets its input made=88697 resident_graphics=3541 loaded_with_blob=80000 skipped_with_blob=8697 created_without_blob=0\n",
        )
        .unwrap();
        let rep = analyze_logs(
            &larp.to_string_lossy(),
            &data.to_string_lossy(),
            &cache.to_string_lossy(),
            "7952987A",
        );
        assert!(rep.play_log_exists);
        assert_eq!(rep.telemetry.pipeline_metrics.listed, Some(88697));
        assert_eq!(rep.telemetry.pipeline_metrics.created_without_blob, Some(0));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn detects_doomsday_copy_queue_and_amdxc64_access_violation() {
        let base = std::env::temp_dir().join(format!("nexus-diag-dd-{}", std::process::id()));
        let dd = base.join("doomsday");
        let data = dd.join("data");
        let cache = dd.join("cache");
        let title_data = data.join("7952987A");
        fs::create_dir_all(dd.join("logs")).unwrap();
        fs::create_dir_all(&title_data).unwrap();
        fs::create_dir_all(&cache).unwrap();
        fs::write(
            title_data.join("crashes.log"),
            "unix time 1796693399, process 13744\ndoomsday: host GPU failure: no list for the copy queue; device removed (0x887A0006)\ndoomsday: unhandled exception 0xc0000005 at amdxc64.dll+0x24a720\n",
        )
        .unwrap();

        let rep = analyze_logs(
            &dd.to_string_lossy(),
            &data.to_string_lossy(),
            &cache.to_string_lossy(),
            "7952987A",
        );
        assert!(rep.findings.iter().any(|f| f.id == "doomsday-copy-queue-hang"));
        assert!(rep.findings.iter().any(|f| f.id == "amdxc64-access-violation"));

        let _ = fs::remove_dir_all(&base);
    }
}
