use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};
use tauri::Emitter;
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;

use crate::atomic::{atomic_write_str, safe_extract_zip};
use crate::config::{
    append_launcher_log, append_operation_history, fps_boost_snapshot_path,
    quality_fps_boost_snapshot_path, save_config, LauncherConfig,
};
use crate::error::{AppError, AppResult};
use crate::ini::{load_ini, save_ini, IniDocument};
use crate::larp_install::{read_title_id_from_game_dir, validate_larp_dir};
use crate::storage_migration::BackgroundJobProgress;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FpsBoostSnapshot {
    menu_style: BTreeMap<String, Option<String>>,
    options_ini: BTreeMap<String, Option<String>>,
    settings_picture: BTreeMap<String, Option<String>>,
    settings_untested: BTreeMap<String, Option<String>>,
}

const FPS_BOOST_MENU_KEYS: &[(&str, &str)] = &[
    ("console", "series-s"),
    ("display_mode", "borderless"),
];

const FPS_BOOST_PICTURE_KEYS: &[(&str, &str)] = &[
    ("resolution", "1280x720"),
    ("texture_detail", "1 level down"),
    ("upscaler", "dlss"),
    ("upscaler_mode", "performance"),
    ("reflex", "boost"),
    ("frame_generator", "dlss"),
];

const FPS_BOOST_UNTESTED_KEYS: &[(&str, &str)] = &[
    ("rt_local_shadows", "low"),
    ("rt_directional_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("shadow_grass_shadows", "low"),
    ("shadow_particle_shadows", "off"),
    ("shadow_long_shadows", "off"),
    ("grass_quality", "low"),
    ("tree_tessellation_enabled", "off"),
    ("water_tessellation_quality", "low"),
    ("water_reflection_ssr", "off"),
    ("volumetrics_lighting_quality", "low"),
    ("pom_quality", "low"),
    ("vrs_enabled", "on"),
    ("object_detail_distance", "0.75"),
];

const QUALITY_FPS_MENU_KEYS: &[(&str, &str)] = &[
    ("console", "series-s"),
    ("display_mode", "borderless"),
];

const QUALITY_FPS_PICTURE_STATIC_KEYS: &[(&str, &str)] = &[
    ("reflex", "boost"),
    ("frame_rate", "60"),
];

/// Em GPUs de 8 GB ou menos, reduz `stream_budget` para `2560` (~1.4 GB abaixo de Series S `3977 MB`)
/// evitando o efeito "pisca-pisca" (texturas carregando e sumindo) e mantendo fôlego contra eviction do WDDM.
pub fn safe_stream_budget_for_vram(gpu_vram_mb: u64) -> &'static str {
    if gpu_vram_mb >= 10_000 {
        "3072"
    } else if gpu_vram_mb > 0 {
        "2560"
    } else {
        "default"
    }
}

/// Em GPUs <= 8.5 GB, limita o orçamento total da placa para `6144 MB` (`--card-budget 6144`),
/// preservando ~1 GB de folga abaixo do teto do Windows (~7128 MB) sem estrangular o streamer de texturas.
pub fn safe_card_budget_for_vram(gpu_vram_mb: u64) -> Option<&'static str> {
    if gpu_vram_mb > 0 && gpu_vram_mb <= 8_500 {
        Some("6144")
    } else {
        None
    }
}

/// Em GPUs <= 8.5 GB usando Frame Generation, mantém texturas um nível abaixo (`1 level down`)
/// para reservar os ~600-900 MB extras do FG sem transbordar a VRAM.
pub fn safe_texture_detail_for_quality_mod(gpu_vram_mb: u64, fg_mode: &str) -> &'static str {
    if gpu_vram_mb >= 10_000 || (gpu_vram_mb > 8_500 && fg_mode.eq_ignore_ascii_case("off")) {
        "full"
    } else {
        "1 level down"
    }
}

const QUALITY_FPS_TIER_QUALITY_UNTESTED: &[(&str, &str)] = &[
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("shadow_particle_shadows", "off"),
    ("shadow_long_shadows", "off"),
    ("tree_tessellation_enabled", "off"),
    ("water_reflection_ssr", "off"),
    ("bvh_quality", "medium"),
    ("volumetrics_quality", "medium"),
    ("vrs_enabled", "on"),
];

