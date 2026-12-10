use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::adaptive_streaming::{
    compute_adaptive_streaming_plan, AdaptiveStreamingInput, AdaptiveStreamingPlan,
};
use crate::atomic::atomic_write_str;
use crate::config::LauncherConfig;
use crate::ini::load_ini;
use crate::larp_install::{read_title_id_from_game_dir, validate_larp_dir};
use crate::profiles::LaunchProfile;

#[derive(Debug, Clone, Serialize)]
pub struct EffectiveValue {
    pub value: String,
    pub source: String, // "cli" | "env" | "ini" | "default"
}

#[derive(Debug, Clone, Serialize)]
pub struct EffectiveSettings {
    pub console: EffectiveValue,
    pub resolution: EffectiveValue,
    pub frame_rate: EffectiveValue,
    pub upscaler: EffectiveValue,
    pub upscaler_mode: EffectiveValue,
    pub upscaler_sharpening: EffectiveValue,
    pub frame_generation: EffectiveValue,
    pub frame_generator: EffectiveValue,
    pub reflex: EffectiveValue,
    pub texture_detail: EffectiveValue,
    pub display_mode: EffectiveValue,
    pub perf_overlay: EffectiveValue,
    pub stream_budget: EffectiveValue,
    pub card_budget: EffectiveValue,
    pub nvapi_cvv: EffectiveValue,
    pub controls_mode: EffectiveValue,
    pub prompts_mode: EffectiveValue,
    pub ds_triggers: EffectiveValue,
    pub active_profile_id: String,
    pub matched_profile_id: Option<String>,
    pub profile_in_sync: bool,
    pub profile_drift_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LaunchPreview {
    pub larp_exe: String,
    pub game_exe: String,
    pub args: Vec<String>,
    pub env_vars: Vec<(String, String)>,
    pub effective_data_dir: String,
    pub effective_cache_dir: String,
    pub effective_pipeline_cache_dir: String,
    pub title_id: String,
    pub ini_paths: Vec<String>,
    pub full_command_line: String,
    pub warnings: Vec<String>,
}

fn pick_ini_or_default(
    val: Option<&str>,
    default_val: &str,
    source_if_present: &str,
) -> EffectiveValue {
    match val.map(str::trim).filter(|s| !s.is_empty()) {
        Some(v) => EffectiveValue {
            value: v.to_string(),
            source: source_if_present.to_string(),
        },
        None => EffectiveValue {
            value: default_val.to_string(),
            source: "default".to_string(),
        },
    }
}

fn normalize_overlay(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "0" | "off" => "0".to_string(),
        "mini" | "small" => "mini".to_string(),
        "1" | "full" | "on" => "1".to_string(),
        other => other.to_string(),
    }
}

pub fn resolve_effective_settings(
    cfg: &LauncherConfig,
    profiles: &[LaunchProfile],
) -> EffectiveSettings {
    let host_vendor = crate::hardware::detect_gpu_vendor_fast();
    let runtime_dir = crate::config::active_runtime_dir(cfg, &host_vendor);
    let val = validate_larp_dir(
        &runtime_dir,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let larp_dir = Path::new(runtime_dir.trim());
    let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
    let title_data = Path::new(&val.effective_data_dir).join(&title_id);

    let set_doc = load_ini(&title_data.join("settings.ini"));
    let opt_doc = load_ini(&larp_dir.join("options.ini"));
    let ms_doc = load_ini(&title_data.join("menu_style.ini"));

    // Padrão adotado pelo launcher quando `console` está ausente em menu_style.ini é `series-s`.
    let console = pick_ini_or_default(ms_doc.get("", "console"), "series-s", "ini");
    let display_mode = pick_ini_or_default(ms_doc.get("", "display_mode"), "windowed", "ini");

    let perf_overlay = match ms_doc.get("", "perf_overlay").map(str::trim).filter(|s| !s.is_empty()) {
        Some(v) => EffectiveValue {
            value: normalize_overlay(v),
            source: "ini".to_string(),
        },
        None => EffectiveValue {
            value: "0".to_string(),
            source: "default".to_string(),
        },
    };

    // Frame rate: `options.ini` gera `LARP_FRAME_RATE` se estiver em 30/40/60; fallback `[picture].frame_rate`.
    let frame_rate = if let Some(fr_opt) = opt_doc
        .get("", "frame_rate")
        .map(str::trim)
        .filter(|s| matches!(*s, "30" | "40" | "60"))
    {
        EffectiveValue {
            value: fr_opt.to_string(),
            source: "env".to_string(),
        }
    } else {
        pick_ini_or_default(set_doc.get("picture", "frame_rate"), "60", "ini")
    };

    // Stream budget: `options.ini` (`--stream-budget`) tem precedência sobre `menu_style.ini`.
    let stream_budget = if let Some(sb_opt) = opt_doc
        .get("", "stream_budget")
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        EffectiveValue {
            value: sb_opt.to_string(),
            source: if sb_opt == "default" {
                "ini".to_string()
            } else {
                "cli".to_string()
            },
        }
    } else {
        pick_ini_or_default(ms_doc.get("", "stream_budget"), "default", "ini")
    };

    let card_budget = pick_ini_or_default(ms_doc.get("", "card_budget"), "", "ini");

    let resolution = pick_ini_or_default(set_doc.get("picture", "resolution"), "default", "ini");
    let upscaler = pick_ini_or_default(set_doc.get("picture", "upscaler"), "default", "ini");
    let upscaler_mode =
        pick_ini_or_default(set_doc.get("picture", "upscaler_mode"), "default", "ini");
    let upscaler_sharpening =
        pick_ini_or_default(set_doc.get("picture", "upscaler_sharpening"), "default", "ini");
    let frame_generation =
        pick_ini_or_default(set_doc.get("picture", "frame_generation"), "default", "ini");
    let frame_generator =
        pick_ini_or_default(set_doc.get("picture", "frame_generator"), "default", "ini");
    let reflex = pick_ini_or_default(set_doc.get("picture", "reflex"), "default", "ini");
    let texture_detail =
        pick_ini_or_default(set_doc.get("picture", "texture_detail"), "default", "ini");
    let nvapi_cvv = pick_ini_or_default(set_doc.get("picture", "nvapi_cvv"), "default", "ini");

    let controls_mode = pick_ini_or_default(ms_doc.get("", "controls"), "auto", "env");
    let prompts_mode = pick_ini_or_default(ms_doc.get("", "prompts"), "auto", "env");
    let ds_triggers = pick_ini_or_default(ms_doc.get("", "ds_triggers"), "1", "env");

    let active_prof = profiles.iter().find(|p| p.id == cfg.active_profile_id);
    let mut drift_fields = Vec::new();
    if let Some(p) = active_prof {
        if !console.value.eq_ignore_ascii_case(p.console.trim()) {
            drift_fields.push("console".to_string());
        }
        if !resolution.value.eq_ignore_ascii_case(p.resolution.trim()) {
            drift_fields.push("resolution".to_string());
        }
        if !frame_rate.value.eq_ignore_ascii_case(p.frame_rate.trim()) {
            drift_fields.push("frame_rate".to_string());
        }
        if !upscaler.value.eq_ignore_ascii_case(p.upscaler.trim()) {
            drift_fields.push("upscaler".to_string());
        }
        if !upscaler_mode.value.eq_ignore_ascii_case(p.upscaler_mode.trim()) {
            drift_fields.push("upscaler_mode".to_string());
        }
        if !frame_generation
            .value
            .eq_ignore_ascii_case(p.frame_generation.trim())
        {
            drift_fields.push("frame_generation".to_string());
        }
        if !display_mode.value.eq_ignore_ascii_case(p.display_mode.trim()) {
            drift_fields.push("display_mode".to_string());
        }
        if normalize_overlay(&perf_overlay.value) != normalize_overlay(&p.perf_overlay) {
            drift_fields.push("perf_overlay".to_string());
        }
        let sb_expected = if p.stream_budget.trim().is_empty() {
            "default"
        } else {
            p.stream_budget.trim()
        };
        if !stream_budget.value.eq_ignore_ascii_case(sb_expected) {
            drift_fields.push("stream_budget".to_string());
        }
    } else {
        drift_fields.push("active_profile_id".to_string());
    }

    let matched_profile_id = profiles
        .iter()
        .find(|p| {
            console.value.eq_ignore_ascii_case(p.console.trim())
                && resolution.value.eq_ignore_ascii_case(p.resolution.trim())
                && frame_rate.value.eq_ignore_ascii_case(p.frame_rate.trim())
                && upscaler.value.eq_ignore_ascii_case(p.upscaler.trim())
                && upscaler_mode.value.eq_ignore_ascii_case(p.upscaler_mode.trim())
                && frame_generation
                    .value
                    .eq_ignore_ascii_case(p.frame_generation.trim())
                && display_mode.value.eq_ignore_ascii_case(p.display_mode.trim())
        })
        .map(|p| p.id.clone());

    EffectiveSettings {
        console,
        resolution,
        frame_rate,
        upscaler,
        upscaler_mode,
        upscaler_sharpening,
        frame_generation,
        frame_generator,
        reflex,
        texture_detail,
        display_mode,
        perf_overlay,
        stream_budget,
        card_budget,
        nvapi_cvv,
        controls_mode,
        prompts_mode,
        ds_triggers,
        active_profile_id: cfg.active_profile_id.clone(),
        matched_profile_id,
        profile_in_sync: drift_fields.is_empty(),
        profile_drift_fields: drift_fields,
    }
}

