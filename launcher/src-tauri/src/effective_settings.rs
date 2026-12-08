use std::fs;
use std::path::Path;

use serde::Serialize;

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
    let val = validate_larp_dir(
        &cfg.larp_dir,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let larp_dir = Path::new(cfg.larp_dir.trim());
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

/// Limite seguro de `LARP_KEPT_MIPS_MB` (em MiB de VRAM): em GPUs <= 8.5 GB retorna `0`
/// para não reter mipmaps extras na VRAM e evitar colapso WDDM para ~2 FPS.
pub fn safe_kept_mips_mb_for_vram(requested_mb: u32, gpu_vram_mb: u64) -> u32 {
    if gpu_vram_mb > 0 && gpu_vram_mb <= 8_500 {
        0
    } else {
        requested_mb.clamp(0, 2048)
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

pub fn build_launch_preview(cfg: &LauncherConfig, execute: bool) -> LaunchPreview {
    let larp_dir = Path::new(cfg.larp_dir.trim());
    let game_dir = Path::new(cfg.game_dir.trim());
    let larp_exe = larp_dir.join("bin").join("larp.exe");
    let game_exe = game_dir.join("game_scarlett_master.exe");

    let val = validate_larp_dir(
        &cfg.larp_dir,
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

    let mut env_vars = vec![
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
        ("LARP_TRAINER".to_string(), if cfg.larp_trainer_enabled { "1" } else { "0" }.to_string()),
        ("LARP_PERF_OVERLAY".to_string(), perf_overlay),
        ("LARP_DISPLAY_MODE".to_string(), display_mode),
        ("LARP_DS_TRIGGERS".to_string(), ds_triggers),
        ("LARP_PROMPTS".to_string(), prompts),
    ];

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

    // Mod 1: Turbo Cache de Shaders & Pipelines (variáveis reais do LARP em make.rs / blobs.rs / mips.rs)
    if cfg.mod_shader_turbo_cache {
        let threads = match cfg.mod_shader_preload_threads.trim().to_ascii_lowercase().as_str() {
            "medium" | "med" => "medium",
            "high" => "high",
            _ => "max",
        };
        let gpu_vram_mb = crate::hardware::detect_gpu_vram_mb();
        let mips_mb = safe_kept_mips_mb_for_vram(cfg.mod_shader_kept_mips_mb, gpu_vram_mb).to_string();
        // Por padrão mantém LARP_KEEP_GRAPHICS_PIPELINES=0 para que o LARP pule ~83k blobs já em cache no boot,
        // mantendo residentes os pipelines desenhados e os do carregamento do mundo sem travar a inicialização.
        let keep_all_graphics = if cfg.mod_shader_preload_all_pso {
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
            ("LARP_KEPT_MIPS_MB", mips_mb.as_str()),
        ] {
            if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == k) {
                existing.1 = v.to_string();
            } else {
                env_vars.push((k.to_string(), v.to_string()));
            }
        }
    }

    // MFG Unlocker (menu_style.ini ou Mod 3 Qualidade + Alto FPS)
    let mfg_from_ini = ms_doc.get("", "mfg_unlocker").is_some_and(|v| v.trim() == "1");
    if mfg_from_ini || (cfg.mod_quality_fps_boost && cfg.mod_quality_fps_mfg_unlocker) {
        if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == "LARP_MFG_UNLOCKER") {
            existing.1 = "1".to_string();
        } else {
            env_vars.push(("LARP_MFG_UNLOCKER".to_string(), "1".to_string()));
        }
    }

    // Flags pré-carregadas da edição AMD (`iceboerg00/larp-amd`)
    let host_vendor = crate::hardware::detect_gpu_vendor_fast();
    let effective_edition = crate::config::effective_larp_edition(cfg, &host_vendor);
    if effective_edition == "amd" {
        let mut set_env = |k: &str, v: &str| {
            if let Some(existing) = env_vars.iter_mut().find(|(ek, _)| ek == k) {
                existing.1 = v.to_string();
            } else {
                env_vars.push((k.to_string(), v.to_string()));
            }
        };

        set_env(
            "LARP_COMPILER_GUARD",
            if cfg.amd_compiler_guard { "1" } else { "0" },
        );
        if cfg.amd_pipeline_hold_drawn {
            set_env("LARP_PIPELINE_HOLD", "drawn");
        }

        let xess_dir = [
            larp_dir.join("bin").join("xess"),
            larp_dir.join("xess"),
            larp_dir.join("bin"),
        ]
        .into_iter()
        .find(|d| d.join("libxess_fg.dll").is_file());

        let fg_backend = cfg.amd_fg_backend.trim().to_ascii_lowercase();
        match fg_backend.as_str() {
            "xess" => {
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
                // `amd_fg_backend == "off"`: permite AMD Anti-Lag 2 quando habilitado.
                if cfg.amd_antilag2 {
                    set_env("LARP_ANTILAG2", "1");
                }
            }
        }
    }

    for (k, v) in &cfg.custom_larp_env {
        let key = k.trim();
        let val_s = v.trim();
        if key.starts_with("LARP_") && !val_s.is_empty() {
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
    if stream_budget != "default"
        && !stream_budget.is_empty()
        && stream_budget.chars().all(|c| c.is_ascii_digit())
    {
        args.push("--stream-budget".to_string());
        args.push(stream_budget);
    }
    if !card_budget.is_empty() && card_budget.chars().all(|c| c.is_ascii_digit()) {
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

        cfg.mod_shader_preload_all_pso = true;
        let p_full = build_launch_preview(&cfg, false);
        assert!(p_full
            .env_vars
            .contains(&("LARP_KEEP_GRAPHICS_PIPELINES".to_string(), "1".to_string())));

        assert_eq!(safe_kept_mips_mb_for_vram(4096, 8192), 0);
        assert_eq!(safe_kept_mips_mb_for_vram(4096, 16384), 2048);
        assert_eq!(safe_kept_mips_mb_for_vram(512, 16384), 512);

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
}
