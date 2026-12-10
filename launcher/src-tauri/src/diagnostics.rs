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
    #[serde(default)]
    pub p50_frametime_ms: Option<f64>,
    #[serde(default)]
    pub p99_frametime_ms: Option<f64>,
    #[serde(default)]
    pub fps_p1_samples: Option<f64>,
    #[serde(default)]
    pub estimated_presented_fps: Option<f64>,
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
    #[serde(default)]
    pub fg_requested: Option<String>,
    #[serde(default)]
    pub fg_effective: Option<String>,
    #[serde(default)]
    pub fg_multiplier_effective: u32,
    #[serde(default)]
    pub card_times_detected: bool,
    #[serde(default)]
    pub between_lists_ms: Option<f64>,
    #[serde(default)]
    pub copy_queue_wait_ms: Option<f64>,
    #[serde(default)]
    pub lists_per_frame: Option<u64>,
    #[serde(default)]
    pub configured_resolution: Option<String>,
    #[serde(default)]
    pub internal_render_resolution: Option<String>,
    #[serde(default)]
    pub monitor_resolution_from_log: Option<String>,
    #[serde(default)]
    pub supersampling_mismatch: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CorrelatedIncident {
    pub signature_id: String,
    pub hresult: String,
    pub classification: String,
    pub root_cause_stage: String,
    pub summary: String,
    pub occurrences: usize,
    pub recommended_action: String,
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
    #[serde(default)]
    pub correlated_incidents: Vec<CorrelatedIncident>,
    #[serde(default)]
    pub play_log_signature: Option<String>,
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

    let play_log_signature = fs::metadata(&play_log).ok().and_then(|m| {
        let len = m.len();
        let mod_secs = m
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Some(format!("{mod_secs}:{len}"))
    });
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

    // 6. Streamed memory throttling & detecção crítica de saturação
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
            facts.push(format!("Taxa no último intervalo registrado: ~{rpm:.0} eventos/min."));
        }
        findings.push(DiagnosticFinding {
            id: "streamed-memory-refusals".into(),
            severity: "info".into(),
            status: "info".into(),
            status_label: "Orçamento de streaming observado".into(),
            category: "vram".into(),
            title: format!("Controle de orçamento de streaming ({refusals} recusas)"),
            observed_facts: facts.clone(),
            hypotheses: vec![
                "O contador inclui tentativas repetidas. Compare a margem de VRAM e as esperas da GPU no mesmo intervalo para investigar travamentos.".into(),
            ],
            recommendations: vec![
                "Comportamento esperado em GPUs de 8 GB de VRAM. Enquanto recusado, o jogo reduz temporariamente nível de LOD/mip. Trade-off: aumentar `--stream-budget` reduz pop-in mas aumenta risco de TDR/spill; diminuir evita pressão de VRAM com possível pop-in adicional.".into(),
            ],
        });

        let active_budget = telemetry.streamed_metrics.active_budget_mb.unwrap_or(0.0);
        if refusals >= 50_000 || (refusals >= 5_000 && active_budget < 2800.0) {
            findings.push(DiagnosticFinding {
                id: "pager-saturation-critical".into(),
                severity: "warning".into(),
                status: "active_confirmed".into(),
                status_label: "Saturação Crítica do Pager".into(),
                category: "vram".into(),
                title: format!("Saturação do streaming pool ({refusals} recusas) — causa direta de texturas ausentes"),
                observed_facts: vec![
                    format!("O log registrou {refusals} recusas de streaming no pool{}.", telemetry.streamed_metrics.active_budget_mb.map_or(String::new(), |b| format!(" ({b:.0} MB)"))),
                    "O próprio LARP alerta no log: `while refused, the title may show lower-detail or missing streamed models and textures`.".into(),
                ],
                hypotheses: vec![
                    "Na transição para o mundo aberto (pós-prólogo/missão da Lucia), o limite automático de ~2376 MB em GPUs 8 GB fica abaixo da demanda simultânea de terreno/ruas/NPCs.".into(),
                ],
                recommendations: vec![
                    "Ative o **Nexus Adaptive Streaming** em Mods & Boost (ou na Tela Inicial) para elevar automaticamente o orçamento seguro para ~3000–3200 MB (faixa documentada nas release notes da v1.3.0: 2500–3500 MB).".into(),
                ],
            });
        }
    }

    // 6b. Swap chain configurada acima do monitor (informativo para multi-tela/DSR)
    if telemetry.supersampling_mismatch {
        findings.push(DiagnosticFinding {
            id: "resolution-overshoot-monitor".into(),
            severity: "info".into(),
            status: "info".into(),
            status_label: "Resolução acima do monitor".into(),
            category: "gpu".into(),
            title: "Swap chain configurada acima do monitor detectado (verifique tela/espelhamento/DSR)".into(),
            observed_facts: vec![
                format!(
                    "O swap chain foi aberto em {} sobre um monitor {}{}.",
                    telemetry.configured_resolution.as_deref().unwrap_or("acima"),
                    telemetry.monitor_resolution_from_log.as_deref().unwrap_or("inferior"),
                    telemetry
                        .internal_render_resolution
                        .as_deref()
                        .map_or(String::new(), |r| format!(" (renderização interna pré-upscaler: {r})"))
                ),
            ],
            hypotheses: vec![
                "Uma swap chain 2560x1440 possui +77,78% mais pixels que 1920x1080 (reduzir para 1080p corta 43,75% dos pixels). Se estiver usando monitor secundário maior, espelhamento ou supersampling/DSR intencional, ignore este aviso.".into(),
            ],
            recommendations: vec![
                "Se não estiver usando DSR nem display secundário de maior resolução, selecione o monitor de destino correto em Configurações → Monitores ou ajuste a resolução em Gráficos.".into(),
            ],
        });
    }

    // 6c. Frame Generation solicitado vs efetivo
    if let (Some(ref req), Some(ref eff)) = (&telemetry.fg_requested, &telemetry.fg_effective) {
        if !req.eq_ignore_ascii_case(eff) {
            findings.push(DiagnosticFinding {
                id: "fg-mismatch-warning".into(),
                severity: "warning".into(),
                status: "active_confirmed".into(),
                status_label: "Divergência de Frame Generation".into(),
                category: "gpu".into(),
                title: format!("Frame Generation solicitado ({req}) difere do efetivo ({eff})"),
                observed_facts: vec![
                    format!("`settings.ini` pediu `frame_generation = {req}`, porém a camada aplicou/registrou `{eff}` no runtime."),
                ],
                hypotheses: vec![
                    "Limitação do multiplicador selecionado no backend ativo, alteração no menu F10 em runtime ou hardware sem suporte ao multiplicador pedido.".into(),
                ],
                recommendations: vec![
                    "Confira FPS Base separado de FPS Apresentado e use `2x` ou `3x` quando quiser estabilidade em 8 GB VRAM.".into(),
                ],
            });
        }
    }

    // 6d. LARP_CARD_TIMES gargalo entre command lists / Copy Queue (#4006 / #3285)
    if telemetry.card_times_detected
        && (telemetry.between_lists_ms.unwrap_or(0.0) >= 5.0
            || telemetry.copy_queue_wait_ms.unwrap_or(0.0) >= 2.0)
    {
        findings.push(DiagnosticFinding {
            id: "card-times-bottleneck".into(),
            severity: "warning".into(),
            status: "active_confirmed".into(),
            status_label: "LARP_CARD_TIMES detectou espera".into(),
            category: "gpu".into(),
            title: "Latência entre Command Lists / espera na Copy Queue (LARP_CARD_TIMES=1)".into(),
            observed_facts: vec![
                format!(
                    "Tempo entre command lists: {:.1} ms ({} listas/frame); espera pela Copy Queue: {:.1} ms.",
                    telemetry.between_lists_ms.unwrap_or(0.0),
                    telemetry.lists_per_frame.unwrap_or(0),
                    telemetry.copy_queue_wait_ms.unwrap_or(0.0)
                ),
            ],
            hypotheses: vec![
                "Submissões pequenas frequentes ou sincronização com Copy Queue (padrão investigado em larpcity/larp #3285 e #4006).".into(),
            ],
            recommendations: vec![
                "Desative `LARP_CARD_TIMES` durante gameplay normal e faça teste A/B opcional de `LARP_WAIT_SPIN_US` (50 µs) para medir se há ganho real no seu hardware.".into(),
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

    let correlated_incidents = correlate_failure_incidents(&all_text);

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
        correlated_incidents,
        play_log_signature,
    }
}

pub fn correlate_failure_incidents(all_text: &str) -> Vec<CorrelatedIncident> {
    let mut list = Vec::new();
    let lower = all_text.to_ascii_lowercase();

    let count_substr = |needle: &str| -> usize { all_text.matches(needle).count() };
    let count_ci = |needle_lower: &str| -> usize { lower.matches(needle_lower).count() };

    let c_0005 = count_ci("0x887a0005") + count_substr("-2005270523");
    if c_0005 > 0 {
        let has_cascade = lower.contains("did not reset") || lower.contains("no list for the copy queue");
        list.push(CorrelatedIncident {
            signature_id: "NEXUS-FAIL-0005".into(),
            hresult: "0x887A0005 (DXGI_ERROR_DEVICE_REMOVED)".into(),
            classification: if has_cascade {
                "Device Removed + Cascata de Command List".into()
            } else {
                "Device Removed / TDR".into()
            },
            root_cause_stage: "GPU / Driver / Shader Heap / WDDM".into(),
            summary: if has_cascade {
                "Perda do dispositivo seguida por falhas em cascata de reset/alocação de command list.".into()
            } else {
                "O driver/OS reiniciou ou removeu o dispositivo gráfico.".into()
            },
            occurrences: c_0005,
            recommended_action: "Validar Shader Heap (1024–2048 MiB), evitar saturação do WDDM e usar DRED se reincidir.".into(),
        });
    }

    let c_0006 = count_ci("0x887a0006") + count_substr("-2005270522");
    if c_0006 > 0 {
        let has_page_fault = lower.contains("page fault");
        list.push(CorrelatedIncident {
            signature_id: "NEXUS-FAIL-0006".into(),
            hresult: "0x887A0006 (DXGI_ERROR_DEVICE_HUNG)".into(),
            classification: if has_page_fault {
                "GPU Hang / Page Fault (VA fora dos heaps)".into()
            } else {
                "GPU Hang (TDR Timeout)".into()
            },
            root_cause_stage: if has_page_fault {
                "Tradução de VA / Descritor / Root Parameter".into()
            } else {
                "Execução GPU / Copy Queue Wait".into()
            },
            summary: if has_page_fault {
                "GPU leu endereço virtual inválido/não traduzido antes do TDR.".into()
            } else {
                "Submissão gráfica ou de cópia excedeu o tempo limite do driver.".into()
            },
            occurrences: c_0006,
            recommended_action: "Manter LARP v1.3.0+ ou Safe Queues em builds experimentais; não mascarar aumentando TdrDelay.".into(),
        });
    }

    let c_av = count_ci("0xc0000005") + count_substr("-1073741819");
    if c_av > 0 {
        let is_amd = lower.contains("amdxc64.dll");
        list.push(CorrelatedIncident {
            signature_id: "NEXUS-FAIL-00C5".into(),
            hresult: "0xC0000005 (ACCESS_VIOLATION)".into(),
            classification: if is_amd {
                "Access Violation no Driver/Compiler AMD (amdxc64.dll)".into()
            } else {
                "Access Violation em Memória do Processo".into()
            },
            root_cause_stage: if is_amd { "Compilação DXIL / Driver AMD" } else { "Memória / Hook".into() }.into(),
            summary: "Acesso inválido de memória registrado durante compilação ou gameplay.".into(),
            occurrences: c_av,
            recommended_action: if is_amd {
                "Habilitar Compiler Guard (`LARP_COMPILER_GUARD=1`) e atualizar driver Adrenalin.".into()
            } else {
                "Verificar integridade dos arquivos e desativar mods externos.".into()
            },
        });
    }

    let c_1047 = count_substr("ID 1047") + count_ci("updatetilemappings");
    if c_1047 > 0 {
        list.push(CorrelatedIncident {
            signature_id: "NEXUS-D3D12-1047".into(),
            hresult: "D3D12 ID 1047 (Cross-Queue Tile Race)".into(),
            classification: "Corrida entre filas durante UpdateTileMappings".into(),
            root_cause_stage: "Tiled Resources / Cross-Queue Fence".into(),
            summary: "Operação UpdateTileMappings executada enquanto recurso estava em escrita noutra queue.".into(),
            occurrences: c_1047,
            recommended_action: "Requer fence explícita antes de remapear tiles ou serialização segura na build experimental.".into(),
        });
    }

    let c_1417 = count_substr("ID 1417") + count_ci("d3d12_barrier_sync_none");
    if c_1417 > 0 {
        list.push(CorrelatedIncident {
            signature_id: "NEXUS-D3D12-1417".into(),
            hresult: "D3D12 ID 1417 (Enhanced Barrier SyncAfter=NONE)".into(),
            classification: "Violação de Enhanced Barrier".into(),
            root_cause_stage: "Resource Barrier State Tracking".into(),
            summary: "Subresource acessado após barrier com D3D12_BARRIER_SYNC_NONE no mesmo escopo.".into(),
            occurrences: c_1417,
            recommended_action: "Validar escopo de SyncBefore/SyncAfter antes de eliminar barriers.".into(),
        });
    }

    let c_1356 = count_substr("ID 1356");
    if c_1356 > 0 {
        list.push(CorrelatedIncident {
            signature_id: "NEXUS-D3D12-1356".into(),
            hresult: "D3D12 ID 1356 (Barrier-Only Command List)".into(),
            classification: "Submissões fragmentadas (somente barriers)".into(),
            root_cause_stage: "Command List Batching".into(),
            summary: "Command lists contendo exclusivamente barriers elevam overhead de submissão.".into(),
            occurrences: c_1356,
            recommended_action: "Consolidar barriers no próximo batch quando semanticamente seguro.".into(),
        });
    }

    let c_1328 = count_substr("ID 1328");
    let c_1380 = count_substr("ID 1380");
    if c_1328 > 0 || c_1380 > 0 {
        list.push(CorrelatedIncident {
            signature_id: "NEXUS-D3D12-RES".into(),
            hresult: format!("D3D12 IDs {}{}", if c_1328 > 0 { "1328 " } else { "" }, if c_1380 > 0 { "1380" } else { "" }),
            classification: "Alinhamento / Estado Inicial de Recurso Reservado".into(),
            root_cause_stage: "Texture Heap / Reserved Resource".into(),
            summary: "Divergência entre estado inicial solicitado e estado efetivo (COMMON) ou alinhamento 4 KB.".into(),
            occurrences: c_1328 + c_1380,
            recommended_action: "Consultar GetResourceAllocationInfo e rastrear promoção implícita para COMMON.".into(),
        });
    }

    list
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

    let (avg_fps, min_fps, max_fps, p95_frametime_ms, p50_frametime_ms, p99_frametime_ms, fps_p1_samples) = if samples.is_empty() {
        (None, None, None, None, None, None, None)
    } else {
        let sum_fps: f64 = samples.iter().map(|s| s.fps).sum();
        let min_f = samples.iter().map(|s| s.fps).fold(f64::INFINITY, f64::min);
        let max_f = samples.iter().map(|s| s.fps).fold(0.0, f64::max);
        let mut fts: Vec<f64> = samples.iter().map(|s| s.frametime_ms).collect();
        fts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let idx50 = ((fts.len() as f64) * 0.50).ceil() as usize;
        let idx95 = ((fts.len() as f64) * 0.95).ceil() as usize;
        let idx99 = ((fts.len() as f64) * 0.99).ceil() as usize;
        let p50 = fts.get(idx50.saturating_sub(1)).copied();
        let p95 = fts.get(idx95.saturating_sub(1)).copied();
        let p99 = fts.get(idx99.saturating_sub(1)).copied();
        let mut fps_sorted: Vec<f64> = samples.iter().map(|s| s.fps).collect();
        fps_sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let idx_low1 = ((fps_sorted.len() as f64) * 0.01).ceil() as usize;
        let low1 = fps_sorted.get(idx_low1.saturating_sub(1)).copied();
        (
            Some(((sum_fps / sample_count as f64) * 10.0).round() / 10.0),
            Some(min_f),
            Some(max_f),
            p95,
            p50,
            p99,
            low1,
        )
    };

    // Sobrescreve P50/P95/P99 com médias das linhas reais `times between presents over N frames` quando disponíveis
    let mut present_p50_sum = 0.0f64;
    let mut present_p95_sum = 0.0f64;
    let mut present_p99_sum = 0.0f64;
    let mut present_cnt = 0usize;
    if let Ok(re_pres) = Regex::new(
        r"times between presents over \d+ frames:.*?median\s+(\d+\.\d+),\s*95th percentile\s+(\d+\.\d+),\s*99th\s+(\d+\.\d+)",
    ) {
        for cap in re_pres.captures_iter(text) {
            if let (Ok(m), Ok(p95), Ok(p99)) = (
                cap[1].parse::<f64>(),
                cap[2].parse::<f64>(),
                cap[3].parse::<f64>(),
            ) {
                present_p50_sum += m;
                present_p95_sum += p95;
                present_p99_sum += p99;
                present_cnt += 1;
            }
        }
    }
    let final_p50 = if present_cnt > 0 {
        Some(((present_p50_sum / present_cnt as f64) * 10.0).round() / 10.0)
    } else {
        p50_frametime_ms
    };
    let final_p95 = if present_cnt > 0 {
        Some(((present_p95_sum / present_cnt as f64) * 10.0).round() / 10.0)
    } else {
        p95_frametime_ms
    };
    let final_p99 = if present_cnt > 0 {
        Some(((present_p99_sum / present_cnt as f64) * 10.0).round() / 10.0)
    } else {
        p99_frametime_ms
    };

    // FG solicitado vs efetivo (separa FPS Base de FPS Apresentado!)
    let fg_requested = Regex::new(r"frame_generation=([0-9a-zA-Z]+)")
        .ok()
        .and_then(|re| re.captures(text).map(|c| c[1].to_string()));
    let (fg_effective, fg_multiplier_effective) = if let Ok(re_fg) =
        Regex::new(r"frame generation by [A-Z0-9]+ at the start,\s*(\d+)\s+generated to each frame")
    {
        if let Some(cap) = re_fg.captures(text) {
            let gen_each = cap[1].parse::<u32>().unwrap_or(0);
            let mult = gen_each + 1;
            (Some(format!("{mult}x")), mult)
        } else if text.contains("frame generation: off") {
            (Some("off".to_string()), 1)
        } else {
            (None, 1)
        }
    } else {
        (None, 1)
    };
    let external_fg = text.lines().any(|line| line.contains("XeFG_Dx12::Activate SetEnabled: true")
        && line.contains("RESULT_SUCCESS"));
    let estimated_presented_fps = if external_fg { None } else {
        avg_fps.map(|f| ((f * fg_multiplier_effective as f64) * 10.0).round() / 10.0)
    };

    // LARP_CARD_TIMES parsing (se ativo)
    let mut between_lists_ms = None;
    let mut lists_per_frame = None;
    let mut copy_queue_wait_ms = None;
    if let Ok(re_bl) = Regex::new(r"between lists\s+(\d+\.\d+)\s+ms\s*\((\d+)\s+stretches per frame\)") {
        if let Some(cap) = re_bl.captures_iter(text).last() {
            between_lists_ms = cap[1].parse().ok();
            lists_per_frame = cap[2].parse().ok();
        }
    }
    if let Ok(re_cq) = Regex::new(r"(\d+\.\d+)\s+ms behind a wait for the copy queue") {
        if let Some(cap) = re_cq.captures_iter(text).last() {
            copy_queue_wait_ms = cap[1].parse().ok();
        }
    }
    let card_times_detected = between_lists_ms.is_some()
        || copy_queue_wait_ms.is_some()
        || text.contains("LARP_CARD_TIMES=1");

    // Resolução interna (render pré-upscaler) + Swap chain configurada vs monitor
    let mut configured_resolution = None;
    let mut internal_render_resolution = None;
    let mut monitor_resolution_from_log = None;
    let mut supersampling_mismatch = false;
    if let Ok(re_rnd) = Regex::new(r"(?:feature made\s+render=|max_render=)(\d+x\d+)") {
        if let Some(cap) = re_rnd.captures_iter(text).last() {
            internal_render_resolution = Some(cap[1].to_string());
        }
    }
    if let Ok(re_sw) = Regex::new(r"swap chain\s+(\d+x\d+)\s+on a\s+(\d+x\d+)\s+monitor") {
        if let Some(cap) = re_sw.captures_iter(text).last() {
            configured_resolution = Some(cap[1].to_string());
            monitor_resolution_from_log = Some(cap[2].to_string());
            if let (Some((cw, ch)), Some((mw, mh))) = (
                crate::adaptive_streaming::parse_resolution_pair(&cap[1]),
                crate::adaptive_streaming::parse_resolution_pair(&cap[2]),
            ) {
                supersampling_mismatch = cw > mw || ch > mh;
            }
        }
    }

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
    if let Some(last_interval) = text.lines().rev().find(|line| line.contains("streamed memory:") && line.contains(" refusals of ")) {
        if let Some((_, window)) = last_interval.split_once("in the last ") {
            if let (Some(count), Some(seconds)) = (streamed_metrics.refusals_count, window.split_whitespace().next().and_then(|v| v.parse::<u64>().ok()).filter(|s| *s > 0)) {
                streamed_metrics.refusals_per_minute = Some(count as f64 * 60.0 / seconds as f64);
            }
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
            p95_frametime_ms: final_p95,
            p50_frametime_ms: final_p50,
            p99_frametime_ms: final_p99,
            fps_p1_samples,
            estimated_presented_fps,
            peak_vram_mb,
            peak_shared_ram_mb,
            avg_gpu_busy_pct,
        },
        samples,
        fg_requested,
        fg_effective,
        fg_multiplier_effective,
        card_times_detected,
        between_lists_ms,
        copy_queue_wait_ms,
        lists_per_frame,
        configured_resolution,
        internal_render_resolution,
        monitor_resolution_from_log,
        supersampling_mismatch,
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
        md.push_str("# Relatório Técnico de Diagnóstico — Nexus LARP Launcher v1.0.11\n\n");
        md.push_str(&format!("- **Gerado em:** {}\n", report.analyzed_at));
        md.push_str(&format!(
            "- **Shader Heap NVIDIA:** {}\n",
            report
                .nv_heap_mb
                .map_or("Desconhecido".into(), |m| format!("{m} MiB"))
        ));
        md.push_str(&format!(
            "- **FPS Base Médio (Título):** {:?} fps | **FPS P1 das amostras:** {:?} fps | **Estimativa c/ FG ({}×):** {:?} fps\n",
            report.telemetry.aggregates.avg_fps,
            report.telemetry.aggregates.fps_p1_samples,
            report.telemetry.fg_multiplier_effective,
            report.telemetry.aggregates.estimated_presented_fps
        ));
        md.push_str(&format!(
            "- **Frametime P50 / P95 / P99 por intervalo (estimativa):** {:?} / {:?} / {:?} ms\n",
            report.telemetry.aggregates.p50_frametime_ms,
            report.telemetry.aggregates.p95_frametime_ms,
            report.telemetry.aggregates.p99_frametime_ms
        ));
        md.push_str(&format!(
            "- **FG Solicitado vs Efetivo:** {:?} vs {:?}\n",
            report.telemetry.fg_requested, report.telemetry.fg_effective
        ));
        md.push_str(&format!(
            "- **VRAM observada:** {:?} MB / {:?} MB (pico {:?} MB) | **Recusas Pager:** {:?}\n\n",
            report.telemetry.vram_used_mb,
            report.telemetry.vram_budget_mb,
            report.telemetry.aggregates.peak_vram_mb,
            report.telemetry.streamed_refusals_count
        ));
        if !report.correlated_incidents.is_empty() {
            md.push_str("## Incidentes Correlacionados (Failure Intelligence)\n\n");
            for inc in &report.correlated_incidents {
                md.push_str(&format!(
                    "- **{}** [{}] ({}x) — {}: {}\n",
                    inc.signature_id, inc.hresult, inc.occurrences, inc.classification, inc.summary
                ));
            }
            md.push('\n');
        }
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

    #[test]
    fn detects_pager_saturation_resolution_mismatch_fg_and_card_times() {
        let base = std::env::temp_dir().join(format!("nexus-diag-v10-{}", std::process::id()));
        let logs = base.join("logs");
        let data = base.join("data").join("7952987A");
        fs::create_dir_all(&logs).unwrap();
        fs::create_dir_all(&data).unwrap();
        let sample = "\
settings       E:\\Data\\settings.ini: 30 of 103 options set: resolution=2560x1440, frame_generation=4x
dlss           DLSS: feature made render=960x544 output=1920x1080 perf_quality=0 preset=\"E\"
dlss           frame generation by DLSS at the start, 1 generated to each frame (2x)
2026-12-09T05:27:01.605152Z  INFO larp_gpu::host: swap chain 2560x1440 on a 1920x1080 monitor (larger than the monitor: scaled down to show)
2026-12-09T06:28:39.078799Z  INFO larp_gpu::host: times between presents over 108 frames: shortest 25.8 ms, median 48.7, 95th percentile 57.2, 99th 82.7, longest 118.4;
2026-12-09T06:28:39.078922Z  INFO larp_gpu::host: 21.0 fps, 47.7 ms/frame (8.7 ms preparing: copies 0.1 ms 0.3 MB; 11.7 ms on the GPU), 4591 draws/frame; dropped per frame: 0 without a host pipeline (0 being made), 0 indirect executions; the card about 97% busy
2026-12-09T06:28:39.078950Z  INFO larp_gpu::host:   card memory, the system's count: the card's own in use 6814 MB of a budget of 6878 MB, the PC's shared with the card in use 1223 MB of 23770 MB
2026-12-09T05:29:55.996415Z  INFO larp_gpu::pager: streamed memory: 21871167 refusals of 5430816.0 MB in all for the title's budget and 0 of 0.0 MB for room in the arena in the last 60 s (in use 2375.9 MB of a 2376.0 MB budget, automatic for this card's memory)
between lists 9.8 ms (240 stretches per frame)
submission sent and not begun 7.5 ms (3.4 ms behind a wait for the copy queue)
ID 1047 UpdateTileMappings 0x887A0006 GPU page fault
";
        fs::write(logs.join("play.log"), sample).unwrap();
        let rep = analyze_logs(
            &base.to_string_lossy(),
            &base.join("data").to_string_lossy(),
            &base.join("cache").to_string_lossy(),
            "7952987A",
        );
        assert_eq!(rep.telemetry.aggregates.p50_frametime_ms, Some(48.7));
        assert_eq!(rep.telemetry.aggregates.p95_frametime_ms, Some(57.2));
        assert_eq!(rep.telemetry.aggregates.p99_frametime_ms, Some(82.7));
        assert_eq!(rep.telemetry.fg_requested.as_deref(), Some("4x"));
        assert_eq!(rep.telemetry.fg_effective.as_deref(), Some("2x"));
        assert_eq!(rep.telemetry.fg_multiplier_effective, 2);
        assert_eq!(rep.telemetry.aggregates.estimated_presented_fps, Some(42.0));
        assert!(rep.telemetry.supersampling_mismatch);
        assert_eq!(rep.telemetry.internal_render_resolution.as_deref(), Some("960x544"));
        assert!(rep.play_log_signature.is_some());
        assert!(rep.telemetry.card_times_detected);
        assert_eq!(rep.telemetry.between_lists_ms, Some(9.8));
        assert_eq!(rep.telemetry.lists_per_frame, Some(240));
        assert_eq!(rep.telemetry.copy_queue_wait_ms, Some(3.4));
        assert!(rep.findings.iter().any(|f| f.id == "pager-saturation-critical"));
        assert!(rep.findings.iter().any(|f| f.id == "resolution-overshoot-monitor"));
        assert!(rep.findings.iter().any(|f| f.id == "fg-mismatch-warning"));
        assert!(rep.findings.iter().any(|f| f.id == "card-times-bottleneck"));
        assert!(rep.correlated_incidents.iter().any(|i| i.signature_id == "NEXUS-FAIL-0006"));
        assert!(rep.correlated_incidents.iter().any(|i| i.signature_id == "NEXUS-D3D12-1047"));

        let _ = fs::remove_dir_all(&base);
    }
}