/// Resolve o preset DLSS (`LARP_DLSS_PRESET`) no LARP v1.3.0+:
/// `E` usa o modelo CNN rápido (~3-6 ms mais rápido e ~120 MB menos VRAM que o Transformer `M` padrão).
pub fn effective_dlss_preset(
    cfg: &LauncherConfig,
    effective_edition: &str,
    gpu_vram_mb: u64,
) -> Option<&'static str> {
    if effective_edition == "amd" {
        return None;
    }
    match cfg.dlss_preset.trim().to_ascii_uppercase().as_str() {
        "E" => Some("E"),
        "J" => Some("J"),
        "K" => Some("K"),
        "M" => Some("M"),
        "" | "AUTO" => {
            if gpu_vram_mb > 0
                && gpu_vram_mb <= 8_500
                && (cfg.mod_fps_boost
                    || (cfg.mod_quality_fps_boost
                        && matches!(
                            cfg.mod_quality_fps_tier.as_str(),
                            "high_fps" | "ultra_40fps"
                        )))
            {
                Some("E")
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Limite seguro de `LARP_KEPT_MIPS_MB` (em MiB de VRAM): em GPUs <= 8.5 GB trava em `128 MiB`
/// (em vez de ~297 MiB automático ou `0` que causava pisca-pisca), mantendo o cache de mipmaps ativo
/// e liberando ~170 MiB extras de headroom contra o cliff de 2 FPS no WDDM.
pub fn safe_kept_mips_mb_for_vram(requested_mb: u32, gpu_vram_mb: u64) -> Option<u32> {
    if gpu_vram_mb > 0 && gpu_vram_mb <= 8_500 {
        Some(128)
    } else if requested_mb == 0 {
        None
    } else if gpu_vram_mb > 8_500 && gpu_vram_mb <= 12_500 {
        Some(requested_mb.clamp(256, 512))
    } else {
        Some(requested_mb.clamp(256, 1024))
    }
}

/// Resolve o diretório de cache isolado por versão do LARP para evitar reconstruir/invalidar shaders ao trocar entre versões (ex.: v1.2.3 <-> v1.2.4).
pub fn resolve_versioned_cache_dir(
    base_cache_dir: &str,
    larp_version: Option<&str>,
    isolate_by_version: bool,
) -> String {
    let base_trimmed = base_cache_dir.trim();
    if !isolate_by_version || base_trimmed.is_empty() {
        return base_trimmed.to_string();
    }
    let Some(raw_ver) = larp_version.map(str::trim).filter(|s| !s.is_empty()) else {
        return base_trimmed.to_string();
    };
    if raw_ver.eq_ignore_ascii_case("desconhecida") || raw_ver.eq_ignore_ascii_case("unknown") {
        return base_trimmed.to_string();
    }

    let safe_ver: String = raw_ver
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if safe_ver.is_empty() {
        return base_trimmed.to_string();
    }

    let base_path = Path::new(base_trimmed);
    let marker = base_path.join(".nexus-cache-version.txt");
    if let Ok(existing) = fs::read_to_string(&marker) {
        let owner = existing.trim();
        if !owner.is_empty() {
            if owner.eq_ignore_ascii_case(&safe_ver) {
                return base_trimmed.to_string();
            }
            return base_path
                .join("versions")
                .join(&safe_ver)
                .to_string_lossy()
                .to_string();
        }
    }

    if base_path.is_dir() {
        let _ = atomic_write_str(&marker, &safe_ver);
    }
    base_trimmed.to_string()
}

fn sustained_vram_pressure(samples: &[crate::diagnostics::TelemetrySample]) -> bool {
    samples.windows(3).any(|window| window.iter().all(|sample| {
        let pressured = sample.vram_budget_mb.zip(sample.vram_used_mb)
            .is_some_and(|(budget, used)| budget > 0 && (used > budget ||
                (budget.saturating_sub(used) < 256 && sample.gpu_busy_pct.unwrap_or(0) >= 95)));
        pressured && sample.fps > 0.0 && sample.fps < 20.0
    }) && window.windows(2).all(|pair| {
        let gap = pair[1].elapsed_sec.saturating_sub(pair[0].elapsed_sec);
        (1..=15).contains(&gap)
    }))
}

pub fn build_adaptive_streaming_plan_for_config(cfg: &LauncherConfig) -> AdaptiveStreamingPlan {
    let host_vendor = crate::hardware::detect_gpu_vendor_fast();
    let runtime_dir_str = crate::config::active_runtime_dir(cfg, &host_vendor);
    let larp_dir = Path::new(runtime_dir_str.trim());
    let game_dir = Path::new(cfg.game_dir.trim());
    let val = validate_larp_dir(
        &runtime_dir_str,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let title_id = read_title_id_from_game_dir(game_dir);
    let title_data = Path::new(&val.effective_data_dir).join(&title_id);
    let set_doc = load_ini(&title_data.join("settings.ini"));
    let configured_resolution = set_doc
        .get("picture", "resolution")
        .unwrap_or("default")
        .trim()
        .to_string();

    let gpu_vram_mb = crate::hardware::detect_gpu_vram_mb();
    let total_ram_mb = crate::hardware::detect_total_ram_mb();
    let dxgi_mem = crate::hardware::query_dxgi_memory_snapshot();
    let (wddm_budget_mb, wddm_used_mb) = dxgi_mem
        .as_ref()
        .map(|d| (d.local_budget_mb, d.local_usage_mb))
        .unwrap_or((0, 0));

    let nvme_free_gb = crate::hardware::detect_storage_free_gb_fast(&val.effective_cache_dir).unwrap_or(0.0);

    let monitors = crate::hardware::list_monitors();
    let (resolved_monitor, _) =
        crate::hardware::resolve_target_monitor(&cfg.game_monitor_id, &monitors);
    let (monitor_width, monitor_height, target_monitor_name) = resolved_monitor
        .map(|m| (m.width, m.height, Some(m.friendly_name)))
        .unwrap_or((1920, 1080, None));

    // Leitura leve direta do play.log sem disparar PowerShell/nv-profile durante previews
    let log_summary = crate::preview_telemetry::preview_telemetry(&larp_dir.join("logs"));
    let pager_refusals_last_run = log_summary.streamed_refusals_count.unwrap_or(0);
    let last_stream_budget_mb = log_summary
        .streamed_metrics
        .active_budget_mb
        .map(|b| b.round() as u64);

    compute_adaptive_streaming_plan(&AdaptiveStreamingInput {
        gpu_vram_mb,
        total_ram_mb,
        wddm_budget_mb: if wddm_budget_mb > 0 {
            wddm_budget_mb
        } else {
            log_summary.vram_budget_mb.unwrap_or(0)
        },
        wddm_used_mb,
        background_vram_mb: None,
        monitor_width,
        monitor_height,
        target_monitor_name,
        configured_resolution,
        nvme_free_gb,
        nvme_cache_limit_gb: cfg.nvme_cache_limit_gb,
        memory_profile: cfg.memory_profile.clone(),
        pager_refusals_last_run,
        last_stream_budget_mb,
        experimental_wait_spin_us: cfg.experimental_wait_spin_us,
        sustained_vram_pressure: sustained_vram_pressure(&log_summary.samples),
    })
}

pub fn build_launch_preview(cfg: &LauncherConfig, execute: bool) -> LaunchPreview {
    let host_vendor = crate::hardware::detect_gpu_vendor_fast();
    let effective_edition = crate::config::effective_larp_edition(cfg, &host_vendor);
    let runtime_engine = crate::config::effective_runtime_engine(cfg);
    let runtime_dir_str = crate::config::active_runtime_dir(cfg, &host_vendor);
    let larp_dir = Path::new(runtime_dir_str.trim());
    let game_dir = Path::new(cfg.game_dir.trim());
    let (larp_exe, detected_kind) = crate::larp_install::resolve_runtime_exe(larp_dir)
        .unwrap_or_else(|| {
            if runtime_engine == "doomsday" {
                (larp_dir.join("bin").join("doomsday.exe"), "doomsday")
            } else {
                (larp_dir.join("bin").join("larp.exe"), "larp")
            }
        });
    let is_doomsday = runtime_engine == "doomsday" || detected_kind == "doomsday";
    let game_exe = game_dir.join("game_scarlett_master.exe");

    let val = validate_larp_dir(
        &runtime_dir_str,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let effective_cache_dir = resolve_versioned_cache_dir(
        &val.effective_cache_dir,
        val.build_info.as_ref().map(|b| b.version.as_str()),
        cfg.mod_shader_isolate_cache_by_version,
    );
    let title_id = read_title_id_from_game_dir(game_dir);
    let title_data = Path::new(&val.effective_data_dir).join(&title_id);
    let set_path = title_data.join("settings.ini");
    let opt_path = larp_dir.join("options.ini");
    let ms_path = title_data.join("menu_style.ini");

    let set_doc = load_ini(&set_path);
    let opt_doc = load_ini(&opt_path);
    let ms_doc = load_ini(&ms_path);

    let effective_pipeline_cache_dir = cfg
        .persistent_pipeline_cache_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "default")
        .map(str::to_string)
        .or_else(|| {
            set_doc
                .get("layer", "pipeline_cache_dir")
                .map(str::trim)
                .filter(|s| !s.is_empty() && *s != "default")
                .map(str::to_string)
        })
        .unwrap_or_else(|| {
            Path::new(&effective_cache_dir)
                .join("pipelines")
                .to_string_lossy()
                .to_string()
        });

    let console = ms_doc.get("", "console").unwrap_or("series-s").trim().to_string();
    let stream_budget = opt_doc
        .get("", "stream_budget")
        .or_else(|| ms_doc.get("", "stream_budget"))
        .unwrap_or("default")
        .trim()
        .to_string();
    let card_budget = ms_doc.get("", "card_budget").unwrap_or("").trim().to_string();
    let perf_overlay = ms_doc
        .get("", "perf_overlay")
        .map(normalize_overlay)
        .unwrap_or_else(|| "0".to_string());
    let display_mode = ms_doc
        .get("", "display_mode")
        .unwrap_or("windowed")
        .trim()
        .to_string();
    let controls_mode = ms_doc.get("", "controls").unwrap_or("auto").trim().to_string();
    let ds_triggers = ms_doc.get("", "ds_triggers").unwrap_or("1").trim().to_string();
    let prompts = ms_doc.get("", "prompts").unwrap_or("auto").trim().to_string();

    let mut env_vars: Vec<(String, String)> = if is_doomsday {
        let mut dd = vec![
            ("DOOMSDAY_CACHE_DIR".to_string(), effective_cache_dir.clone()),
            ("DOOMSDAY_DATA_DIR".to_string(), val.effective_data_dir.clone()),
            (
                "DOOMSDAY_DLSS_PATH".to_string(),
                larp_dir.join("bin").join("dlss").to_string_lossy().to_string(),
            ),
            (
                "DOOMSDAY_FSR_PATH".to_string(),
                larp_dir.join("bin").join("fsr").to_string_lossy().to_string(),
            ),
            ("NO_COLOR".to_string(), "1".to_string()),
        ];
        if !cfg.doomsday_owned_addons.eq_ignore_ascii_case("none") {
            dd.push((
                "DOOMSDAY_OWNED".to_string(),
                "9PN4LLBR8RCH,9PLVSSH8849X".to_string(),
            ));
        }
        let streamline_dir = larp_dir.join("bin").join("streamline");
        if streamline_dir.is_dir() {
            dd.push((
                "DOOMSDAY_STREAMLINE_DIR".to_string(),
                streamline_dir.to_string_lossy().to_string(),
            ));
        }
        if cfg.doomsday_audio_fix {
            dd.push(("DOOMSDAY_RECORD_SIDE".to_string(), "off".to_string()));
        }
        if cfg.larp_trainer_enabled {
            dd.push(("DOOMSDAY_MODMENU".to_string(), "1".to_string()));
        }
        if cfg.diag_dred {
            dd.push(("DOOMSDAY_D3D12_DRED".to_string(), "1".to_string()));
        }
        if let Some(res) = set_doc.get("picture", "resolution").map(str::trim) {
            if !res.is_empty() && res != "default" {
                dd.push(("DOOMSDAY_RESOLUTION".to_string(), res.to_string()));
            }
        }
        if let Some(fr) = opt_doc.get("", "frame_rate").map(str::trim) {
            if matches!(fr, "30" | "40" | "60") {
                dd.push(("DOOMSDAY_FRAME_RATE".to_string(), fr.to_string()));
            }
        }
        dd
    } else {
        vec![
            ("LARP_CACHE_DIR".to_string(), effective_cache_dir.clone()),
            ("LARP_DATA_DIR".to_string(), val.effective_data_dir.clone()),
            (
                "LARP_DLSS_PATH".to_string(),
                larp_dir.join("bin").join("dlss").to_string_lossy().to_string(),
            ),
            (
                "LARP_FSR_PATH".to_string(),
                larp_dir.join("bin").join("fsr").to_string_lossy().to_string(),
            ),
            (
                "LARP_TRAINER".to_string(),
                if cfg.larp_trainer_enabled { "1" } else { "0" }.to_string(),
            ),
            ("LARP_PERF_OVERLAY".to_string(), perf_overlay),
            ("LARP_DISPLAY_MODE".to_string(), display_mode),
            ("LARP_DS_TRIGGERS".to_string(), ds_triggers),
            ("LARP_PROMPTS".to_string(), prompts),
        ]
    };

    let exec_mode = cfg.execution_mode.trim().to_ascii_lowercase();
    let is_original_mode = exec_mode == "original";
    let is_research_mode = exec_mode == "nexus_research";
    let adaptive_plan = if !is_doomsday && !is_original_mode {
        Some(build_adaptive_streaming_plan_for_config(cfg))
    } else {
        None
    };

    if !is_doomsday {
        if cfg.larp_hdr_enabled {
            env_vars.push(("LARP_HDR".to_string(), "1".to_string()));
        }

        if !controls_mode.is_empty() && controls_mode != "auto" {
            env_vars.push(("LARP_CONTROLS".to_string(), controls_mode));
        }

        if let Some(ref pcd) = cfg.persistent_pipeline_cache_dir {
            let trimmed = pcd.trim();
            if !trimmed.is_empty() && trimmed != "default" {
                env_vars.push(("LARP_PIPELINE_CACHE_DIR".to_string(), trimmed.to_string()));
            }
        }

        if let Some(fr) = opt_doc.get("", "frame_rate").map(str::trim) {
            if matches!(fr, "30" | "40" | "60") {
                env_vars.push(("LARP_FRAME_RATE".to_string(), fr.to_string()));
            }
        }

        if cfg.diag_dred {
            env_vars.push(("LARP_D3D12_DRED".to_string(), "1".to_string()));
        }
        if cfg.diag_byte_views_off {
            env_vars.push(("LARP_BYTE_VIEWS".to_string(), "0".to_string()));
        }
        if cfg.diag_shader_replace_off {
            env_vars.push(("LARP_SHADER_REPLACE".to_string(), "0".to_string()));
        }
        if is_research_mode || cfg.diag_card_times {
            env_vars.push(("LARP_CARD_TIMES".to_string(), "1".to_string()));
        }
        if (is_research_mode && cfg.diag_d3d12_debug) || (!is_original_mode && cfg.diag_d3d12_debug) {
            env_vars.push(("LARP_D3D12_DEBUG".to_string(), "1".to_string()));
        }
    }

    // Mod 1: Turbo Cache de Shaders & Pipelines + Nexus Turbo Booster Unificado (NVIDIA & AMD)
    if !is_doomsday && !is_original_mode && (cfg.mod_shader_turbo_cache || cfg.nexus_booster_enabled) {
        let threads = if cfg.nexus_booster_enabled {
            "max"
        } else {
            match cfg.mod_shader_preload_threads.trim().to_ascii_lowercase().as_str() {
                "medium" | "med" => "medium",
                "high" => "high",
                _ => "max",
            }
        };
        let gpu_vram_mb = crate::hardware::detect_gpu_vram_mb();
        let req_mips = if cfg.nexus_booster_enabled {
            1024
        } else {
            cfg.mod_shader_kept_mips_mb
        };
        let keep_all_graphics = if cfg.mod_shader_preload_all_pso && !cfg.nexus_booster_enabled {
            "1"
        } else {
            "0"
        };
        for (k, v) in [
            ("LARP_KEEP_GRAPHICS_PIPELINES", keep_all_graphics),
            ("LARP_KEEP_WORLD_LOAD", "1"),
            ("LARP_KEEP_DRAWN_PIPELINES", "1"),
            ("LARP_PIPELINE_HOLD_PRIORITY", "normal"),
            ("LARP_PIPELINE_BLOBS", "1"),
            ("LARP_PRELOAD_THREADS", threads),
        ] {
            if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == k) {
                existing.1 = v.to_string();
            } else {
                env_vars.push((k.to_string(), v.to_string()));
            }
        }
        let mips_mb = if cfg.adaptive_streaming_enabled && adaptive_plan.as_ref().is_some_and(|plan| plan.constrained_by_last_session) {
            Some(128)
        } else if cfg.memory_profile.eq_ignore_ascii_case("texture_integrity")
            && gpu_vram_mb > 0
            && gpu_vram_mb <= 8_500
        {
            Some(256)
        } else {
            safe_kept_mips_mb_for_vram(req_mips, gpu_vram_mb)
        };
        if let Some(mb) = mips_mb {
            let mb_s = mb.to_string();
            if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == "LARP_KEPT_MIPS_MB") {
                existing.1 = mb_s;
            } else {
                env_vars.push(("LARP_KEPT_MIPS_MB".to_string(), mb_s));
            }
        }
        if cfg.nexus_booster_enabled {
            for (k, v) in [
                ("LARP_AUDIO_LOCK", "1"),
                ("LARP_OPT_RELEASE_HELD", "1"),
                ("LARP_OPT_SKIP_UNTOUCHED_LISTS", "1"),
                ("LARP_CORES", "fast"),
                ("LARP_DSP_REVERB", "0"),
                ("LARP_XMA_PRIORITY", "1"),
                ("LARP_HELPER_PRIORITY", "1"),
                ("LARP_DSTORAGE_STAGING_MB", "64"),
            ] {
                if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == k) {
                    existing.1 = v.to_string();
                } else {
                    env_vars.push((k.to_string(), v.to_string()));
                }
            }
            if let Some(ref plan) = adaptive_plan {
                let ds_gb = plan.recommended_dstorage_cache_gb.to_string();
                if let Some(existing) =
                    env_vars.iter_mut().find(|(ek, _)| ek == "LARP_DSTORAGE_CACHE_GB")
                {
                    existing.1 = ds_gb;
                } else {
                    env_vars.push(("LARP_DSTORAGE_CACHE_GB".to_string(), ds_gb));
                }
                if let Some(spin_us) = plan.recommended_wait_spin_us {
                    let spin_s = spin_us.to_string();
                    if let Some(existing) =
                        env_vars.iter_mut().find(|(ek, _)| ek == "LARP_WAIT_SPIN_US")
                    {
                        existing.1 = spin_s;
                    } else {
                        env_vars.push(("LARP_WAIT_SPIN_US".to_string(), spin_s));
                    }
                }
            }
            if cfg.doomsday_safe_queues {
                if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == "LARP_ONE_QUEUE") {
                    existing.1 = "1".to_string();
                } else {
                    env_vars.push(("LARP_ONE_QUEUE".to_string(), "1".to_string()));
                }
            }
        }
    }

    if is_doomsday && (cfg.doomsday_safe_queues || effective_edition == "amd") {
        for (k, v) in [
            ("DOOMSDAY_COPIES_ON_GRAPHICS", "1"),
            ("DOOMSDAY_ONE_QUEUE", "1"),
        ] {
            if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == k) {
                existing.1 = v.to_string();
            } else {
                env_vars.push((k.to_string(), v.to_string()));
            }
        }
    }

    if is_doomsday && cfg.nexus_booster_enabled {
        let wc_keep_mb = if crate::hardware::detect_total_ram_mb() >= 20_000 {
            "512"
        } else {
            "256"
        };
        for (k, v) in [
            ("DOOMSDAY_CORES", "fast"),
            ("DOOMSDAY_FEED_MERGE", "1"),
            ("DOOMSDAY_SEND_ONCE", "1"),
            ("DOOMSDAY_WC_KEEP_MB", wc_keep_mb),
            ("DOOMSDAY_DSTORAGE_CACHE_GB", "8"),
        ] {
            if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == k) {
                existing.1 = v.to_string();
            } else {
                env_vars.push((k.to_string(), v.to_string()));
            }
        }
    }

    // Correção de segurança para GPUs AMD: evita tentar usar DLSS quando settings.ini ainda aponta para `dlss`.
    let mut dlss_on_amd_redirected = false;
    if effective_edition == "amd" {
        let cur_upscaler = set_doc
            .get("picture", "upscaler")
            .unwrap_or("default")
            .trim()
            .to_ascii_lowercase();
        let cur_fg_gen = set_doc
            .get("picture", "frame_generator")
            .unwrap_or("default")
            .trim()
            .to_ascii_lowercase();
        let prefix = if is_doomsday { "DOOMSDAY" } else { "LARP" };
        if cur_upscaler == "dlss" {
            let k = format!("{prefix}_UPSCALER");
            if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == &k) {
                existing.1 = "fsr".to_string();
            } else {
                env_vars.push((k, "fsr".to_string()));
            }
            dlss_on_amd_redirected = true;
        }
        if cur_fg_gen == "dlss" {
            let k = format!("{prefix}_FRAME_GENERATOR");
            if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == &k) {
                existing.1 = "fsr".to_string();
            } else {
                env_vars.push((k, "fsr".to_string()));
            }
            dlss_on_amd_redirected = true;
        }
    }

    // MFG Unlocker (menu_style.ini ou Mod 3 Qualidade + Alto FPS)
    let mfg_from_ini = ms_doc.get("", "mfg_unlocker").is_some_and(|v| v.trim() == "1");
    if !is_doomsday && (mfg_from_ini || (cfg.mod_quality_fps_boost && cfg.mod_quality_fps_mfg_unlocker)) {
        if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == "LARP_MFG_UNLOCKER") {
            existing.1 = "1".to_string();
        } else {
            env_vars.push(("LARP_MFG_UNLOCKER".to_string(), "1".to_string()));
        }
    }

    // Flags pré-carregadas da edição AMD (`iceboerg00/larp-amd`)
    if !is_doomsday && effective_edition == "amd" {
        let mut set_env = |k: &str, v: &str| {
            if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == k) {
                existing.1 = v.to_string();
            } else {
                env_vars.push((k.to_string(), v.to_string()));
            }
        };

        set_env(
            "LARP_COMPILER_GUARD",
            if cfg.nexus_booster_enabled || cfg.amd_compiler_guard { "1" } else { "0" },
        );
        if cfg.nexus_booster_enabled || cfg.amd_pipeline_hold_drawn {
            set_env("LARP_PIPELINE_HOLD", "drawn");
        }

        let xess_dir = [
            larp_dir.join("bin").join("xess"),
            larp_dir.join("xess"),
            larp_dir.join("bin"),
        ]
        .into_iter()
        .find(|d| d.join("libxess_fg.dll").is_file());

        let fg_mode_ini = set_doc
            .get("picture", "frame_generation")
            .unwrap_or("default")
            .trim()
            .to_ascii_lowercase();
        let fg_gen_ini = set_doc
            .get("picture", "frame_generator")
            .unwrap_or("default")
            .trim()
            .to_ascii_lowercase();
        let fg_backend = if fg_mode_ini == "off" || fg_gen_ini == "off" {
            "off".to_string()
        } else if fg_gen_ini == "fsr" {
            "fsr".to_string()
        } else if fg_gen_ini == "xess" {
            "xess".to_string()
        } else {
            cfg.amd_fg_backend.trim().to_ascii_lowercase()
        };
        match fg_backend.as_str() {
            "xess" if fg_mode_ini != "off" => {
                if let Some(dir) = xess_dir {
                    set_env("LARP_XESS_PATH", &dir.to_string_lossy());
                    let xess_mult = match cfg.mod_quality_fps_fg.trim().to_ascii_lowercase().as_str()
                    {
                        "3x" | "3" => "3",
                        "4x" | "4" => "4",
                        _ => "2",
                    };
                    set_env("LARP_XESS_FG", xess_mult);
                } else {
                    set_env("LARP_FRAME_GENERATOR", "fsr");
                }
            }
            "fsr" => {
                set_env("LARP_FRAME_GENERATOR", "fsr");
            }
            _ => {
                if cfg.amd_antilag2 {
                    set_env("LARP_ANTILAG2", "1");
                }
            }
        }
    }

    // AMD Anti-Lag 2 também pode ser habilitado manualmente quando não estiver em FG na edição NVIDIA/Intel se AMD GPU
    if !is_doomsday && effective_edition != "amd" && cfg.amd_antilag2 {
        let fg_off = set_doc
            .get("picture", "frame_generation")
            .unwrap_or("off")
            .trim()
            .eq_ignore_ascii_case("off");
        if fg_off {
            env_vars.push(("LARP_ANTILAG2".to_string(), "1".to_string()));
        }
    }

    // Preset DLSS (`LARP_DLSS_PRESET=E/K/M`): em 8 GB com Alto FPS / Ultra 40+, usa `E` automaticamente quando em Auto.
    if !is_doomsday && !is_original_mode {
        let gpu_vram_mb = crate::hardware::detect_gpu_vram_mb();
        if let Some(preset) = effective_dlss_preset(cfg, effective_edition, gpu_vram_mb) {
            if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == "LARP_DLSS_PRESET") {
                existing.1 = preset.to_string();
            } else {
                env_vars.push(("LARP_DLSS_PRESET".to_string(), preset.to_string()));
            }
        }
    }

    // Clamp automático seguro de resolução se settings.ini estiver maior que o monitor (ex.: 1440p num monitor 1080p)
    let mut resolution_clamped_msg: Option<String> = None;
    if !is_doomsday && !is_original_mode && cfg.auto_clamp_oversized_resolution {
        if let Some(ref plan) = adaptive_plan {
            if plan.resolution_exceeds_monitor {
                if let Some(ref clamped) = plan.suggested_clamp_resolution {
                    if let Some(existing) =
                        env_vars.iter_mut().find(|(ek, _)| ek == "LARP_RESOLUTION")
                    {
                        existing.1 = clamped.clone();
                    } else {
                        env_vars.push(("LARP_RESOLUTION".to_string(), clamped.clone()));
                    }
                    let over = plan.pixel_overshoot_pct.unwrap_or(0.0);
                    let red = plan.pixel_reduction_pct.unwrap_or(0.0);
                    resolution_clamped_msg = Some(format!(
                        "Auto-ajuste de resolução: swap chain configurada em {} (+{over:.2}% pixels acima do monitor {}); alinhada para {} via LARP_RESOLUTION (redução de {red:.2}% dos pixels).",
                        plan.configured_resolution, plan.monitor_resolution, clamped
                    ));
                }
            }
        }
    }

    for (k, v) in &cfg.custom_larp_env {
        let key = k.trim();
        let val_s = v.trim();
        if (key.starts_with("LARP_") || key.starts_with("DOOMSDAY_")) && !val_s.is_empty() {
            if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == key) {
                existing.1 = val_s.to_string();
            } else {
                env_vars.push((key.to_string(), val_s.to_string()));
            }
        }
    }

    let mut args = vec![
        "run".to_string(),
        game_exe.to_string_lossy().to_string(),
    ];
    if execute {
        args.push("--execute".to_string());
    }
    if console.eq_ignore_ascii_case("series-s") {
        args.push("--console".to_string());
        args.push("series-s".to_string());
    }
    let mut adaptive_stream_msg: Option<String> = None;
    if stream_budget != "default"
        && !stream_budget.is_empty()
        && stream_budget.chars().all(|c| c.is_ascii_digit())
    {
        args.push("--stream-budget".to_string());
        args.push(stream_budget);
    } else if !is_doomsday && !is_original_mode && cfg.adaptive_streaming_enabled {
        if let Some(ref plan) = adaptive_plan {
            if plan.recommended_stream_budget_mb >= 2500 {
                args.push("--stream-budget".to_string());
                args.push(plan.recommended_stream_budget_mb.to_string());
                adaptive_stream_msg = Some(format!(
                    "Nexus Adaptive Streaming: aplicando --stream-budget {} MB (perfil adaptativo).",
                    plan.recommended_stream_budget_mb
                ));
            }
        }
    }
    if !is_doomsday && !card_budget.is_empty() && card_budget.chars().all(|c| c.is_ascii_digit()) {
        args.push("--card-budget".to_string());
        args.push(card_budget);
    }
    if execute && !cfg.play_intro_video {
        args.push("--".to_string());
        args.push("-skipToIIS".to_string());
    }

    let quoted_args: Vec<String> = args
        .iter()
        .map(|a| {
            if a.contains(' ') {
                format!("\"{a}\"")
            } else {
                a.clone()
            }
        })
        .collect();
    let full_command_line = format!("\"{}\" {}", larp_exe.display(), quoted_args.join(" "));

    let mut warnings = Vec::new();
    if dlss_on_amd_redirected {
        warnings.push(
            "Perfil AMD ativo com `dlss` no settings.ini: redirecionado automaticamente para `fsr` em tempo de execução.".to_string(),
        );
    }
    if let Some(msg) = resolution_clamped_msg {
        warnings.push(msg);
    }
    if let Some(msg) = adaptive_stream_msg {
        warnings.push(msg);
    }
    if is_research_mode || cfg.diag_card_times {
        warnings.push(
            "Sessão Diagnóstica (`LARP_CARD_TIMES=1`) ativa: registra tempos detalhados de filas e command lists no log; não use esta sessão como benchmark final de FPS.".to_string(),
        );
    }
    if cfg.persistent_data_dir.as_deref().map(str::trim).unwrap_or("").is_empty() {
        warnings.push(
            "Os dados persistentes ainda apontam para o padrão dentro da pasta do LARP. Considere separar usando o Assistente de Armazenamento.".to_string(),
        );
    }

    LaunchPreview {
        larp_exe: larp_exe.to_string_lossy().to_string(),
        game_exe: game_exe.to_string_lossy().to_string(),
        args,
        env_vars,
        effective_data_dir: val.effective_data_dir,
        effective_cache_dir,
        effective_pipeline_cache_dir,
        title_id,
        ini_paths: vec![
            set_path.to_string_lossy().to_string(),
            opt_path.to_string_lossy().to_string(),
            ms_path.to_string_lossy().to_string(),
        ],
        full_command_line,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_sustained_sub_twenty_fps_over_budget_without_requiring_full_gpu_load() {
        let mut samples: Vec<_> = (0..3).map(|index| crate::diagnostics::TelemetrySample {
            index, timestamp: None, elapsed_sec: index as u64 * 5, fps: 14.0,
            frametime_ms: 71.4, gpu_busy_pct: Some(74), pipelines_being_made: None,
            vram_used_mb: Some(7511), vram_budget_mb: Some(6910), shared_ram_mb: Some(1287),
        }).collect();
        assert!(sustained_vram_pressure(&samples));
        samples[1].fps = 20.0;
        assert!(!sustained_vram_pressure(&samples));
        samples[1].fps = 14.0;
        samples[2].elapsed_sec = 100;
        assert!(!sustained_vram_pressure(&samples));
        samples[2].elapsed_sec = 10;
        samples[0].vram_used_mb = Some(6000);
        assert!(!sustained_vram_pressure(&samples));
    }
    use crate::profiles::builtin_profiles;
    use std::fs;

    #[test]
    fn resolves_effective_settings_and_detects_profile_drift() {
        let base = std::env::temp_dir().join(format!("nexus-eff-test-{}", std::process::id()));
        let larp = base.join("larp");
        let game = base.join("game");
        let data = larp.join("data").join("7952987A");
        fs::create_dir_all(larp.join("bin")).unwrap();
        fs::create_dir_all(&game).unwrap();
        fs::create_dir_all(&data).unwrap();
        fs::write(
            data.join("menu_style.ini"),
            "display_mode = borderless\n", // console omitido -> padrão Series S
        )
        .unwrap();
        fs::write(
            data.join("settings.ini"),
            "[picture]\nresolution = 1280x720\n",
        )
        .unwrap();
        fs::write(
            larp.join("options.ini"),
            "frame_rate = 60\nstream_budget = default\n",
        )
        .unwrap();

        let cfg = LauncherConfig {
            larp_dir: larp.to_string_lossy().to_string(),
            game_dir: game.to_string_lossy().to_string(),
            active_profile_id: "series-s-padrao".to_string(),
            ..Default::default()
        };

        let profiles = builtin_profiles();
        let eff = resolve_effective_settings(&cfg, &profiles);
        assert_eq!(eff.console.value, "series-s");
        assert_eq!(eff.console.source, "default");
        assert!(!eff.profile_in_sync);
        assert!(eff.profile_drift_fields.contains(&"resolution".to_string()));

        // Agora aplica perfil series-s-padrao completo para sincronizar
        fs::write(
            data.join("menu_style.ini"),
            "console = series-s\ndisplay_mode = borderless\nperf_overlay = 0\n",
        )
        .unwrap();
        fs::write(
            data.join("settings.ini"),
            "[picture]\nresolution = default\nframe_rate = 60\nupscaler = dlss\nupscaler_mode = balanced\nframe_generation = off\n",
        )
        .unwrap();
        fs::write(
            larp.join("options.ini"),
            "frame_rate = 60\nstream_budget = default\n",
        )
        .unwrap();
        let eff2 = resolve_effective_settings(&cfg, &profiles);
        assert_eq!(eff2.console.value, "series-s");
        assert_eq!(eff2.console.source, "ini");
        assert!(eff2.profile_in_sync);

        let preview = build_launch_preview(&cfg, false);
        assert!(preview.args.contains(&"--console".to_string()));
        assert!(preview.args.contains(&"series-s".to_string()));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn shader_turbo_fast_boot_and_versioned_cache_vault() {
        let base = std::env::temp_dir().join(format!("nexus-cache-vault-test-{}", std::process::id()));
        let larp = base.join("larp");
        let game = base.join("game");
        let cache = larp.join("cache");
        fs::create_dir_all(larp.join("bin")).unwrap();
        fs::create_dir_all(&game).unwrap();
        fs::create_dir_all(&cache).unwrap();

        let base_str = cache.to_string_lossy().to_string();
        assert_eq!(
            resolve_versioned_cache_dir(&base_str, Some("v1.2.3"), true),
            base_str
        );
        let expected_v124 = cache.join("versions").join("v1.2.4").to_string_lossy().to_string();
        assert_eq!(
            resolve_versioned_cache_dir(&base_str, Some("v1.2.4"), true),
            expected_v124
        );
        // Ao voltar para v1.2.3, reutiliza o cache original intacto
        assert_eq!(
            resolve_versioned_cache_dir(&base_str, Some("v1.2.3"), true),
            base_str
        );

        let mut cfg = LauncherConfig {
            larp_dir: larp.to_string_lossy().to_string(),
            game_dir: game.to_string_lossy().to_string(),
            mod_shader_turbo_cache: true,
            mod_shader_preload_all_pso: false,
            ..Default::default()
        };
        let p_fast = build_launch_preview(&cfg, false);
        assert!(p_fast
            .env_vars
            .contains(&("LARP_KEEP_GRAPHICS_PIPELINES".to_string(), "0".to_string())));
        assert!(p_fast
            .env_vars
            .contains(&("LARP_KEEP_DRAWN_PIPELINES".to_string(), "1".to_string())));
        assert!(p_fast
            .env_vars
            .contains(&("LARP_KEEP_WORLD_LOAD".to_string(), "1".to_string())));
        assert!(!p_fast
            .env_vars
            .contains(&("LARP_KEPT_MIPS_MB".to_string(), "0".to_string())));

        cfg.mod_shader_preload_all_pso = true;
        let p_full = build_launch_preview(&cfg, false);
        assert!(p_full
            .env_vars
            .contains(&("LARP_KEEP_GRAPHICS_PIPELINES".to_string(), "1".to_string())));

        assert_eq!(safe_kept_mips_mb_for_vram(4096, 8192), Some(128));
        assert_eq!(safe_kept_mips_mb_for_vram(0, 7896), Some(128));
        assert_eq!(safe_kept_mips_mb_for_vram(4096, 16384), Some(1024));
        assert_eq!(safe_kept_mips_mb_for_vram(512, 16384), Some(512));
        assert_eq!(safe_kept_mips_mb_for_vram(4096, 12288), Some(512));
        assert_eq!(safe_kept_mips_mb_for_vram(0, 16384), None);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn amd_edition_injects_compiler_guard_and_pipeline_hold() {
        let base = std::env::temp_dir().join(format!("nexus-amd-env-test-{}", std::process::id()));
        let larp = base.join("larp");
        let game = base.join("game");
        fs::create_dir_all(larp.join("bin")).unwrap();
        fs::create_dir_all(&game).unwrap();

        let cfg = LauncherConfig {
            larp_dir: larp.to_string_lossy().to_string(),
            game_dir: game.to_string_lossy().to_string(),
            larp_edition: "amd".to_string(),
            amd_compiler_guard: true,
            amd_pipeline_hold_drawn: true,
            amd_fg_backend: "off".to_string(),
            amd_antilag2: true,
            ..Default::default()
        };
        let preview = build_launch_preview(&cfg, false);
        assert!(preview
            .env_vars
            .contains(&("LARP_COMPILER_GUARD".to_string(), "1".to_string())));
        assert!(preview
            .env_vars
            .contains(&("LARP_PIPELINE_HOLD".to_string(), "drawn".to_string())));
        assert!(preview
            .env_vars
            .contains(&("LARP_ANTILAG2".to_string(), "1".to_string())));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn nexus_booster_emits_larp_130_flags_and_amd_safety_override() {
        let base = std::env::temp_dir().join(format!("nexus-larp130-env-test-{}", std::process::id()));
        let larp_dir = base.join("larp");
        let game = base.join("game");
        fs::create_dir_all(larp_dir.join("bin")).unwrap();
        fs::write(larp_dir.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::create_dir_all(&game).unwrap();

        let mut cfg_larp = LauncherConfig {
            runtime_engine: "larp".to_string(),
            larp_edition: "nvidia".to_string(),
            larp_dir: larp_dir.to_string_lossy().to_string(),
            game_dir: game.to_string_lossy().to_string(),
            nexus_booster_enabled: true,
            doomsday_safe_queues: false,
            ..Default::default()
        };
        let p_larp = build_launch_preview(&cfg_larp, true);
        assert!(p_larp.larp_exe.ends_with("larp.exe"));
        assert!(p_larp
            .env_vars
            .contains(&("LARP_AUDIO_LOCK".to_string(), "1".to_string())));
        assert!(p_larp
            .env_vars
            .contains(&("LARP_OPT_RELEASE_HELD".to_string(), "1".to_string())));
        assert!(p_larp
            .env_vars
            .contains(&("LARP_OPT_SKIP_UNTOUCHED_LISTS".to_string(), "1".to_string())));
        assert!(p_larp
            .env_vars
            .contains(&("LARP_CORES".to_string(), "fast".to_string())));
        assert!(p_larp
            .env_vars
            .contains(&("LARP_DSP_REVERB".to_string(), "0".to_string())));
        assert!(p_larp
            .env_vars
            .contains(&("LARP_XMA_PRIORITY".to_string(), "1".to_string())));
        assert!(p_larp
            .env_vars
            .contains(&("LARP_HELPER_PRIORITY".to_string(), "1".to_string())));
        assert!(p_larp
            .env_vars
            .contains(&("LARP_DSTORAGE_STAGING_MB".to_string(), "64".to_string())));
        assert!(!p_larp.env_vars.iter().any(|(k, _)| k == "LARP_ONE_QUEUE"));
        for unsafe_key in [
            "LARP_COPY_MEMO",
            "LARP_QUAD_PREWARM",
            "LARP_WAIT_SPIN_US",
            "LARP_PIPELINE_WAIT_MS",
            "LARP_NO_TEARING",
        ] {
            assert!(
                !p_larp.env_vars.iter().any(|(k, _)| k == unsafe_key),
                "Flag experimental instável não deve ser injetada: {unsafe_key}"
            );
        }

        // Escudo Fila Única opt-in (LARP_ONE_QUEUE=1) e legado runtime_engine='doomsday' resolve para LARP
        cfg_larp.runtime_engine = "doomsday".to_string();
        cfg_larp.doomsday_safe_queues = true;
        cfg_larp.larp_edition = "amd".to_string();
        let data = larp_dir.join("data").join("7952987A");
        fs::create_dir_all(&data).unwrap();
        fs::write(
            data.join("settings.ini"),
            "[picture]\nupscaler = dlss\nframe_generator = dlss\n",
        )
        .unwrap();
        let p_amd_override = build_launch_preview(&cfg_larp, true);
        assert!(p_amd_override.larp_exe.ends_with("larp.exe"));
        assert!(p_amd_override
            .env_vars
            .contains(&("LARP_ONE_QUEUE".to_string(), "1".to_string())));
        assert!(p_amd_override
            .env_vars
            .contains(&("LARP_UPSCALER".to_string(), "fsr".to_string())));
        assert!(p_amd_override
            .env_vars
            .contains(&("LARP_FRAME_GENERATOR".to_string(), "fsr".to_string())));
        assert!(p_amd_override
            .warnings
            .iter()
            .any(|w| w.contains("settings.ini")));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn amd_fsr_frame_generator_in_ini_is_not_overridden_by_xess() {
        let base = std::env::temp_dir().join(format!("nexus-amd-fsr-fg-{}", std::process::id()));
        let larp = base.join("larp-amd");
        let game = base.join("game");
        let data = larp.join("data").join("7952987A");
        fs::create_dir_all(larp.join("bin").join("xess")).unwrap();
        fs::write(larp.join("bin").join("xess").join("libxess_fg.dll"), b"MZ").unwrap();
        fs::write(larp.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&game).unwrap();
        fs::write(
            data.join("settings.ini"),
            "[picture]\nupscaler = fsr\nframe_generation = 2x\nframe_generator = fsr\n",
        )
        .unwrap();

        let cfg = LauncherConfig {
            runtime_engine: "larp".to_string(),
            larp_edition: "amd".to_string(),
            amd_fg_backend: "xess".to_string(),
            larp_dir: larp.to_string_lossy().to_string(),
            game_dir: game.to_string_lossy().to_string(),
            ..Default::default()
        };
        let p = build_launch_preview(&cfg, true);
        assert!(p
            .env_vars
            .contains(&("LARP_FRAME_GENERATOR".to_string(), "fsr".to_string())));
        assert!(!p.env_vars.iter().any(|(k, _)| k == "LARP_XESS_FG"));

        assert_eq!(effective_dlss_preset(&cfg, "amd", 8192), None);
        let mut nv_cfg = LauncherConfig {
            mod_quality_fps_boost: true,
            mod_quality_fps_tier: "ultra_40fps".to_string(),
            ..Default::default()
        };
        assert_eq!(effective_dlss_preset(&nv_cfg, "nvidia", 7896), Some("E"));
        assert_eq!(effective_dlss_preset(&nv_cfg, "nvidia", 16384), None);
        nv_cfg.dlss_preset = "K".to_string();
        assert_eq!(effective_dlss_preset(&nv_cfg, "nvidia", 16384), Some("K"));
        nv_cfg.dlss_preset = "M".to_string();
        assert_eq!(effective_dlss_preset(&nv_cfg, "nvidia", 7896), Some("M"));

        let _ = fs::remove_dir_all(&base);
    }
}