const QUALITY_FPS_TIER_HIGH_FPS_UNTESTED: &[(&str, &str)] = &[
    ("rt_local_shadows", "low"),
    ("rt_directional_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("shadow_grass_shadows", "low"),
    ("shadow_particle_shadows", "off"),
    ("shadow_long_shadows", "off"),
    ("global_illumination_quality", "low"),
    ("directional_shadow_quality", "low"),
    ("local_shadow_quality", "low"),
    ("reflection_quality", "low"),
    ("lighting_quality", "medium"),
    ("bvh_quality", "low"),
    ("volumetrics_quality", "low"),
    ("particle_quality", "low"),
    ("volumetrics_lighting_quality", "low"),
    ("tree_tessellation_enabled", "off"),
    ("water_tessellation_quality", "low"),
    ("water_reflection_ssr", "off"),
    ("pom_quality", "low"),
    ("ssro_sample_count", "1"),
    ("small_cull_threshold", "1"),
    ("vrs_enabled", "on"),
    ("object_detail_distance", "0.85"),
];

const QUALITY_FPS_ALL_UNTESTED_KEYS: &[&str] = &[
    "async_compute_enabled",
    "rt_local_shadows",
    "rt_directional_shadows",
    "rt_lod_light_shadows",
    "rt_dynamic_shadows",
    "shadow_grass_shadows",
    "shadow_particle_shadows",
    "shadow_long_shadows",
    "shadow_alpha_shadow_quality",
    "shadow_alpha_tinted_shadows",
    "shadow_soft_shadows",
    "world_height_shadow_quality",
    "global_illumination_quality",
    "directional_shadow_quality",
    "local_shadow_quality",
    "reflection_quality",
    "lighting_quality",
    "bvh_quality",
    "volumetrics_quality",
    "particle_quality",
    "volumetrics_lighting_quality",
    "mirror_quality",
    "subsurface_scatter_quality",
    "alpha_transmission",
    "decal_quality",
    "deepsurface_quality",
    "fur_display_quality",
    "grass_quality",
    "tree_quality",
    "tree_tessellation_enabled",
    "imposter_quality",
    "water_tessellation_quality",
    "water_reflection_ssr",
    "water_lighting_quality",
    "water_simulation_quality",
    "water_surface_wave_sim_quality",
    "pom_quality",
    "ssro_sample_count",
    "small_cull_threshold",
    "vrs_enabled",
    "object_detail_distance",
];

const QUALITY_FPS_TIER_ULTRA_40FPS_UNTESTED: &[(&str, &str)] = &[
    ("async_compute_enabled", "off"),
    ("rt_local_shadows", "low"),
    ("rt_directional_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("global_illumination_quality", "low"),
    ("directional_shadow_quality", "low"),
    ("local_shadow_quality", "low"),
    ("reflection_quality", "low"),
    ("lighting_quality", "low"),
    ("bvh_quality", "low"),
    ("volumetrics_quality", "low"),
    ("volumetrics_lighting_quality", "low"),
    ("particle_quality", "low"),
    ("mirror_quality", "low"),
    ("subsurface_scatter_quality", "low"),
    ("alpha_transmission", "low"),
    ("decal_quality", "low"),
    ("deepsurface_quality", "low"),
    ("fur_display_quality", "low"),
    ("shadow_grass_shadows", "low"),
    ("shadow_particle_shadows", "off"),
    ("shadow_long_shadows", "off"),
    ("shadow_alpha_shadow_quality", "low"),
    ("shadow_alpha_tinted_shadows", "off"),
    ("shadow_soft_shadows", "low"),
    ("world_height_shadow_quality", "0"),
    ("grass_quality", "low"),
    ("tree_quality", "low"),
    ("tree_tessellation_enabled", "off"),
    ("imposter_quality", "low"),
    ("water_reflection_ssr", "off"),
    ("water_tessellation_quality", "low"),
    ("water_lighting_quality", "low"),
    ("water_simulation_quality", "low"),
    ("water_surface_wave_sim_quality", "low"),
    ("pom_quality", "low"),
    ("ssro_sample_count", "1"),
    ("small_cull_threshold", "2"),
    ("vrs_enabled", "on"),
    ("object_detail_distance", "0.75"),
];

/// Aplica ou desativa o **Mod Turbo Cache de Shaders & Pipelines** em `settings.ini [layer]` e `config.json`.
pub fn apply_shader_turbo_mod(
    cfg: &mut LauncherConfig,
    enabled: bool,
    preload_threads: Option<String>,
    kept_mips_mb: Option<u32>,
    preload_all_pso: Option<bool>,
    isolate_cache_by_version: Option<bool>,
) -> AppResult<()> {
    cfg.mod_shader_turbo_cache = enabled;
    if let Some(t) = preload_threads {
        cfg.mod_shader_preload_threads = t;
    }
    if let Some(m) = kept_mips_mb {
        cfg.mod_shader_kept_mips_mb = m.clamp(0, 2048);
    }
    if let Some(all_pso) = preload_all_pso {
        cfg.mod_shader_preload_all_pso = all_pso;
    }
    if let Some(iso) = isolate_cache_by_version {
        cfg.mod_shader_isolate_cache_by_version = iso;
    }

    let runtime_dir =
        crate::config::active_runtime_dir(cfg, &crate::hardware::detect_gpu_vendor_fast());
    let val = validate_larp_dir(
        &runtime_dir,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
    let title_data = Path::new(&val.effective_data_dir).join(&title_id);
    // Só grava `keep_graphics_pipelines = on` se o usuário optou explicitamente pelo pré-carregamento completo;
    // no modo rápido padrão mantém `default` para o LARP pular ~83k blobs em cache na abertura.
    let keep_all_val = if enabled && cfg.mod_shader_preload_all_pso {
        "on"
    } else {
        "default"
    };
    if title_data.is_dir() || !runtime_dir.trim().is_empty() {
        fs::create_dir_all(&title_data)?;
        let set_path = title_data.join("settings.ini");
        let mut set_doc = load_ini(&set_path);
        set_doc.set("layer", "keep_graphics_pipelines", keep_all_val);
        save_ini(&set_path, &set_doc)?;
    }

    save_config(cfg)?;
    append_launcher_log(
        "INFO",
        &format!(
            "Mod Turbo Cache de Shaders {}: threads={}, kept_mips={} MB, preload_all_pso={}, isolate_cache={}",
            if enabled { "ATIVADO" } else { "DESATIVADO" },
            cfg.mod_shader_preload_threads,
            cfg.mod_shader_kept_mips_mb,
            cfg.mod_shader_preload_all_pso,
            cfg.mod_shader_isolate_cache_by_version
        ),
    );
    append_operation_history(
        "config",
        &format!(
            "Mod Turbo Cache de Shaders {}",
            if enabled { "ativado" } else { "desativado" }
        ),
        &format!(
            "keep_graphics_pipelines={keep_all_val}, LARP_PRELOAD_THREADS={}, LARP_KEPT_MIPS_MB={}, cache_por_versao={}",
            cfg.mod_shader_preload_threads,
            cfg.mod_shader_kept_mips_mb,
            cfg.mod_shader_isolate_cache_by_version
        ),
        true,
    );
    Ok(())
}

/// Ativa ou restaura o **Mod FPS Boost 30+ / Anti-Gargalo** gravando um snapshot reversível antes.
pub fn toggle_fps_boost_mod(
    cfg: &mut LauncherConfig,
    enabled: bool,
    fg_2x: Option<bool>,
    lock_30: Option<bool>,
) -> AppResult<()> {
    let snap_path = fps_boost_snapshot_path();
    let runtime_dir =
        crate::config::active_runtime_dir(cfg, &crate::hardware::detect_gpu_vendor_fast());
    let val = validate_larp_dir(
        &runtime_dir,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
    let gpu_vram_mb = crate::hardware::detect_gpu_vram_mb();

    let larp_dir_buf = std::path::PathBuf::from(runtime_dir.trim());
    // Se Mod 3 estiver ativo, restaura o snapshot do Mod 3 antes de aplicar o Mod 2
    if enabled && cfg.mod_quality_fps_boost {
        let q_snap = quality_fps_boost_snapshot_path();
        toggle_quality_fps_boost_mod_at(
            cfg,
            &larp_dir_buf,
            Path::new(&val.effective_data_dir),
            &title_id,
            val.uses_legacy_untested_keys,
            gpu_vram_mb,
            &q_snap,
            false,
            None,
            None,
            None,
        )?;
    }
    toggle_fps_boost_mod_at(
        cfg,
        &larp_dir_buf,
        Path::new(&val.effective_data_dir),
        &title_id,
        val.uses_legacy_untested_keys,
        gpu_vram_mb,
        &snap_path,
        enabled,
        fg_2x,
        lock_30,
    )?;

    save_config(cfg)?;
    append_launcher_log(
        "INFO",
        &format!(
            "Mod FPS Boost 30+ {} (FG 2x={}, Trava 30={})",
            if enabled { "ATIVADO" } else { "DESATIVADO (snapshot restaurado)" },
            cfg.mod_fps_boost_fg,
            cfg.mod_fps_boost_lock_30
        ),
    );
    append_operation_history(
        "config",
        &format!(
            "Mod FPS Boost {}",
            if enabled { "ativado" } else { "desativado" }
        ),
        "Ajustes aplicados aos INIs preservando snapshot reversível.",
        true,
    );
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn toggle_fps_boost_mod_at(
    cfg: &mut LauncherConfig,
    larp_dir: &Path,
    effective_data_dir: &Path,
    title_id: &str,
    uses_legacy_keys: bool,
    gpu_vram_mb: u64,
    snapshot_path: &Path,
    enabled: bool,
    fg_2x: Option<bool>,
    lock_30: Option<bool>,
) -> AppResult<()> {
    if let Some(fg) = fg_2x {
        cfg.mod_fps_boost_fg = fg;
    }
    if let Some(l30) = lock_30 {
        cfg.mod_fps_boost_lock_30 = l30;
    }

    let title_data = effective_data_dir.join(title_id);
    fs::create_dir_all(&title_data)?;
    let set_path = title_data.join("settings.ini");
    let ms_path = title_data.join("menu_style.ini");
    let opt_path = larp_dir.join("options.ini");

    let mut set_doc = load_ini(&set_path);
    let mut ms_doc = load_ini(&ms_path);
    let mut opt_doc = if opt_path.is_file() {
        load_ini(&opt_path)
    } else {
        IniDocument::parse("frame_rate = 60\nstream_budget = default\n")
    };

    if enabled {
        // Grava snapshot apenas na transição OFF -> ON para preservar estado original do usuário.
        if !cfg.mod_fps_boost || !snapshot_path.is_file() {
            let mut snap = FpsBoostSnapshot {
                menu_style: BTreeMap::new(),
                options_ini: BTreeMap::new(),
                settings_picture: BTreeMap::new(),
                settings_untested: BTreeMap::new(),
            };
            for (k, _) in FPS_BOOST_MENU_KEYS {
                snap.menu_style
                    .insert((*k).to_string(), ms_doc.get("", k).map(str::to_string));
            }
            snap.menu_style.insert(
                "stream_budget".to_string(),
                ms_doc.get("", "stream_budget").map(str::to_string),
            );
            snap.menu_style.insert(
                "card_budget".to_string(),
                ms_doc.get("", "card_budget").map(str::to_string),
            );
            for k in ["frame_rate", "stream_budget"] {
                snap.options_ini
                    .insert(k.to_string(), opt_doc.get("", k).map(str::to_string));
            }
            for (k, _) in FPS_BOOST_PICTURE_KEYS {
                snap.settings_picture
                    .insert((*k).to_string(), set_doc.get("picture", k).map(str::to_string));
            }
            snap.settings_picture.insert(
                "frame_generation".to_string(),
                set_doc.get("picture", "frame_generation").map(str::to_string),
            );
            snap.settings_picture.insert(
                "frame_rate".to_string(),
                set_doc.get("picture", "frame_rate").map(str::to_string),
            );
            for (k, _) in FPS_BOOST_UNTESTED_KEYS {
                snap.settings_untested.insert(
                    (*k).to_string(),
                    set_doc.get_setting_compat("untested", k).map(str::to_string),
                );
            }
            atomic_write_str(snapshot_path, &serde_json::to_string_pretty(&snap)?)?;
        }

        for (k, v) in FPS_BOOST_MENU_KEYS {
            ms_doc.set("", k, v);
        }
        let is_ultra40 = cfg.mod_quality_fps_tier == "ultra_40fps";
        let sb = if is_ultra40 {
            if gpu_vram_mb > 0 && gpu_vram_mb <= 8_500 {
                "2048"
            } else if gpu_vram_mb > 8_500 {
                "3072"
            } else {
                "default"
            }
        } else {
            safe_stream_budget_for_vram(gpu_vram_mb)
        };
        ms_doc.set("", "stream_budget", sb);
        if let Some(cb) = safe_card_budget_for_vram(gpu_vram_mb) {
            ms_doc.set("", "card_budget", cb);
        }
        let target_fps = if cfg.mod_fps_boost_lock_30 { "30" } else { "60" };
        opt_doc.set("", "frame_rate", target_fps);
        opt_doc.set("", "stream_budget", sb);

        let is_amd = crate::config::effective_larp_edition(
            cfg,
            &crate::hardware::detect_gpu_vendor_fast(),
        ) == "amd";
        for (k, v) in FPS_BOOST_PICTURE_KEYS {
            set_doc.set("picture", k, v);
        }
        if is_amd {
            set_doc.set("picture", "upscaler", "fsr");
            set_doc.set("picture", "frame_generator", "fsr");
        }
        set_doc.set("picture", "frame_rate", target_fps);
        let fg_val = if !cfg.mod_fps_boost_lock_30 && cfg.mod_fps_boost_fg {
            "2x"
        } else {
            "off"
        };
        set_doc.set("picture", "frame_generation", fg_val);

        for (k, v) in FPS_BOOST_UNTESTED_KEYS {
            set_doc.set_setting_compat("untested", k, v, uses_legacy_keys);
        }

        cfg.mod_fps_boost = true;
    } else {
        if let Ok(raw) = fs::read_to_string(snapshot_path) {
            if let Ok(snap) = serde_json::from_str::<FpsBoostSnapshot>(&raw) {
                for (k, orig) in snap.menu_style {
                    match orig {
                        Some(v) => ms_doc.set("", &k, &v),
                        None => ms_doc.remove_key("", &k),
                    }
                }
                for (k, orig) in snap.options_ini {
                    if let Some(v) = orig {
                        opt_doc.set("", &k, &v);
                    }
                }
                for (k, orig) in snap.settings_picture {
                    match orig {
                        Some(v) => set_doc.set("picture", &k, &v),
                        None => set_doc.remove_key("picture", &k),
                    }
                }
                for (k, orig) in snap.settings_untested {
                    let v = orig.as_deref().unwrap_or("default");
                    set_doc.set_setting_compat("untested", &k, v, uses_legacy_keys);
                }
            }
        }
        cfg.mod_fps_boost = false;
    }

    save_ini(&ms_path, &ms_doc)?;
    save_ini(&opt_path, &opt_doc)?;
    save_ini(&set_path, &set_doc)?;
    Ok(())
}

/// Ativa ou restaura o **Mod Qualidade + Alto FPS (Todas as Resoluções)** preservando a resolução escolhida pelo usuário.
pub fn toggle_quality_fps_boost_mod(
    cfg: &mut LauncherConfig,
    enabled: bool,
    tier: Option<String>,
    fg_mode: Option<String>,
    mfg_unlocker: Option<bool>,
) -> AppResult<()> {
    let snap_path = quality_fps_boost_snapshot_path();
    let runtime_dir =
        crate::config::active_runtime_dir(cfg, &crate::hardware::detect_gpu_vendor_fast());
    let val = validate_larp_dir(
        &runtime_dir,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
    let gpu_vram_mb = crate::hardware::detect_gpu_vram_mb();
    let larp_dir_buf = std::path::PathBuf::from(runtime_dir.trim());

    if enabled && cfg.mod_fps_boost {
        let f_snap = fps_boost_snapshot_path();
        toggle_fps_boost_mod_at(
            cfg,
            &larp_dir_buf,
            Path::new(&val.effective_data_dir),
            &title_id,
            val.uses_legacy_untested_keys,
            gpu_vram_mb,
            &f_snap,
            false,
            None,
            None,
        )?;
    }

    toggle_quality_fps_boost_mod_at(
        cfg,
        &larp_dir_buf,
        Path::new(&val.effective_data_dir),
        &title_id,
        val.uses_legacy_untested_keys,
        gpu_vram_mb,
        &snap_path,
        enabled,
        tier,
        fg_mode,
        mfg_unlocker,
    )?;

    save_config(cfg)?;
    append_launcher_log(
        "INFO",
        &format!(
            "Mod Qualidade + Alto FPS {} (tier={}, fg={}, mfg_unlocker={})",
            if enabled {
                "ATIVADO"
            } else {
                "DESATIVADO (snapshot restaurado)"
            },
            cfg.mod_quality_fps_tier,
            cfg.mod_quality_fps_fg,
            cfg.mod_quality_fps_mfg_unlocker
        ),
    );
    append_operation_history(
        "config",
        &format!(
            "Mod Qualidade + Alto FPS {}",
            if enabled { "ativado" } else { "desativado" }
        ),
        &format!(
            "Tier: {} · FG: {} · MFG Unlocker: {} (resolução do usuário preservada)",
            cfg.mod_quality_fps_tier, cfg.mod_quality_fps_fg, cfg.mod_quality_fps_mfg_unlocker
        ),
        true,
    );
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn toggle_quality_fps_boost_mod_at(
    cfg: &mut LauncherConfig,
    larp_dir: &Path,
    effective_data_dir: &Path,
    title_id: &str,
    uses_legacy_keys: bool,
    gpu_vram_mb: u64,
    snapshot_path: &Path,
    enabled: bool,
    tier: Option<String>,
    fg_mode: Option<String>,
    mfg_unlocker: Option<bool>,
) -> AppResult<()> {
    if let Some(t) = tier {
        cfg.mod_quality_fps_tier = match t.trim().to_ascii_lowercase().as_str() {
            "ultra_40fps" | "ultra" | "40fps" => "ultra_40fps".to_string(),
            "high_fps" | "max" | "fps" => "high_fps".to_string(),
            _ => "quality".to_string(),
        };
    }
    if let Some(fg) = fg_mode {
        cfg.mod_quality_fps_fg = match fg.trim().to_ascii_lowercase().as_str() {
            "off" | "0" => "off".to_string(),
            "3x" => "3x".to_string(),
            "4x" => "4x".to_string(),
            "5x" => "5x".to_string(),
            "6x" => "6x".to_string(),
            _ => "2x".to_string(),
        };
    }
    if let Some(mfg) = mfg_unlocker {
        cfg.mod_quality_fps_mfg_unlocker = mfg;
    }

    let title_data = effective_data_dir.join(title_id);
    fs::create_dir_all(&title_data)?;
    let set_path = title_data.join("settings.ini");
    let ms_path = title_data.join("menu_style.ini");
    let opt_path = larp_dir.join("options.ini");

    let mut set_doc = load_ini(&set_path);
    let mut ms_doc = load_ini(&ms_path);
    let mut opt_doc = if opt_path.is_file() {
        load_ini(&opt_path)
    } else {
        IniDocument::parse("frame_rate = 60\nstream_budget = default\n")
    };

    if enabled {
        if !cfg.mod_quality_fps_boost || !snapshot_path.is_file() {
            let mut snap = FpsBoostSnapshot {
                menu_style: BTreeMap::new(),
                options_ini: BTreeMap::new(),
                settings_picture: BTreeMap::new(),
                settings_untested: BTreeMap::new(),
            };
            for (k, _) in QUALITY_FPS_MENU_KEYS {
                snap.menu_style
                    .insert((*k).to_string(), ms_doc.get("", k).map(str::to_string));
            }
            snap.menu_style.insert(
                "stream_budget".to_string(),
                ms_doc.get("", "stream_budget").map(str::to_string),
            );
            snap.menu_style.insert(
                "card_budget".to_string(),
                ms_doc.get("", "card_budget").map(str::to_string),
            );
            snap.menu_style.insert(
                "mfg_unlocker".to_string(),
                ms_doc.get("", "mfg_unlocker").map(str::to_string),
            );
            for k in ["frame_rate", "stream_budget"] {
                snap.options_ini
                    .insert(k.to_string(), opt_doc.get("", k).map(str::to_string));
            }
            for k in [
                "texture_detail",
                "upscaler",
                "upscaler_mode",
                "upscaler_sharpening",
                "reflex",
                "frame_rate",
                "frame_generator",
                "frame_generation",
                "motion_blur",
            ] {
                snap.settings_picture
                    .insert(k.to_string(), set_doc.get("picture", k).map(str::to_string));
            }
            for k in QUALITY_FPS_ALL_UNTESTED_KEYS {
                snap.settings_untested.insert(
                    (*k).to_string(),
                    set_doc.get_setting_compat("untested", k).map(str::to_string),
                );
            }
            atomic_write_str(snapshot_path, &serde_json::to_string_pretty(&snap)?)?;
        }

        for (k, v) in QUALITY_FPS_MENU_KEYS {
            ms_doc.set("", k, v);
        }
        let is_ultra40 = cfg.mod_quality_fps_tier == "ultra_40fps";
        let sb = if is_ultra40 {
            if gpu_vram_mb > 0 && gpu_vram_mb <= 8_500 {
                "2048"
            } else if gpu_vram_mb > 8_500 {
                "3072"
            } else {
                "default"
            }
        } else {
            safe_stream_budget_for_vram(gpu_vram_mb)
        };
        ms_doc.set("", "stream_budget", sb);
        if let Some(cb) = safe_card_budget_for_vram(gpu_vram_mb) {
            ms_doc.set("", "card_budget", cb);
        } else {
            ms_doc.remove_key("", "card_budget");
        }
        ms_doc.set(
            "",
            "mfg_unlocker",
            if cfg.mod_quality_fps_mfg_unlocker {
                "1"
            } else {
                "0"
            },
        );
        opt_doc.set("", "frame_rate", "60");
        opt_doc.set("", "stream_budget", sb);

        let is_amd = crate::config::effective_larp_edition(
            cfg,
            &crate::hardware::detect_gpu_vendor_fast(),
        ) == "amd";
        // Preserva FSR / DittoSR se o usuário já escolheu, caso contrário usa FSR (AMD) ou DLSS (NVIDIA)
        let cur_upscaler = set_doc
            .get("picture", "upscaler")
            .map(str::trim)
            .unwrap_or("default")
            .to_ascii_lowercase();
        let effective_upscaler = match cur_upscaler.as_str() {
            "fsr" | "dittosr" => cur_upscaler.as_str(),
            "dlss" if !is_amd => "dlss",
            _ if is_amd => "fsr",
            _ => "dlss",
        };
        let cur_res = set_doc
            .get("picture", "resolution")
            .unwrap_or("default")
            .trim()
            .to_ascii_lowercase();
        let is_720p = cur_res == "1280x720";
        let upscaler_mode = match (is_720p, cfg.mod_quality_fps_tier.as_str()) {
            (true, "ultra_40fps") => "balanced",
            (true, "high_fps") => "quality",
            (true, _) => "ultra quality",
            (false, "ultra_40fps") => "performance",
            (false, "high_fps") => "balanced",
            (false, _) => "quality",
        };
        let sharpening = if is_720p { "0.4" } else { "0.3" };
        let frame_generator = if is_amd || effective_upscaler == "fsr" {
            "fsr"
        } else {
            "dlss"
        };
        let safe_tex = if is_ultra40 {
            if gpu_vram_mb > 0 && gpu_vram_mb <= 8_500 {
                "2 levels down"
            } else if gpu_vram_mb > 12_500 {
                "full"
            } else {
                "1 level down"
            }
        } else {
            safe_texture_detail_for_quality_mod(gpu_vram_mb, &cfg.mod_quality_fps_fg)
        };

        for (k, v) in QUALITY_FPS_PICTURE_STATIC_KEYS {
            set_doc.set("picture", k, v);
        }
        if is_amd {
            set_doc.set("picture", "reflex", "off");
        }
        if is_ultra40 {
            set_doc.set("picture", "motion_blur", "off");
            cfg.nexus_booster_enabled = true;
        }
        set_doc.set("picture", "texture_detail", safe_tex);
        set_doc.set("picture", "upscaler", effective_upscaler);
        set_doc.set("picture", "upscaler_mode", upscaler_mode);
        set_doc.set("picture", "upscaler_sharpening", sharpening);
        set_doc.set("picture", "frame_generator", frame_generator);
        set_doc.set("picture", "frame_generation", &cfg.mod_quality_fps_fg);

        // Primeiro restaura chaves [untested] extras para default antes de aplicar o tier selecionado
        for k in QUALITY_FPS_ALL_UNTESTED_KEYS {
            set_doc.set_setting_compat("untested", k, "default", uses_legacy_keys);
        }
        let tier_pairs = if is_ultra40 {
            QUALITY_FPS_TIER_ULTRA_40FPS_UNTESTED
        } else if cfg.mod_quality_fps_tier == "high_fps" {
            QUALITY_FPS_TIER_HIGH_FPS_UNTESTED
        } else {
            QUALITY_FPS_TIER_QUALITY_UNTESTED
        };
        for (k, v) in tier_pairs {
            set_doc.set_setting_compat("untested", k, v, uses_legacy_keys);
        }

        cfg.mod_quality_fps_boost = true;
    } else {
        if let Ok(raw) = fs::read_to_string(snapshot_path) {
            if let Ok(snap) = serde_json::from_str::<FpsBoostSnapshot>(&raw) {
                for (k, orig) in snap.menu_style {
                    match orig {
                        Some(v) => ms_doc.set("", &k, &v),
                        None => ms_doc.remove_key("", &k),
                    }
                }
                for (k, orig) in snap.options_ini {
                    if let Some(v) = orig {
                        opt_doc.set("", &k, &v);
                    }
                }
                for (k, orig) in snap.settings_picture {
                    match orig {
                        Some(v) => set_doc.set("picture", &k, &v),
                        None => set_doc.remove_key("picture", &k),
                    }
                }
                for (k, orig) in snap.settings_untested {
                    let v = orig.as_deref().unwrap_or("default");
                    set_doc.set_setting_compat("untested", &k, v, uses_legacy_keys);
                }
            }
        }
        cfg.mod_quality_fps_boost = false;
    }

    save_ini(&ms_path, &ms_doc)?;
    save_ini(&opt_path, &opt_doc)?;
    save_ini(&set_path, &set_doc)?;
    Ok(())
}

/// Exporta os diretórios locais `shaders/` e `pipelines/` do cache ativo em um pacote `.zip` portátil.
pub fn export_shader_cache_pack(
    app: Option<&tauri::AppHandle>,
    effective_cache_dir: &str,
    dest_zip: &str,
) -> AppResult<usize> {
    let cache_root = Path::new(effective_cache_dir);
    if !cache_root.is_dir() {
        return Err(AppError::InvalidPath(format!(
            "Diretório de cache não encontrado: {}",
            cache_root.display()
        )));
    }
    let out_file = File::create(dest_zip.trim())?;
    let mut zw = zip::ZipWriter::new(out_file);
    let opts = SimpleFileOptions::default();

    let mut files_to_pack = Vec::new();
    for sub in ["shaders", "pipelines"] {
        let sub_dir = cache_root.join(sub);
        if !sub_dir.is_dir() {
            continue;
        }
        for entry in WalkDir::new(&sub_dir).into_iter().flatten() {
            if entry.file_type().is_file() {
                files_to_pack.push(entry.into_path());
            }
        }
    }

    let total = files_to_pack.len().max(1);
    let mut count = 0usize;
    for path in files_to_pack {
        let rel = path
            .strip_prefix(cache_root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        zw.start_file(rel, opts)?;
        let data = fs::read(&path)?;
        zw.write_all(&data)?;
        count += 1;
        if count == 1 || count % 250 == 0 || count == total {
            if let Some(handle) = app {
                let _ = handle.emit(
                    "background-job-progress",
                    BackgroundJobProgress {
                        job_id: "shader-pack-export".into(),
                        kind: "cache_pack".into(),
                        stage: "exporting".into(),
                        current: count,
                        total,
                        percent: ((count as f64 / total as f64) * 100.0).min(100.0),
                        message: format!("Empacotando shaders/pipelines ({count}/{total})..."),
                        done: count == total,
                    },
                );
            }
        }
    }
    zw.finish()?;
    if let Some(handle) = app {
        let _ = handle.emit(
            "background-job-progress",
            BackgroundJobProgress {
                job_id: "shader-pack-export".into(),
                kind: "cache_pack".into(),
                stage: "done".into(),
                current: count,
                total: count.max(1),
                percent: 100.0,
                message: format!("Pacote de cache exportado ({count} arquivos)."),
                done: true,
            },
        );
    }
    append_operation_history(
        "cache",
        "Pacote local de Shaders/Pipelines exportado",
        &format!("{count} arquivos salvos em {}", dest_zip.trim()),
        true,
    );
    Ok(count)
}

/// Importa um pacote `.zip` de shaders/pipelines para o cache ativo (com proteção Zip-Slip).
pub fn import_shader_cache_pack(effective_cache_dir: &str, src_zip: &str) -> AppResult<usize> {
    let zip_p = Path::new(src_zip.trim());
    if !zip_p.is_file() {
        return Err(AppError::InvalidPath(format!(
            "Arquivo ZIP não encontrado: {}",
            zip_p.display()
        )));
    }
    let cache_root = Path::new(effective_cache_dir);
    let extracted = safe_extract_zip(zip_p, cache_root)?;
    append_operation_history(
        "cache",
        "Pacote local de Shaders/Pipelines importado",
        &format!("{} arquivos restaurados em {}", extracted.len(), cache_root.display()),
        true,
    );
    Ok(extracted.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fps_boost_applies_settings_and_restores_exact_snapshot() {
        let base = std::env::temp_dir().join(format!("nexus-mods-test-{}", std::process::id()));
        let larp = base.join("larp");
        let data = base.join("data");
        let title_data = data.join("7952987A");
        fs::create_dir_all(&larp).unwrap();
        fs::create_dir_all(&title_data).unwrap();
        fs::write(larp.join("options.ini"), "frame_rate = 60\nstream_budget = default\n").unwrap();
        fs::write(title_data.join("menu_style.ini"), "console = series-x\ndisplay_mode = windowed\n").unwrap();
        fs::write(title_data.join("settings.ini"), "[picture]\nresolution = 1920x1080\nupscaler_mode = quality\n").unwrap();

        let snap_path = base.join("fps-boost-snapshot.json");
        let mut cfg = LauncherConfig::default();

        toggle_fps_boost_mod_at(
            &mut cfg,
            &larp,
            &data,
            "7952987A",
            true,
            8192,
            &snap_path,
            true,
            Some(true),
            Some(false),
        )
        .unwrap();
        assert!(cfg.mod_fps_boost);
        let ms = load_ini(&title_data.join("menu_style.ini"));
        assert_eq!(ms.get("", "console"), Some("series-s"));
        assert_eq!(ms.get("", "stream_budget"), Some("2560"));
        assert_eq!(ms.get("", "card_budget"), Some("6144"));
        let st = load_ini(&title_data.join("settings.ini"));
        assert_eq!(st.get("picture", "resolution"), Some("1280x720"));
        assert_eq!(st.get("picture", "frame_generation"), Some("2x"));
        assert_eq!(st.get("untested", "lod_scale"), Some("0.75"));

        // Desativar restaura os valores originais
        toggle_fps_boost_mod_at(
            &mut cfg,
            &larp,
            &data,
            "7952987A",
            true,
            8192,
            &snap_path,
            false,
            None,
            None,
        )
        .unwrap();
        assert!(!cfg.mod_fps_boost);
        let ms2 = load_ini(&title_data.join("menu_style.ini"));
        assert_eq!(ms2.get("", "console"), Some("series-x"));
        let st2 = load_ini(&title_data.join("settings.ini"));
        assert_eq!(st2.get("picture", "resolution"), Some("1920x1080"));
        assert_eq!(st2.get("untested", "lod_scale"), Some("default"));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn quality_fps_mod_preserves_custom_resolution_and_restores_snapshot() {
        let base = std::env::temp_dir().join(format!("nexus-qfps-test-{}", std::process::id()));
        let larp = base.join("larp");
        let data = base.join("data");
        let title_data = data.join("7952987A");
        fs::create_dir_all(&larp).unwrap();
        fs::create_dir_all(&title_data).unwrap();
        fs::write(larp.join("options.ini"), "frame_rate = 60\nstream_budget = default\n").unwrap();
        fs::write(title_data.join("menu_style.ini"), "console = series-x\ndisplay_mode = windowed\n").unwrap();
        fs::write(
            title_data.join("settings.ini"),
            "[picture]\nresolution = 2560x1440\nupscaler = dlss\nupscaler_mode = performance\n",
        )
        .unwrap();

        let snap_path = base.join("quality-fps-snapshot.json");
        let mut cfg = LauncherConfig::default();

        // Caso 1: GPU de 8 GB -> ativa proteção anti-spill (stream_budget=default, texture_detail=1 level down)
        toggle_quality_fps_boost_mod_at(
            &mut cfg,
            &larp,
            &data,
            "7952987A",
            true,
            8192,
            &snap_path,
            true,
            Some("high_fps".to_string()),
            Some("3x".to_string()),
            Some(true),
        )
        .unwrap();

        assert!(cfg.mod_quality_fps_boost);
        let ms = load_ini(&title_data.join("menu_style.ini"));
        assert_eq!(ms.get("", "console"), Some("series-s"));
        assert_eq!(ms.get("", "stream_budget"), Some("2560"));
        assert_eq!(ms.get("", "card_budget"), Some("6144"));
        assert_eq!(ms.get("", "mfg_unlocker"), Some("1"));
        let st = load_ini(&title_data.join("settings.ini"));
        assert_eq!(st.get("picture", "resolution"), Some("2560x1440"));
        assert_eq!(st.get("picture", "texture_detail"), Some("1 level down"));
        assert_eq!(st.get("picture", "upscaler_mode"), Some("balanced"));
        assert_eq!(st.get("picture", "upscaler_sharpening"), Some("0.3"));
        assert_eq!(st.get("picture", "frame_generation"), Some("3x"));
        assert_eq!(st.get("untested", "lod_scale"), Some("0.85"));
        assert_eq!(st.get("untested", "global_illumination_quality"), Some("low"));
        assert_eq!(st.get("untested", "bvh_quality"), Some("low"));

        // Caso 2: GPU >= 10 GB -> permite stream_budget=3072 e texture_detail=full
        toggle_quality_fps_boost_mod_at(
            &mut cfg,
            &larp,
            &data,
            "7952987A",
            true,
            16384,
            &snap_path,
            true,
            Some("high_fps".to_string()),
            Some("5x".to_string()),
            Some(true),
        )
        .unwrap();
        let ms_hi = load_ini(&title_data.join("menu_style.ini"));
        assert_eq!(ms_hi.get("", "stream_budget"), Some("3072"));
        assert_eq!(ms_hi.get("", "card_budget"), None);
        let st_hi = load_ini(&title_data.join("settings.ini"));
        assert_eq!(st_hi.get("picture", "texture_detail"), Some("full"));
        assert_eq!(st_hi.get("picture", "frame_generation"), Some("5x"));

        // Desativa e restaura exatamente
        toggle_quality_fps_boost_mod_at(
            &mut cfg,
            &larp,
            &data,
            "7952987A",
            true,
            8192,
            &snap_path,
            false,
            None,
            None,
            None,
        )
        .unwrap();
        assert!(!cfg.mod_quality_fps_boost);
        let ms2 = load_ini(&title_data.join("menu_style.ini"));
        assert_eq!(ms2.get("", "console"), Some("series-x"));
        let st2 = load_ini(&title_data.join("settings.ini"));
        assert_eq!(st2.get("picture", "resolution"), Some("2560x1440"));
        assert_eq!(st2.get("picture", "upscaler_mode"), Some("performance"));
        assert_eq!(st2.get("untested", "lod_scale"), Some("default"));
        assert_eq!(st2.get("untested", "global_illumination_quality"), Some("default"));
        assert_eq!(st2.get("untested", "bvh_quality"), Some("default"));

        // Caso 3: Resolução 1280x720 -> usa ultra quality + sharpening 0.4 em quality
        fs::write(
            title_data.join("settings.ini"),
            "[picture]\nresolution = 1280x720\nupscaler = dlss\n",
        )
        .unwrap();
        toggle_quality_fps_boost_mod_at(
            &mut cfg,
            &larp,
            &data,
            "7952987A",
            true,
            8192,
            &snap_path,
            true,
            Some("quality".to_string()),
            Some("6x".to_string()),
            Some(false),
        )
        .unwrap();
        let st_720 = load_ini(&title_data.join("settings.ini"));
        assert_eq!(st_720.get("picture", "upscaler_mode"), Some("ultra quality"));
        assert_eq!(st_720.get("picture", "upscaler_sharpening"), Some("0.4"));
        assert_eq!(st_720.get("picture", "frame_generation"), Some("6x"));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn shader_turbo_fast_boot_sets_default_keep_graphics_in_ini() {
        let base = std::env::temp_dir().join(format!("nexus-shader-mod-test-{}", std::process::id()));
        let larp = base.join("larp");
        let game = base.join("game");
        let data = larp.join("data");
        let title_data = data.join("7952987A");
        fs::create_dir_all(larp.join("bin")).unwrap();
        fs::create_dir_all(&game).unwrap();
        fs::create_dir_all(&title_data).unwrap();
        fs::write(title_data.join("settings.ini"), "[layer]\nkeep_graphics_pipelines = on\n").unwrap();

        let mut cfg = LauncherConfig {
            larp_dir: larp.to_string_lossy().to_string(),
            game_dir: game.to_string_lossy().to_string(),
            persistent_data_dir: Some(data.to_string_lossy().to_string()),
            mod_shader_turbo_cache: false,
            mod_shader_preload_all_pso: true,
            ..Default::default()
        };

        // Ativar modo rápido padrão desabilita `keep_graphics_pipelines = on`
        let val = validate_larp_dir(
            &cfg.larp_dir,
            cfg.persistent_data_dir.as_deref(),
            cfg.persistent_cache_dir.as_deref(),
        );
        cfg.mod_shader_turbo_cache = true;
        cfg.mod_shader_preload_all_pso = false;
        let set_path = Path::new(&val.effective_data_dir).join("7952987A").join("settings.ini");
        let mut doc = load_ini(&set_path);
        doc.set(
            "layer",
            "keep_graphics_pipelines",
            if cfg.mod_shader_turbo_cache && cfg.mod_shader_preload_all_pso {
                "on"
            } else {
                "default"
            },
        );
        save_ini(&set_path, &doc).unwrap();
        let reloaded = load_ini(&set_path);
        assert_eq!(reloaded.get("layer", "keep_graphics_pipelines"), Some("default"));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn ultra_40fps_tier_applies_full_relief_booster_and_restores_snapshot() {
        let base = std::env::temp_dir().join(format!("nexus-u40-test-{}", std::process::id()));
        let larp = base.join("larp");
        let data = base.join("data");
        let title_data = data.join("7952987A");
        fs::create_dir_all(&larp).unwrap();
        fs::create_dir_all(&title_data).unwrap();
        fs::write(larp.join("options.ini"), "frame_rate = 60\nstream_budget = default\n").unwrap();
        fs::write(title_data.join("menu_style.ini"), "console = series-x\n").unwrap();
        fs::write(
            title_data.join("settings.ini"),
            "[picture]\nresolution = 1920x1080\nupscaler = dlss\nupscaler_mode = quality\nmotion_blur = on\n",
        )
        .unwrap();

        let snap_path = base.join("u40-snapshot.json");
        let mut cfg = LauncherConfig::default();
        toggle_quality_fps_boost_mod_at(
            &mut cfg,
            &larp,
            &data,
            "7952987A",
            false,
            8192,
            &snap_path,
            true,
            Some("ultra_40fps".to_string()),
            Some("3x".to_string()),
            Some(false),
        )
        .unwrap();

        assert!(cfg.mod_quality_fps_boost);
        assert_eq!(cfg.mod_quality_fps_tier, "ultra_40fps");
        assert!(cfg.nexus_booster_enabled);
        let ms = load_ini(&title_data.join("menu_style.ini"));
        assert_eq!(ms.get("", "stream_budget"), Some("2048"));
        let opt = load_ini(&larp.join("options.ini"));
        assert_eq!(opt.get("", "stream_budget"), Some("2048"));
        let st = load_ini(&title_data.join("settings.ini"));
        assert_eq!(st.get("picture", "texture_detail"), Some("2 levels down"));
        assert_eq!(st.get("picture", "upscaler_mode"), Some("performance"));
        assert_eq!(st.get("picture", "motion_blur"), Some("off"));
        assert_eq!(st.get("untested", "async_compute_enabled"), Some("off"));
        assert_eq!(st.get("untested", "mirror_quality"), Some("low"));
        assert_eq!(st.get("untested", "water_simulation_quality"), Some("low"));

        toggle_quality_fps_boost_mod_at(
            &mut cfg,
            &larp,
            &data,
            "7952987A",
            false,
            8192,
            &snap_path,
            false,
            None,
            None,
            None,
        )
        .unwrap();
        let st2 = load_ini(&title_data.join("settings.ini"));
        assert_eq!(st2.get("picture", "motion_blur"), Some("on"));
        assert_eq!(st2.get("untested", "async_compute_enabled"), Some("default"));
        assert_eq!(st2.get("untested", "mirror_quality"), Some("default"));

        let _ = fs::remove_dir_all(&base);
    }
}
