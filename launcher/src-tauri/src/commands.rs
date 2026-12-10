use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::{Emitter, Manager, State};

use crate::adaptive_streaming::AdaptiveStreamingPlan;
use crate::atomic::{atomic_write_str, dir_size_and_count};
use crate::cache::{
    apply_nv_shader_heap_elevated, clear_cache_category, query_nv_shader_heap, scan_caches,
    sync_shader_cache_duality, CacheOverview, NvidiaShaderHeapStatus, ShaderDualitySyncReport,
};
use crate::config::{
    append_launcher_log, append_operation_history, list_operation_history, load_config,
    read_launcher_log, save_config, LauncherConfig, OperationHistoryEntry,
};
use crate::controller::{
    get_controllers_status, poll_controller_live, test_controller_vibration, ControllerLiveState,
    ControllersStatusReport,
};
use crate::discord_rpc::{DiscordRpcManager, DiscordRpcStatus};
use crate::launcher_updater::{
    apply_launcher_update_and_restart, check_launcher_update, LauncherReleaseCheck,
    LauncherUpdateApplyResult,
};
use crate::diagnostics::{
    analyze_logs, export_technical_report, read_raw_log_tail, run_official_zip_logs,
    DiagnosticsReport,
};
use crate::effective_settings::{
    build_adaptive_streaming_plan_for_config, build_launch_preview, resolve_effective_settings,
    EffectiveSettings, LaunchPreview,
};
use crate::error::{AppError, AppResult};
use crate::graphics_schema::{get_graphics_schema, SettingOptionMeta};
use crate::hardware::{
    close_allowlisted_background_apps, detect_hardware, inspect_background_vram,
    BackgroundVramReport, HardwareInfo,
};
use crate::ini::{load_ini, save_ini, IniDocument};
use crate::larp_install::{
    read_title_id_from_game_dir, validate_game_dir, validate_larp_dir, write_game_dir_txt,
    GameValidation, LarpValidation,
};
use crate::mods::{
    apply_shader_turbo_mod, export_shader_cache_pack, import_shader_cache_pack,
    toggle_fps_boost_mod, toggle_quality_fps_boost_mod,
};
use crate::process::{
    dry_run_larp, ensure_not_running, get_running_status, launch_game,
    run_doomsday_compile_pipelines, terminate_running_game, DryRunResult, ProcessManager,
    RunningGameStatus,
};
use crate::profiles::{
    apply_profile_to_larp_files, builtin_profiles, export_profile_json, import_profile_json,
    load_profiles, save_profiles, LaunchProfile,
};
use crate::project_manager::{
    discover_project_from_source, fetch_project_releases, install_project_release,
    list_managed_projects, load_projects_at, save_projects_at, uninstall_project_version_at,
    ManagedProject, ProjectReleaseInfo, UniversalAdapterManifest,
};
use crate::saves::{
    check_saves_fingerprint, create_save_backup_with_progress, export_saves_zip,
    import_external_save, list_save_backups_at, migrate_persistent_data_dir,
    prioritize_manual_slot, prune_old_backups, resolve_backups_root, restore_save_backup_at,
    scan_saves, SaveBackupMetadata, SaveScanResult,
};
use crate::storage_migration::{
    execute_storage_migration_with_progress, inspect_storage_migration, rollback_storage_migration,
    BackgroundJobProgress, MigrationExecuteRequest, MigrationPlan, MigrationResult,
};
use crate::updater::{
    apply_prepared_update_with_progress, download_and_prepare_update, fetch_releases,
    import_doomsday_package, list_rollbacks, restore_rollback, uninstall_larp_at,
    ImportDoomsdayResult, PreparedUpdate, ReleaseAssetInfo, ReleaseInfo, RollbackSnapshot,
    UninstallLarpResult,
};

#[derive(Default)]
struct PresenceLabels {
    larp_dir: String,
    version: String,
    console: String,
    resolution: String,
    fps: String,
}

static PRESENCE_LABELS: std::sync::OnceLock<Mutex<PresenceLabels>> = std::sync::OnceLock::new();

pub struct AppState {
    pub config: Mutex<LauncherConfig>,
    pub process: Arc<Mutex<ProcessManager>>,
    pub discord_rpc: Arc<Mutex<DiscordRpcManager>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppSnapshot {
    pub config: LauncherConfig,
    pub hardware: HardwareInfo,
    pub larp_validation: LarpValidation,
    pub game_validation: GameValidation,
    pub running_status: RunningGameStatus,
    pub profiles: Vec<LaunchProfile>,
    pub effective_settings: EffectiveSettings,
}

#[derive(Debug, Clone, Serialize)]
pub struct AllIniSettings {
    pub settings_ini: BTreeMap<String, BTreeMap<String, String>>,
    pub options_ini: BTreeMap<String, String>,
    pub menu_style_ini: BTreeMap<String, String>,
    pub controls_ini: BTreeMap<String, String>,
    pub controls_source: String,
    pub uses_legacy_untested_keys: bool,
}

#[derive(Debug, Deserialize)]
pub struct GraphicsSaveRequest {
    pub settings_picture: HashMap<String, String>,
    pub settings_untested: HashMap<String, String>,
    pub settings_layer: HashMap<String, String>,
    pub options_ini: HashMap<String, String>,
    pub menu_style_ini: HashMap<String, String>,
}

fn effective_paths(cfg: &LauncherConfig) -> (String, String, String, bool) {
    let host_vendor = crate::hardware::detect_gpu_vendor_fast();
    let runtime_dir = crate::config::active_runtime_dir(cfg, &host_vendor);
    let val = validate_larp_dir(
        &runtime_dir,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
    (
        val.effective_data_dir,
        val.effective_cache_dir,
        title_id,
        val.uses_legacy_untested_keys,
    )
}

#[tauri::command]
pub fn get_app_state(state: State<'_, AppState>) -> AppResult<AppSnapshot> {
    let mut cfg = state.config.lock().unwrap().clone();
    if crate::config::recover_game_dir_from_larp_dir(&mut cfg) {
        let _ = save_config(&cfg);
        *state.config.lock().unwrap() = cfg.clone();
    }
    let host_vendor = crate::hardware::detect_gpu_vendor_fast();
    let runtime_dir = crate::config::active_runtime_dir(&cfg, &host_vendor);
    let hardware = detect_hardware(&runtime_dir, &cfg.game_dir);
    let larp_validation = validate_larp_dir(
        &runtime_dir,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let game_validation = validate_game_dir(&cfg.game_dir);
    let running_status = get_running_status(&state.process);
    let profiles = load_profiles();
    let effective_settings = resolve_effective_settings(&cfg, &profiles);
    // Discord runs on a timer. Refresh its metadata here, where validation is already requested.
    let labels = PresenceLabels {
        larp_dir: cfg.larp_dir.clone(),
        version: larp_validation.build_info.as_ref().map_or("—", |v|v.version.as_str()).into(),
        console: if effective_settings.console.value.eq_ignore_ascii_case("series-x") { "Xbox Series X" } else { "Xbox Series S" }.into(),
        resolution: match effective_settings.resolution.value.as_str() {
            "1280x720" => "720p", "1664x936" => "936p", "1920x1080" => "1080p",
            "2560x1440" => "1440p", "" | "default" => "Padrão", other => other,
        }.into(),
        fps: format!("{} FPS", effective_settings.frame_rate.value),
    };
    *PRESENCE_LABELS.get_or_init(Default::default).lock().unwrap() = labels;
    Ok(AppSnapshot {
        config: cfg,
        hardware,
        larp_validation,
        game_validation,
        running_status,
        profiles,
        effective_settings,
    })
}

#[tauri::command]
pub fn get_effective_settings_cmd(state: State<'_, AppState>) -> EffectiveSettings {
    let cfg = state.config.lock().unwrap().clone();
    let profiles = load_profiles();
    resolve_effective_settings(&cfg, &profiles)
}

#[tauri::command]
pub fn get_launch_preview_cmd(state: State<'_, AppState>, execute: Option<bool>) -> LaunchPreview {
    let cfg = state.config.lock().unwrap().clone();
    build_launch_preview(&cfg, execute.unwrap_or(true))
}

#[tauri::command]
pub async fn inspect_storage_migration_cmd(
    state: State<'_, AppState>,
    target_data_dir: String,
    target_cache_dir: String,
    target_backups_dir: String,
) -> AppResult<MigrationPlan> {
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        inspect_storage_migration(&cfg, &target_data_dir, &target_cache_dir, &target_backups_dir)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))
}

#[tauri::command]
pub async fn execute_storage_migration_cmd(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    req: MigrationExecuteRequest,
) -> AppResult<MigrationResult> {
    let game_running = get_running_status(&state.process).running;
    let mut cfg = state.config.lock().unwrap().clone();
    let app_c = app.clone();
    let (new_cfg, res) = tokio::task::spawn_blocking(move || {
        let r = execute_storage_migration_with_progress(Some(&app_c), &mut cfg, req, game_running)?;
        Ok::<_, AppError>((cfg, r))
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))??;
    *state.config.lock().unwrap() = new_cfg;
    Ok(res)
}

#[tauri::command]
pub fn rollback_storage_migration_cmd(state: State<'_, AppState>) -> AppResult<AppSnapshot> {
    ensure_not_running(&state.process)?;
    let mut cfg = state.config.lock().unwrap().clone();
    rollback_storage_migration(&mut cfg)?;
    *state.config.lock().unwrap() = cfg;
    get_app_state(state)
}

#[tauri::command]
pub async fn get_controllers_status_cmd(
    state: State<'_, AppState>,
) -> AppResult<ControllersStatusReport> {
    let larp_dir = state.config.lock().unwrap().larp_dir.clone();
    tokio::task::spawn_blocking(move || get_controllers_status(&larp_dir))
        .await
        .map_err(|e| AppError::Process(e.to_string()))
}

#[tauri::command]
pub fn poll_controller_live_cmd(slot: u32) -> ControllerLiveState {
    poll_controller_live(slot)
}

#[tauri::command]
pub fn test_controller_vibration_cmd(
    slot: u32,
    left_motor: u16,
    right_motor: u16,
    duration_ms: u64,
) -> AppResult<()> {
    test_controller_vibration(slot, left_motor, right_motor, duration_ms)
        .map_err(AppError::Process)
}

#[tauri::command]
pub fn save_launcher_config(
    state: State<'_, AppState>,
    new_config: LauncherConfig,
) -> AppResult<AppSnapshot> {
    let mut cfg_to_save = new_config;
    if !cfg_to_save.larp_dir.trim().is_empty()
        && (!cfg_to_save.game_dir.trim().is_empty()
            || Path::new(cfg_to_save.larp_dir.trim())
                .join("bin")
                .join("larp.exe")
                .is_file())
    {
        cfg_to_save.initial_setup_completed = true;
    }
    save_config(&cfg_to_save)?;
    if !cfg_to_save.larp_dir.trim().is_empty() && !cfg_to_save.game_dir.trim().is_empty() {
        let larp_p = Path::new(cfg_to_save.larp_dir.trim());
        let game_p = Path::new(cfg_to_save.game_dir.trim());
        if larp_p.is_dir() && game_p.join("game_scarlett_master.exe").is_file() {
            let _ = write_game_dir_txt(larp_p, game_p);
        }
    }
    *state.config.lock().unwrap() = cfg_to_save;
    append_launcher_log("INFO", "Configurações do launcher salvas.");
    get_app_state(state)
}

#[tauri::command]
pub fn get_graphics_schema_cmd() -> Vec<SettingOptionMeta> {
    get_graphics_schema()
}

#[tauri::command]
pub fn read_all_ini_settings(state: State<'_, AppState>) -> AppResult<AllIniSettings> {
    let cfg = state.config.lock().unwrap().clone();
    let (eff_data, _, title_id, uses_legacy) = effective_paths(&cfg);
    let larp_dir = Path::new(cfg.larp_dir.trim());
    let title_data = Path::new(&eff_data).join(&title_id);

    let set_doc = load_ini(&title_data.join("settings.ini"));
    let opt_doc = load_ini(&larp_dir.join("options.ini"));
    let ms_doc = load_ini(&title_data.join("menu_style.ini"));

    let (controls_path, controls_source) = if larp_dir.join("controls.ini").is_file() {
        (larp_dir.join("controls.ini"), "controls.ini".to_string())
    } else if title_data.join("controls.ini").is_file() {
        (
            title_data.join("controls.ini"),
            "data\\controls.ini".to_string(),
        )
    } else if larp_dir.join("controls.example.ini").is_file() {
        (
            larp_dir.join("controls.example.ini"),
            "controls.example.ini (padrão)".to_string(),
        )
    } else {
        (larp_dir.join("controls.ini"), "padrão embutido".to_string())
    };
    let ctrl_doc = load_ini(&controls_path);

    // Normaliza chaves legadas para o frontend usar sempre as chaves canônicas do schema.
    let mut settings_map = set_doc.to_map();
    if let Some(untested_map) = settings_map.get_mut("untested") {
        let mut additions = Vec::new();
        for (k, v) in untested_map.iter() {
            if let Some(canon) = crate::ini::legacy_to_canonical_key(k) {
                if !untested_map.contains_key(canon) {
                    additions.push((canon.to_string(), v.clone()));
                }
            }
        }
        for (k, v) in additions {
            untested_map.insert(k, v);
        }
    }

    Ok(AllIniSettings {
        settings_ini: settings_map,
        options_ini: opt_doc
            .to_map()
            .into_values()
            .flat_map(|m| m.into_iter())
            .collect(),
        menu_style_ini: ms_doc
            .to_map()
            .into_values()
            .flat_map(|m| m.into_iter())
            .collect(),
        controls_ini: ctrl_doc
            .to_map()
            .into_values()
            .flat_map(|m| m.into_iter())
            .collect(),
        controls_source,
        uses_legacy_untested_keys: uses_legacy,
    })
}

#[tauri::command]
pub async fn install_optiscaler(state: State<'_, AppState>) -> AppResult<()> {
    ensure_not_running(&state.process)?;
    let process = state.process.clone();
    let root = state.config.lock().unwrap().larp_dir.clone();
    if !Path::new(root.trim()).is_absolute() {
        return Err(AppError::InvalidPath(root));
    }
    tokio::task::spawn_blocking(move || {
        let _gate = crate::process::LAUNCH_GATE.lock().unwrap();
        ensure_not_running(&process)?;
        let system = std::env::var_os("SystemRoot")
            .ok_or_else(|| AppError::Validation("Windows system directory missing".into()))?;
        let mut cmd = std::process::Command::new(Path::new(&system)
            .join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let result = cmd.args(["-NoProfile", "-NonInteractive", "-Command",
            include_str!("../../scripts/install-optiscaler.ps1").trim_start_matches('\u{feff}')])
            .env("NEXUS_OPTI_RUNTIME", root).output()?;
        if !result.status.success() {
            return Err(AppError::Process(String::from_utf8_lossy(&result.stderr).into_owned()));
        }
        Ok(())
    }).await.map_err(|e| AppError::Process(e.to_string()))?
}

const OPTISCALER_FIELDS: &[(&str, &str, &[&str])] = &[
    ("FrameGen", "Enabled", &["auto", "true", "false"]),
    ("FrameGen", "FGInput", &["auto", "nofg", "upscaler", "dlssg", "nvngxfg", "fsrfg", "fsrfg30", "xefg"]),
    ("FrameGen", "FGOutput", &["auto", "nofg", "xefg", "dlssg", "fsrfg", "flipmeter"]),
    ("Upscalers", "Dx12Upscaler", &["auto", "dlss", "xess", "ffx", "fsr21", "fsr22"]),
    ("Menu", "OverlayMenu", &["auto", "true", "false"]),
    ("OptiFG", "HUDFix", &["auto", "true", "false"]),
];

#[tauri::command]
pub fn optiscaler_settings(
    state: State<'_, AppState>,
    change: Option<(String, String)>,
) -> AppResult<Option<BTreeMap<String, String>>> {
    if change.is_some() {
        ensure_not_running(&state.process)?;
    }
    let config = state.config.lock().unwrap();
    let root = Path::new(config.larp_dir.trim());
    let bin = root.join("bin");
    let path = bin.join("OptiScaler.ini");
    if !root.is_absolute() || !bin.join("dxgi.dll").is_file() || !path.is_file() {
        return Ok(None);
    }
    let mut doc = IniDocument::parse(&fs::read_to_string(&path)?);
    if let Some((key, value)) = change {
        let (section, name, _) = OPTISCALER_FIELDS.iter()
            .find(|(_, name, options)| *name == key && options.contains(&value.as_str()))
            .ok_or_else(|| AppError::Validation("OptiScaler: invalid setting".into()))?;
        doc.set(section, name, &value);
        save_ini(&path, &doc)?;
    }
    Ok(Some(OPTISCALER_FIELDS.iter().map(|(section, key, _)| {
        (key.to_string(), doc.get(section, key).unwrap_or("auto").to_ascii_lowercase())
    }).collect()))
}

#[tauri::command]
pub fn save_graphics_settings(
    state: State<'_, AppState>,
    req: GraphicsSaveRequest,
) -> AppResult<()> {
    ensure_not_running(&state.process)?;
    let mut cfg = state.config.lock().unwrap().clone();
    let (eff_data, _, title_id, uses_legacy) = effective_paths(&cfg);
    let runtime_dir =
        crate::config::active_runtime_dir(&cfg, &crate::hardware::detect_gpu_vendor_fast());
    let larp_dir = Path::new(runtime_dir.trim());
    let title_data = Path::new(&eff_data).join(&title_id);
    fs::create_dir_all(&title_data)?;

    // 1. settings.ini
    let set_path = title_data.join("settings.ini");
    let mut set_doc = load_ini(&set_path);
    for (k, v) in &req.settings_picture {
        let val = v.trim();
        set_doc.set("picture", k, val);
        if k == "frame_generator" {
            let low = val.to_ascii_lowercase();
            if matches!(low.as_str(), "fsr" | "xess" | "off") {
                cfg.amd_fg_backend = low;
            }
        }
    }
    for (k, v) in &req.settings_untested {
        set_doc.set_setting_compat("untested", k, v.trim(), uses_legacy);
    }
    for (k, v) in &req.settings_layer {
        set_doc.set("layer", k, v.trim());
        if k == "pipeline_cache_dir" {
            cfg.persistent_pipeline_cache_dir = if v.trim() == "default" || v.trim().is_empty() {
                None
            } else {
                Some(v.trim().to_string())
            };
        }
    }
    save_ini(&set_path, &set_doc)?;

    // 2. options.ini (apenas chaves permitidas pelo launch.ps1: frame_rate e stream_budget)
    if !req.options_ini.is_empty() {
        let opt_path = larp_dir.join("options.ini");
        let mut opt_doc = load_ini(&opt_path);
        for (k, v) in &req.options_ini {
            if k == "frame_rate" || k == "stream_budget" {
                opt_doc.set("", k, v.trim());
            }
        }
        save_ini(&opt_path, &opt_doc)?;
    }

    // 3. menu_style.ini
    if !req.menu_style_ini.is_empty() {
        let ms_path = title_data.join("menu_style.ini");
        let mut ms_doc = load_ini(&ms_path);
        for (k, v) in &req.menu_style_ini {
            if v.trim().is_empty() && (k == "stream_budget" || k == "card_budget") {
                ms_doc.remove_key("", k);
            } else {
                ms_doc.set("", k, v.trim());
            }
        }
        save_ini(&ms_path, &ms_doc)?;
    }

    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg;
    append_launcher_log("INFO", "Configurações gráficas salvas atomicamente.");
    Ok(())
}

#[tauri::command]
pub fn reset_all_graphics_defaults(state: State<'_, AppState>) -> AppResult<()> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    let (eff_data, _, title_id, _) = effective_paths(&cfg);
    let title_data = Path::new(&eff_data).join(&title_id);
    let set_path = title_data.join("settings.ini");
    if set_path.is_file() {
        let mut set_doc = load_ini(&set_path);
        let map = set_doc.to_map();
        for (section, entries) in map {
            if section == "picture" || section == "untested" || section == "layer" {
                for key in entries.keys() {
                    set_doc.set(&section, key, "default");
                }
            }
        }
        save_ini(&set_path, &set_doc)?;
    }
    let opt_path = Path::new(cfg.larp_dir.trim()).join("options.ini");
    if opt_path.is_file() {
        let mut opt_doc = load_ini(&opt_path);
        opt_doc.set("", "frame_rate", "60");
        opt_doc.set("", "stream_budget", "default");
        save_ini(&opt_path, &opt_doc)?;
    }
    append_launcher_log("INFO", "Todas as configurações gráficas restauradas para o padrão.");
    Ok(())
}

#[tauri::command]
pub fn save_controls_settings(
    state: State<'_, AppState>,
    controls_updates: HashMap<String, String>,
    menu_style_updates: HashMap<String, String>,
) -> AppResult<()> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    let (eff_data, _, title_id, _) = effective_paths(&cfg);
    let larp_dir = Path::new(cfg.larp_dir.trim());
    let title_data = Path::new(&eff_data).join(&title_id);
    fs::create_dir_all(&title_data)?;

    let ctrl_path = larp_dir.join("controls.ini");
    let mut ctrl_doc = if ctrl_path.is_file() {
        load_ini(&ctrl_path)
    } else if larp_dir.join("controls.example.ini").is_file() {
        load_ini(&larp_dir.join("controls.example.ini"))
    } else {
        IniDocument::parse("")
    };

    for (k, v) in &controls_updates {
        if v.trim().is_empty() {
            ctrl_doc.remove_key("", k);
        } else {
            ctrl_doc.set("", k, v.trim());
        }
    }
    save_ini(&ctrl_path, &ctrl_doc)?;

    let ms_path = title_data.join("menu_style.ini");
    let mut ms_doc = load_ini(&ms_path);
    for (k, v) in &menu_style_updates {
        ms_doc.set("", k, v.trim());
    }
    save_ini(&ms_path, &ms_doc)?;

    append_launcher_log("INFO", "Controles salvos em controls.ini e menu_style.ini.");
    Ok(())
}

#[tauri::command]
pub fn list_profiles_cmd() -> Vec<LaunchProfile> {
    load_profiles()
}

#[tauri::command]
pub fn save_profile_cmd(profile: LaunchProfile) -> AppResult<Vec<LaunchProfile>> {
    let mut list = load_profiles();
    if let Some(existing) = list.iter_mut().find(|p| p.id == profile.id) {
        *existing = profile;
    } else {
        list.push(profile);
    }
    save_profiles(&list)?;
    Ok(list)
}

#[tauri::command]
pub fn delete_profile_cmd(profile_id: String) -> AppResult<Vec<LaunchProfile>> {
    let mut list = load_profiles();
    if list.iter().any(|p| p.id == profile_id && p.builtin) {
        return Err(AppError::Validation(
            "Perfis nativos não podem ser excluídos (você pode editá-los ou duplicá-los)."
                .into(),
        ));
    }
    list.retain(|p| p.id != profile_id);
    save_profiles(&list)?;
    Ok(list)
}

#[tauri::command]
pub fn reset_builtin_profile_cmd(profile_id: String) -> AppResult<Vec<LaunchProfile>> {
    let builtins = builtin_profiles();
    let orig = builtins
        .into_iter()
        .find(|p| p.id == profile_id)
        .ok_or_else(|| AppError::Validation("Perfil predefinido não encontrado.".into()))?;
    let mut list = load_profiles();
    if let Some(existing) = list.iter_mut().find(|p| p.id == profile_id) {
        *existing = orig;
    } else {
        list.push(orig);
    }
    save_profiles(&list)?;
    Ok(list)
}

#[tauri::command]
pub fn activate_profile_cmd(
    state: State<'_, AppState>,
    profile_id: String,
) -> AppResult<AppSnapshot> {
    ensure_not_running(&state.process)?;
    let list = load_profiles();
    let profile = list
        .into_iter()
        .find(|p| p.id == profile_id)
        .ok_or_else(|| AppError::Validation(format!("Perfil '{profile_id}' não encontrado.")))?;

    let mut cfg = state.config.lock().unwrap().clone();
    let (eff_data, _, title_id, _) = effective_paths(&cfg);
    apply_profile_to_larp_files(
        &profile,
        Path::new(cfg.larp_dir.trim()),
        Path::new(&eff_data),
        &title_id,
    )?;
    cfg.active_profile_id = profile.id;
    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg;
    append_launcher_log("INFO", &format!("Perfil '{}' ativado.", profile.name));
    get_app_state(state)
}

#[tauri::command]
pub fn export_profile_cmd(profile: LaunchProfile, dest_path: String) -> AppResult<()> {
    export_profile_json(&profile, &dest_path)
}

#[tauri::command]
pub fn import_profile_cmd(src_path: String) -> AppResult<Vec<LaunchProfile>> {
    let mut p = import_profile_json(&src_path)?;
    p.id = format!(
        "importado-{}",
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    );
    let mut list = load_profiles();
    list.push(p);
    save_profiles(&list)?;
    Ok(list)
}

#[tauri::command]
pub fn scan_saves_cmd(state: State<'_, AppState>) -> AppResult<SaveScanResult> {
    let cfg = state.config.lock().unwrap().clone();
    let (eff_data, _, title_id, _) = effective_paths(&cfg);
    Ok(scan_saves(&eff_data, &title_id))
}

#[tauri::command]
pub fn list_save_backups_cmd(state: State<'_, AppState>) -> AppResult<Vec<SaveBackupMetadata>> {
    let cfg = state.config.lock().unwrap().clone();
    let (eff_data, _, _, _) = effective_paths(&cfg);
    Ok(list_save_backups_at(&eff_data, cfg.backups_dir.as_deref()))
}

#[tauri::command]
pub async fn create_save_backup_cmd(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    reason: Option<String>,
) -> AppResult<SaveBackupMetadata> {
    // Executa em segundo plano sem bloquear a UI e mesmo com o jogo rodando!
    let cfg = state.config.lock().unwrap().clone();
    let app_c = app.clone();
    tokio::task::spawn_blocking(move || {
        let val = validate_larp_dir(
            &cfg.larp_dir,
            cfg.persistent_data_dir.as_deref(),
            cfg.persistent_cache_dir.as_deref(),
        );
        let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
        let ver = val
            .build_info
            .as_ref()
            .map_or("desconhecida", |b| b.version.as_str())
            .to_string();
        let (_, total_est) = dir_size_and_count(&Path::new(&val.effective_data_dir).join(&title_id));
        let total = total_est.max(1);
        let _ = app_c.emit(
            "background-job-progress",
            BackgroundJobProgress {
                job_id: "save-backup".into(),
                kind: "backup".into(),
                stage: "running".into(),
                current: 0,
                total,
                percent: 5.0,
                message: "Criando backup em segundo plano...".into(),
                done: false,
            },
        );
        let bak = create_save_backup_with_progress(
            &val.effective_data_dir,
            cfg.backups_dir.as_deref(),
            &title_id,
            &ver,
            reason.as_deref().unwrap_or("manual"),
            |n| {
                if n == 1 || n % 10 == 0 {
                    let _ = app_c.emit(
                        "background-job-progress",
                        BackgroundJobProgress {
                            job_id: "save-backup".into(),
                            kind: "backup".into(),
                            stage: "running".into(),
                            current: n,
                            total,
                            percent: ((n as f64 / total as f64) * 100.0).min(99.0),
                            message: format!("Copiando arquivos de save ({n}/{total})..."),
                            done: false,
                        },
                    );
                }
            },
        )?;
        let root = resolve_backups_root(
            Path::new(&val.effective_data_dir),
            cfg.backups_dir.as_deref(),
        );
        let _ = prune_old_backups(&root, cfg.backup_retention_count);
        let _ = app_c.emit(
            "background-job-progress",
            BackgroundJobProgress {
                job_id: "save-backup".into(),
                kind: "backup".into(),
                stage: "done".into(),
                current: bak.file_count,
                total: bak.file_count.max(1),
                percent: 100.0,
                message: format!("Backup {} concluído ({} arquivos).", bak.id, bak.file_count),
                done: true,
            },
        );
        append_launcher_log("INFO", &format!("Backup de save criado: {}", bak.id));
        Ok(bak)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub async fn restore_save_backup_cmd(
    state: State<'_, AppState>,
    backup_id: String,
) -> AppResult<SaveBackupMetadata> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let val = validate_larp_dir(
            &cfg.larp_dir,
            cfg.persistent_data_dir.as_deref(),
            cfg.persistent_cache_dir.as_deref(),
        );
        let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
        let ver = val
            .build_info
            .as_ref()
            .map_or("desconhecida", |b| b.version.as_str());
        let meta = restore_save_backup_at(
            &val.effective_data_dir,
            cfg.backups_dir.as_deref(),
            &title_id,
            &backup_id,
            ver,
        )?;
        append_launcher_log("INFO", &format!("Backup restaurado: {backup_id}"));
        Ok(meta)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub async fn prioritize_manual_slot_cmd(
    state: State<'_, AppState>,
    manual_folder_name: String,
) -> AppResult<()> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let val = validate_larp_dir(
            &cfg.larp_dir,
            cfg.persistent_data_dir.as_deref(),
            cfg.persistent_cache_dir.as_deref(),
        );
        let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
        let ver = val
            .build_info
            .as_ref()
            .map_or("desconhecida", |b| b.version.as_str());
        prioritize_manual_slot(
            &val.effective_data_dir,
            cfg.backups_dir.as_deref(),
            &title_id,
            &manual_folder_name,
            ver,
        )?;
        append_launcher_log(
            "INFO",
            &format!("Slot manual '{manual_folder_name}' priorizado com arquivamento seguro do autosave."),
        );
        Ok(())
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub async fn import_external_save_cmd(
    state: State<'_, AppState>,
    source_path: String,
) -> AppResult<String> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let val = validate_larp_dir(
            &cfg.larp_dir,
            cfg.persistent_data_dir.as_deref(),
            cfg.persistent_cache_dir.as_deref(),
        );
        let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
        let ver = val
            .build_info
            .as_ref()
            .map_or("desconhecida", |b| b.version.as_str());
        let msg = import_external_save(
            &source_path,
            &val.effective_data_dir,
            cfg.backups_dir.as_deref(),
            &title_id,
            ver,
        )?;
        append_launcher_log("INFO", &msg);
        Ok(msg)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub fn check_saves_fingerprint_cmd(state: State<'_, AppState>) -> String {
    let cfg = state.config.lock().unwrap().clone();
    let (eff_data, _, title_id, _) = effective_paths(&cfg);
    check_saves_fingerprint(&eff_data, &title_id)
}

#[tauri::command]
pub async fn export_saves_zip_cmd(
    state: State<'_, AppState>,
    dest_zip: String,
) -> AppResult<usize> {
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let (eff_data, _, title_id, _) = effective_paths(&cfg);
        export_saves_zip(&eff_data, &title_id, &dest_zip)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub fn configure_persistent_data_dir_cmd(
    state: State<'_, AppState>,
    new_data_dir: Option<String>,
    migrate_existing: bool,
) -> AppResult<AppSnapshot> {
    ensure_not_running(&state.process)?;
    let mut cfg = state.config.lock().unwrap().clone();
    let (current_data, _, title_id, _) = effective_paths(&cfg);

    if let Some(ref target) = new_data_dir {
        let trimmed = target.trim().to_string();
        if !trimmed.is_empty() {
            if migrate_existing {
                let _ = migrate_persistent_data_dir(&current_data, &trimmed, &title_id)?;
            } else {
                fs::create_dir_all(&trimmed)?;
            }
            cfg.persistent_data_dir = Some(trimmed);
        } else {
            cfg.persistent_data_dir = None;
        }
    } else {
        cfg.persistent_data_dir = None;
    }

    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg;
    get_app_state(state)
}

#[tauri::command]
pub async fn scan_caches_cmd(state: State<'_, AppState>) -> AppResult<CacheOverview> {
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let (eff_data, eff_cache, title_id, _) = effective_paths(&cfg);
        let set_doc = load_ini(&Path::new(&eff_data).join(&title_id).join("settings.ini"));
        let ini_pipe = set_doc.get("layer", "pipeline_cache_dir").map(str::to_string);
        let custom_pipe = cfg
            .persistent_pipeline_cache_dir
            .as_deref()
            .or(ini_pipe.as_deref());
        scan_caches(&cfg.larp_dir, &eff_cache, custom_pipe)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))
}

#[tauri::command]
pub async fn clear_cache_category_cmd(
    state: State<'_, AppState>,
    category_id: String,
) -> AppResult<u64> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let (eff_data, eff_cache, title_id, _) = effective_paths(&cfg);
        let set_doc = load_ini(&Path::new(&eff_data).join(&title_id).join("settings.ini"));
        let ini_pipe = set_doc.get("layer", "pipeline_cache_dir").map(str::to_string);
        let custom_pipe = cfg
            .persistent_pipeline_cache_dir
            .as_deref()
            .or(ini_pipe.as_deref());
        let freed = clear_cache_category(&eff_cache, custom_pipe, &category_id)?;
        append_launcher_log(
            "INFO",
            &format!("Cache '{category_id}' limpo manualmente ({freed} bytes liberados)."),
        );
        Ok(freed)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub fn query_nv_heap_cmd(state: State<'_, AppState>) -> Option<NvidiaShaderHeapStatus> {
    let cfg = state.config.lock().unwrap().clone();
    let exe = Path::new(cfg.larp_dir.trim()).join("bin").join("larp.exe");
    query_nv_shader_heap(&exe)
}

#[tauri::command]
pub fn set_nv_shader_heap_cmd(
    state: State<'_, AppState>,
    mb: Option<u32>,
) -> AppResult<NvidiaShaderHeapStatus> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    let exe = Path::new(cfg.larp_dir.trim()).join("bin").join("larp.exe");
    let res = apply_nv_shader_heap_elevated(&exe, mb)?;
    append_launcher_log(
        "INFO",
        &format!("Shader Heap NVIDIA atualizado via nv-profile: {:?}", res.heap_mb),
    );
    Ok(res)
}

#[tauri::command]
pub async fn fetch_releases_cmd(
    state: State<'_, AppState>,
    edition: Option<String>,
    force_refresh: Option<bool>,
) -> AppResult<Vec<ReleaseInfo>> {
    let cfg = state.config.lock().unwrap().clone();
    let hw = detect_hardware(&cfg.larp_dir, &cfg.game_dir);
    let chosen = edition
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            if s.eq_ignore_ascii_case("amd-fork") {
                "amd-fork"
            } else if s.eq_ignore_ascii_case("amd") {
                "amd"
            } else {
                "nvidia"
            }
        })
        .unwrap_or_else(|| crate::config::effective_updates_channel(&cfg, &hw.gpu.vendor));
    fetch_releases(&hw.gpu.vendor, chosen, force_refresh.unwrap_or(false)).await
}

#[tauri::command]
pub fn switch_larp_edition_cmd(
    state: State<'_, AppState>,
    edition: String,
) -> AppResult<AppSnapshot> {
    let ed_trim = edition.trim();
    let normalized = if ed_trim.eq_ignore_ascii_case("amd-fork") {
        "amd-fork".to_string()
    } else if ed_trim.eq_ignore_ascii_case("amd") {
        "amd".to_string()
    } else {
        "nvidia".to_string()
    };
    let is_amd_channel = normalized == "amd" || normalized == "amd-fork";

    let mut cfg = state.config.lock().unwrap().clone();
    cfg.larp_edition = normalized.clone();
    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg.clone();

    // Pré-configura upscaler/FG no settings.ini para evitar conflitos DLSS <-> FSR ao trocar edição.
    if !cfg.larp_dir.trim().is_empty() && !cfg.game_dir.trim().is_empty() {
        let val = validate_larp_dir(
            &cfg.larp_dir,
            cfg.persistent_data_dir.as_deref(),
            cfg.persistent_cache_dir.as_deref(),
        );
        let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
        let title_data = Path::new(&val.effective_data_dir).join(&title_id);
        if fs::create_dir_all(&title_data).is_ok() {
            let set_path = title_data.join("settings.ini");
            let mut set_doc = crate::ini::load_ini(&set_path);
            let cur_up = set_doc
                .get("picture", "upscaler")
                .unwrap_or("default")
                .trim()
                .to_ascii_lowercase();
            let cur_fg = set_doc
                .get("picture", "frame_generator")
                .unwrap_or("default")
                .trim()
                .to_ascii_lowercase();
            if is_amd_channel {
                if matches!(cur_up.as_str(), "dlss" | "default" | "") {
                    set_doc.set("picture", "upscaler", "fsr");
                }
                if matches!(cur_fg.as_str(), "dlss" | "default" | "") {
                    set_doc.set("picture", "frame_generator", "fsr");
                }
            } else {
                if matches!(cur_up.as_str(), "fsr" | "default" | "") {
                    set_doc.set("picture", "upscaler", "dlss");
                }
                if matches!(cur_fg.as_str(), "fsr" | "default" | "") {
                    set_doc.set("picture", "frame_generator", "dlss");
                }
            }
            let _ = crate::ini::save_ini(&set_path, &set_doc);
        }
    }

    append_launcher_log(
        "INFO",
        &format!("Edição LARP alternada para '{}'.", normalized.to_uppercase()),
    );
    append_operation_history(
        "config",
        &format!("Canal LARP alterado para {}", normalized.to_uppercase()),
        "Repositório GitHub e flags pré-carregadas atualizados.",
        true,
    );
    get_app_state(state)
}

#[tauri::command]
pub async fn download_prepare_update_cmd(
    app: tauri::AppHandle,
    tag_name: String,
    asset: ReleaseAssetInfo,
) -> AppResult<PreparedUpdate> {
    download_and_prepare_update(&app, &tag_name, &asset).await
}

#[tauri::command]
pub fn setup_nexus_workspace_cmd(
    state: State<'_, AppState>,
    game_dir: String,
    workspace_root: String,
) -> AppResult<AppSnapshot> {
    let raw_root = workspace_root.trim();
    if raw_root.is_empty() {
        return Err(AppError::InvalidPath(
            "Selecione uma pasta de destino para criar o ambiente Nexus-LARP.".into(),
        ));
    }

    let cleaned = raw_root.trim_end_matches(['\\', '/']);
    let base_input = if cleaned.len() == 2 && cleaned.ends_with(':') {
        Path::new(&format!("{cleaned}\\")).to_path_buf()
    } else {
        Path::new(cleaned).to_path_buf()
    };

    let already_named = base_input
        .file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("Nexus-LARP"));
    let root_dir = if already_named {
        base_input
    } else {
        base_input.join("Nexus-LARP")
    };

    let larp_sub = root_dir.join("larp");
    let data_sub = root_dir.join("data");
    let cache_sub = root_dir.join("cache");
    let backups_sub = root_dir.join("backups");
    let launcher_sub = root_dir.join("launcher");

    for dir in [
        &root_dir,
        &larp_sub,
        &data_sub,
        &cache_sub,
        &backups_sub,
        &launcher_sub,
    ] {
        fs::create_dir_all(dir)?;
    }

    let game_trimmed = game_dir.trim().to_string();
    if !game_trimmed.is_empty() && Path::new(&game_trimmed).is_dir() {
        let _ = write_game_dir_txt(&larp_sub, Path::new(&game_trimmed));
    }

    let mut cfg = state.config.lock().unwrap().clone();
    cfg.larp_dir = larp_sub.to_string_lossy().to_string();
    if !game_trimmed.is_empty() {
        cfg.game_dir = game_trimmed;
    }
    cfg.persistent_data_dir = Some(data_sub.to_string_lossy().to_string());
    cfg.persistent_cache_dir = Some(cache_sub.to_string_lossy().to_string());
    cfg.backups_dir = Some(backups_sub.to_string_lossy().to_string());
    cfg.migration_banner_dismissed = true;
    cfg.initial_setup_completed = true;
    if cfg.active_profile_id.trim().is_empty() {
        cfg.active_profile_id = "series-s-padrao".to_string();
    }

    save_config(&cfg)?;
    if launcher_sub != crate::config::app_data_dir() {
        if let Ok(json) = serde_json::to_string_pretty(&cfg) {
            let _ = crate::atomic::atomic_write_str(&launcher_sub.join("config.json"), &json);
        }
        crate::config::write_registry_workspace_root(&root_dir);
    }
    *state.config.lock().unwrap() = cfg;
    append_operation_history(
        "config",
        "Estrutura Nexus-LARP inicializada",
        &format!(
            "Workspace criado em {} (larp/, data/, cache/, backups/).",
            root_dir.display()
        ),
        true,
    );
    append_launcher_log(
        "INFO",
        &format!("Workspace Nexus-LARP configurado em {}", root_dir.display()),
    );
    get_app_state(state)
}

#[tauri::command]
pub async fn apply_prepared_update_cmd(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    extracted_dir: String,
    tag_name: Option<String>,
) -> AppResult<RollbackSnapshot> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    let app_c = app.clone();
    let cfg_clone = cfg.clone();
    let snap = tokio::task::spawn_blocking(move || {
        let val = validate_larp_dir(
            &cfg_clone.larp_dir,
            cfg_clone.persistent_data_dir.as_deref(),
            cfg_clone.persistent_cache_dir.as_deref(),
        );
        let title_id = read_title_id_from_game_dir(Path::new(cfg_clone.game_dir.trim()));
        let ver = val
            .build_info
            .as_ref()
            .map_or("desconhecida", |b| b.version.as_str())
            .to_string();
        let extracted_path = Path::new(&extracted_dir);
        let res = apply_prepared_update_with_progress(
            Some(&app_c),
            Path::new(cfg_clone.larp_dir.trim()),
            &val.effective_data_dir,
            cfg_clone.backups_dir.as_deref(),
            cfg_clone.backup_before_update,
            &title_id,
            &ver,
            extracted_path,
        )?;
        let resolved_tag = tag_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| {
                extracted_path
                    .parent()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .filter(|s| !s.is_empty() && !s.starts_with("nexus-"))
            });
        if let Some(tag) = resolved_tag {
            let is_amd = cfg_clone.larp_edition.eq_ignore_ascii_case("amd")
                || tag.to_ascii_lowercase().contains("amd");
            let root = Path::new(cfg_clone.larp_dir.trim());
            let executable = root.join("bin").join("larp.exe");
            let marker = serde_json::json!({
                "version": tag,
                "channel": if is_amd { "AMD (larp-amd)" } else { "Windows NVIDIA" },
                "exe_sha256": if executable.is_file() { Some(crate::atomic::sha256_file(&executable)?) } else { None }
            });
            atomic_write_str(&root.join(".nexus-larp-release.json"), &marker.to_string())?;
        }
        let g = Path::new(cfg_clone.game_dir.trim());
        if g.is_dir() {
            let _ = write_game_dir_txt(Path::new(cfg_clone.larp_dir.trim()), g);
        }
        Ok::<_, AppError>(res)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))??;
    append_launcher_log(
        "INFO",
        &format!("Atualização aplicada com snapshot de rollback {}.", snap.id),
    );
    Ok(snap)
}

#[tauri::command]
pub fn list_rollbacks_cmd(state: State<'_, AppState>) -> Vec<RollbackSnapshot> {
    let cfg = state.config.lock().unwrap().clone();
    list_rollbacks(Path::new(cfg.larp_dir.trim()))
}

#[tauri::command]
pub async fn restore_rollback_cmd(
    state: State<'_, AppState>,
    snapshot_id: String,
) -> AppResult<()> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    let id_c = snapshot_id.clone();
    tokio::task::spawn_blocking(move || restore_rollback(Path::new(cfg.larp_dir.trim()), &id_c))
        .await
        .map_err(|e| AppError::Process(e.to_string()))??;
    append_launcher_log("INFO", &format!("Rollback restaurado: {snapshot_id}"));
    Ok(())
}

#[tauri::command]
pub async fn analyze_logs_cmd(state: State<'_, AppState>) -> AppResult<DiagnosticsReport> {
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let host_vendor = crate::hardware::detect_gpu_vendor_fast();
        let runtime_dir = crate::config::active_runtime_dir(&cfg, &host_vendor);
        let (eff_data, eff_cache, title_id, _) = effective_paths(&cfg);
        analyze_logs(&runtime_dir, &eff_data, &eff_cache, &title_id)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))
}

#[tauri::command]
pub fn export_technical_report_cmd(
    state: State<'_, AppState>,
    dest_path: String,
    format: String,
) -> AppResult<()> {
    let cfg = state.config.lock().unwrap().clone();
    let host_vendor = crate::hardware::detect_gpu_vendor_fast();
    let runtime_dir = crate::config::active_runtime_dir(&cfg, &host_vendor);
    let (eff_data, eff_cache, title_id, _) = effective_paths(&cfg);
    let report = analyze_logs(&runtime_dir, &eff_data, &eff_cache, &title_id);
    export_technical_report(&report, &dest_path, &format)
}

#[tauri::command]
pub fn read_raw_log_tail_cmd(
    state: State<'_, AppState>,
    kind: String,
    max_lines: Option<usize>,
) -> Vec<String> {
    let cfg = state.config.lock().unwrap().clone();
    let (eff_data, _, title_id, _) = effective_paths(&cfg);
    read_raw_log_tail(&cfg.larp_dir, &eff_data, &title_id, &kind, max_lines.unwrap_or(200))
}

#[tauri::command]
pub fn list_operation_history_cmd() -> Vec<OperationHistoryEntry> {
    list_operation_history()
}

#[tauri::command]
pub fn reset_launcher_ui_preferences_cmd(state: State<'_, AppState>) -> AppResult<AppSnapshot> {
    let mut cfg = state.config.lock().unwrap().clone();
    cfg.sidebar_collapsed = false;
    cfg.room_mode_enabled = false;
    cfg.animations_enabled = true;
    cfg.controller_visual_profile = "8bitdo-ultimate-24g-purple".to_string();
    cfg.warn_no_controller = true;
    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg;
    append_operation_history(
        "config",
        "Preferências visuais restauradas",
        "Preferências de interface do Nexus restauradas sem alterar saves, caches ou arquivos do LARP.",
        true,
    );
    get_app_state(state)
}

#[tauri::command]
pub fn run_official_zip_logs_cmd(state: State<'_, AppState>) -> AppResult<String> {
    let cfg = state.config.lock().unwrap().clone();
    let (eff_data, eff_cache, _, _) = effective_paths(&cfg);
    run_official_zip_logs(&cfg.larp_dir, &eff_data, &eff_cache)
}

#[tauri::command]
pub fn read_launcher_log_cmd() -> Vec<String> {
    read_launcher_log(200)
}

#[tauri::command]
pub async fn set_shader_turbo_mod_cmd(
    state: State<'_, AppState>,
    enabled: bool,
    preload_threads: Option<String>,
    kept_mips_mb: Option<u32>,
    preload_all_pso: Option<bool>,
    isolate_cache_by_version: Option<bool>,
) -> AppResult<AppSnapshot> {
    let mut cfg = state.config.lock().unwrap().clone();
    let new_cfg = tokio::task::spawn_blocking(move || {
        apply_shader_turbo_mod(
            &mut cfg,
            enabled,
            preload_threads,
            kept_mips_mb,
            preload_all_pso,
            isolate_cache_by_version,
        )?;
        Ok::<_, AppError>(cfg)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))??;
    *state.config.lock().unwrap() = new_cfg;
    get_app_state(state)
}

#[tauri::command]
pub async fn set_fps_boost_mod_cmd(
    state: State<'_, AppState>,
    enabled: bool,
    fg_2x: Option<bool>,
    lock_30: Option<bool>,
) -> AppResult<AppSnapshot> {
    let mut cfg = state.config.lock().unwrap().clone();
    let new_cfg = tokio::task::spawn_blocking(move || {
        toggle_fps_boost_mod(&mut cfg, enabled, fg_2x, lock_30)?;
        Ok::<_, AppError>(cfg)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))??;
    *state.config.lock().unwrap() = new_cfg;
    get_app_state(state)
}

#[tauri::command]
pub async fn set_quality_fps_boost_mod_cmd(
    state: State<'_, AppState>,
    enabled: bool,
    tier: Option<String>,
    fg_mode: Option<String>,
    mfg_unlocker: Option<bool>,
) -> AppResult<AppSnapshot> {
    let mut cfg = state.config.lock().unwrap().clone();
    let new_cfg = tokio::task::spawn_blocking(move || {
        toggle_quality_fps_boost_mod(&mut cfg, enabled, tier, fg_mode, mfg_unlocker)?;
        Ok::<_, AppError>(cfg)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))??;
    *state.config.lock().unwrap() = new_cfg;
    get_app_state(state)
}

#[tauri::command]
pub async fn export_shader_cache_pack_cmd(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    dest_zip: String,
) -> AppResult<usize> {
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let preview = build_launch_preview(&cfg, false);
        export_shader_cache_pack(Some(&app), &preview.effective_cache_dir, &dest_zip)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub async fn import_shader_cache_pack_cmd(
    state: State<'_, AppState>,
    src_zip: String,
) -> AppResult<usize> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let preview = build_launch_preview(&cfg, false);
        import_shader_cache_pack(&preview.effective_cache_dir, &src_zip)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub async fn launch_game_cmd(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> AppResult<RunningGameStatus> {
    let cfg = state.config.lock().unwrap().clone();
    let process = state.process.clone();
    let ui = app.clone();
    let _ = ui.emit("launch-preparation", ("launch", 0usize, 0usize));
    let result = tokio::task::spawn_blocking(move || {
        if cfg.active_project_id == "nexus-vodka" {
            let project = list_managed_projects().into_iter()
                .find(|p| p.manifest.id == cfg.active_project_id)
                .ok_or_else(|| AppError::Validation("Projeto selecionado não encontrado.".into()))?;
            let version = project.installed_versions.iter()
                .find(|v| v.tag == cfg.active_project_version)
                .ok_or_else(|| AppError::Validation("Versão selecionada não instalada.".into()))?;
            return crate::vodka::launch(&app, &process, &cfg, Path::new(&version.install_dir), &version.tag);
        }
        launch_game(&app, &process, &cfg)
    }).await;
    let _ = ui.emit("launch-preparation", ("done", 0usize, 0usize));
    result.map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub fn dry_run_larp_cmd(state: State<'_, AppState>) -> AppResult<DryRunResult> {
    let cfg = state.config.lock().unwrap().clone();
    dry_run_larp(&cfg)
}

#[tauri::command]
pub fn get_running_status_cmd(state: State<'_, AppState>) -> RunningGameStatus {
    get_running_status(&state.process)
}

#[tauri::command]
pub fn terminate_running_game_cmd(state: State<'_, AppState>) -> AppResult<()> {
    terminate_running_game(&state.process)
}

#[tauri::command]
pub fn open_folder_in_explorer(path: String) -> AppResult<()> {
    let p = Path::new(path.trim());
    if !p.exists() {
        return Err(AppError::InvalidPath(format!(
            "Pasta não encontrada: {}",
            p.display()
        )));
    }
    tauri_plugin_opener::open_path(p, None::<&str>)
        .map_err(|e| AppError::Process(e.to_string()))
}

#[tauri::command]
pub async fn sync_shader_cache_duality_cmd(
    state: State<'_, AppState>,
    extra_source_dir: Option<String>,
) -> AppResult<ShaderDualitySyncReport> {
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let val = validate_larp_dir(
            &cfg.larp_dir,
            cfg.persistent_data_dir.as_deref(),
            cfg.persistent_cache_dir.as_deref(),
        );
        let extras: Vec<std::path::PathBuf> = extra_source_dir
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| vec![std::path::PathBuf::from(s)])
            .unwrap_or_default();
        let rep = sync_shader_cache_duality(Path::new(&val.effective_cache_dir), &extras)?;
        append_operation_history(
            "cache",
            "Dualidade de Shaders sincronizada",
            &format!(
                "{} hardlinks + {} cópias para {} ({} já existentes, {} inválidos/parciais ignorados).",
                rep.linked_files,
                rep.copied_files,
                rep.target_dir,
                rep.skipped_existing,
                rep.skipped_invalid
            ),
            true,
        );
        Ok(rep)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

pub fn sync_discord_rpc_snapshot(
    cfg: &LauncherConfig,
    mgr: &Arc<Mutex<ProcessManager>>,
    rpc: &Arc<Mutex<DiscordRpcManager>>,
) -> DiscordRpcStatus {
    let running = get_running_status(mgr).running;
    let labels = PRESENCE_LABELS.get_or_init(Default::default).lock().unwrap();
    let mut rpc_guard = rpc.lock().unwrap();
    if labels.larp_dir != cfg.larp_dir || labels.version.is_empty() {
        return rpc_guard.sync_presence(cfg, running, "—", "—", "—", "—");
    }
    rpc_guard.sync_presence(cfg, running, &labels.version, &labels.console, &labels.resolution, &labels.fps)
}

#[tauri::command]
pub fn get_discord_rpc_status_cmd(state: State<'_, AppState>) -> DiscordRpcStatus {
    let cfg = state.config.lock().unwrap().clone();
    sync_discord_rpc_snapshot(&cfg, &state.process, &state.discord_rpc)
}

#[tauri::command]
pub fn set_discord_rpc_enabled_cmd(
    state: State<'_, AppState>,
    enabled: bool,
) -> AppResult<AppSnapshot> {
    let mut cfg = state.config.lock().unwrap().clone();
    cfg.discord_rpc_enabled = enabled;
    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg.clone();
    sync_discord_rpc_snapshot(&cfg, &state.process, &state.discord_rpc);
    get_app_state(state)
}

#[tauri::command]
pub fn save_discord_rpc_config_cmd(
    state: State<'_, AppState>,
    enabled: bool,
    app_id: String,
) -> AppResult<(AppSnapshot, DiscordRpcStatus)> {
    let mut cfg = state.config.lock().unwrap().clone();
    cfg.discord_rpc_enabled = enabled;
    cfg.discord_app_id = app_id.trim().to_string();
    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg.clone();
    let rpc_status = sync_discord_rpc_snapshot(&cfg, &state.process, &state.discord_rpc);
    let snap = get_app_state(state)?;
    Ok((snap, rpc_status))
}

#[tauri::command]
pub fn switch_runtime_engine_cmd(
    state: State<'_, AppState>,
    engine: String,
    edition: Option<String>,
) -> AppResult<AppSnapshot> {
    ensure_not_running(&state.process)?;
    let norm_engine = if engine.trim().eq_ignore_ascii_case("doomsday") {
        "doomsday".to_string()
    } else {
        "larp".to_string()
    };

    let mut cfg = state.config.lock().unwrap().clone();
    cfg.runtime_engine = norm_engine.clone();
    if let Some(ed) = edition {
        let ed_trim = ed.trim();
        if !ed_trim.is_empty() {
            cfg.larp_edition = if ed_trim.eq_ignore_ascii_case("amd") {
                "amd".to_string()
            } else {
                "nvidia".to_string()
            };
        }
    }
    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg.clone();

    append_launcher_log(
        "INFO",
        &format!(
            "Runtime alternado para {} (edição {}).",
            norm_engine.to_uppercase(),
            cfg.larp_edition
        ),
    );
    append_operation_history(
        "config",
        &format!("Runtime alterado para {}", norm_engine.to_uppercase()),
        "Alternado com segurança mantendo data/, cache/ e saves compartilhados.",
        true,
    );
    get_app_state(state)
}

#[tauri::command]
pub fn set_nexus_booster_cmd(
    state: State<'_, AppState>,
    enabled: bool,
    audio_fix: Option<bool>,
    doomsday_safe_queues: Option<bool>,
) -> AppResult<AppSnapshot> {
    let mut cfg = state.config.lock().unwrap().clone();
    cfg.nexus_booster_enabled = enabled;
    if let Some(af) = audio_fix {
        cfg.doomsday_audio_fix = af;
    }
    if let Some(sq) = doomsday_safe_queues {
        cfg.doomsday_safe_queues = sq;
    }
    if enabled && !cfg.mod_shader_turbo_cache && !cfg.runtime_engine.eq_ignore_ascii_case("doomsday") {
        // Mantém Dualidade de Shaders + Turbo Preload alinhados
        cfg.mod_shader_isolate_cache_by_version = false;
    }
    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg.clone();

    append_launcher_log(
        "INFO",
        &format!(
            "Nexus Turbo Booster {} (runtime={}, audio_fix={}, safe_queues={}).",
            if enabled { "ATIVADO" } else { "DESATIVADO" },
            cfg.runtime_engine,
            cfg.doomsday_audio_fix,
            cfg.doomsday_safe_queues
        ),
    );
    get_app_state(state)
}

#[tauri::command]
pub async fn import_doomsday_package_cmd(
    state: State<'_, AppState>,
    source_path: String,
    edition: String,
) -> AppResult<(AppSnapshot, ImportDoomsdayResult)> {
    ensure_not_running(&state.process)?;
    let mut cfg = state.config.lock().unwrap().clone();
    let norm_ed = if edition.trim().eq_ignore_ascii_case("amd") {
        "amd"
    } else {
        "nvidia"
    };

    let dest_dir = {
        let configured = if norm_ed == "amd" {
            cfg.doomsday_amd_dir.trim()
        } else {
            cfg.doomsday_nvidia_dir.trim()
        };
        if !configured.is_empty() {
            std::path::PathBuf::from(configured)
        } else if let Some(parent) = Path::new(cfg.larp_dir.trim()).parent() {
            parent.join(format!("doomsday-{norm_ed}"))
        } else {
            crate::config::app_data_dir()
                .parent()
                .map(|p| p.join(format!("doomsday-{norm_ed}")))
                .unwrap_or_else(|| Path::new("C:\\Nexus-LARP").join(format!("doomsday-{norm_ed}")))
        }
    };

    let src_buf = std::path::PathBuf::from(source_path.trim());
    let dst_buf = dest_dir.clone();
    let ed_str = norm_ed.to_string();
    let res = tokio::task::spawn_blocking(move || import_doomsday_package(&src_buf, &dst_buf, &ed_str))
        .await
        .map_err(|e| AppError::Process(e.to_string()))??;

    if norm_ed == "amd" {
        cfg.doomsday_amd_dir = res.dest_dir.clone();
    } else {
        cfg.doomsday_nvidia_dir = res.dest_dir.clone();
    }
    cfg.larp_edition = norm_ed.to_string();
    cfg.runtime_engine = "doomsday".to_string();
    if !cfg.game_dir.trim().is_empty() && Path::new(cfg.game_dir.trim()).is_dir() {
        let _ = write_game_dir_txt(Path::new(&res.dest_dir), Path::new(cfg.game_dir.trim()));
    }
    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg.clone();

    let snap = get_app_state(state)?;
    Ok((snap, res))
}

#[tauri::command]
pub async fn compile_doomsday_pipelines_cmd(
    state: State<'_, AppState>,
    full: Option<bool>,
) -> AppResult<String> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    let run_full = full.unwrap_or(false);
    tokio::task::spawn_blocking(move || run_doomsday_compile_pipelines(&cfg, run_full))
        .await
        .map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub fn mark_whats_new_seen_cmd(
    state: State<'_, AppState>,
    version: String,
) -> AppResult<AppSnapshot> {
    let mut cfg = state.config.lock().unwrap().clone();
    cfg.last_seen_launcher_version = version.trim().to_string();
    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg;
    get_app_state(state)
}

#[tauri::command]
pub async fn uninstall_larp_cmd(
    state: State<'_, AppState>,
    mode: String,
) -> AppResult<UninstallLarpResult> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let host_vendor = crate::hardware::detect_gpu_vendor_fast();
        let runtime_dir = crate::config::active_runtime_dir(&cfg, &host_vendor);
        let val = validate_larp_dir(
            &runtime_dir,
            cfg.persistent_data_dir.as_deref(),
            cfg.persistent_cache_dir.as_deref(),
        );
        let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
        let cur_ver = val
            .build_info
            .as_ref()
            .map_or("desconhecida", |b| b.version.as_str())
            .to_string();
        uninstall_larp_at(
            Path::new(runtime_dir.trim()),
            &val.effective_data_dir,
            &val.effective_cache_dir,
            cfg.backups_dir.as_deref(),
            &title_id,
            &cur_ver,
            &mode,
        )
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub async fn inspect_background_vram_cmd() -> AppResult<BackgroundVramReport> {
    tokio::task::spawn_blocking(inspect_background_vram)
        .await
        .map_err(|e| AppError::Process(e.to_string()))
}

#[tauri::command]
pub async fn close_background_vram_apps_cmd(process_names: Vec<String>) -> AppResult<usize> {
    tokio::task::spawn_blocking(move || {
        let count = close_allowlisted_background_apps(&process_names);
        append_operation_history(
            "config",
            "VRAM em 2º plano liberada",
            &format!("Encerrados {count} processo(s) de fundo para liberar VRAM/GPU antes do jogo."),
            true,
        );
        count
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))
}

#[tauri::command]
pub async fn check_launcher_update_cmd(force_refresh: Option<bool>) -> AppResult<LauncherReleaseCheck> {
    check_launcher_update(None, force_refresh.unwrap_or(false)).await
}

#[tauri::command]
pub async fn apply_launcher_update_cmd(
    app: tauri::AppHandle,
) -> AppResult<LauncherUpdateApplyResult> {
    apply_launcher_update_and_restart(&app).await
}

#[tauri::command]
pub async fn get_adaptive_streaming_plan_cmd(
    state: State<'_, AppState>,
) -> AppResult<AdaptiveStreamingPlan> {
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || build_adaptive_streaming_plan_for_config(&cfg))
        .await
        .map_err(|e| AppError::Process(e.to_string()))
}

#[tauri::command]
pub fn apply_recommended_streaming_fix_cmd(
    state: State<'_, AppState>,
    clamp_resolution: Option<bool>,
    log_signature: Option<String>,
) -> AppResult<AppSnapshot> {
    ensure_not_running(&state.process)?;
    let mut cfg = state.config.lock().unwrap().clone();
    let plan = build_adaptive_streaming_plan_for_config(&cfg);
    cfg.execution_mode = "nexus_optimized".to_string();
    cfg.adaptive_streaming_enabled = true;
    let should_clamp = clamp_resolution.unwrap_or(false);
    if should_clamp {
        cfg.auto_clamp_oversized_resolution = true;
    }
    if cfg.memory_profile.trim().is_empty()
        || cfg.memory_profile == "original"
        || cfg.memory_profile == "balanced"
    {
        cfg.memory_profile = "texture_integrity".to_string();
    }

    let host_vendor = crate::hardware::detect_gpu_vendor_fast();
    let runtime_dir = crate::config::active_runtime_dir(&cfg, &host_vendor);
    let val = validate_larp_dir(
        &runtime_dir,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
    let title_data = Path::new(&val.effective_data_dir).join(&title_id);
    if should_clamp && title_data.is_dir() {
        let set_path = title_data.join("settings.ini");
        if set_path.is_file() && plan.resolution_exceeds_monitor {
            if let Some(ref clamped) = plan.suggested_clamp_resolution {
                let mut doc = load_ini(&set_path);
                doc.set("picture", "resolution", clamped);
                let _ = save_ini(&set_path, &doc);
            }
        }
    }

    if let Some(sig) = log_signature.filter(|s| !s.trim().is_empty()) {
        cfg.dismissed_pager_log_signature = sig;
    } else if let Ok(meta) = fs::metadata(Path::new(runtime_dir.trim()).join("logs").join("play.log"))
    {
        let mod_secs = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        cfg.dismissed_pager_log_signature = format!("{mod_secs}:{}", meta.len());
    }

    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg;
    append_launcher_log(
        "INFO",
        &format!(
            "Correção Adaptive Streaming aplicada (stream_budget adaptativo{}; resolução alterada={should_clamp}).",
            plan.recommended_stream_budget_mb
        ),
    );
    append_operation_history(
        "config",
        "Correção Nexus Adaptive Streaming aplicada",
        "Modo Nexus Optimized + Integridade de Texturas ativados contra recusas do pager.",
        true,
    );
    get_app_state(state)
}

#[derive(Debug, Clone, Serialize)]
pub struct WindowMonitorMoveResult {
    pub fell_back_to_primary: bool,
    pub target_monitor_label: String,
}

#[tauri::command]
pub fn list_monitors_cmd() -> Vec<crate::hardware::MonitorDisplayInfo> {
    crate::hardware::list_monitors()
}

#[tauri::command]
pub fn apply_window_monitor_cmd(
    app: tauri::AppHandle,
    monitor_id: String,
    fullscreen: bool,
    maximize: bool,
) -> AppResult<WindowMonitorMoveResult> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| AppError::Process("Janela principal indisponível.".into()))?;
    let (fell_back_to_primary, target_monitor_label) =
        crate::position_launcher_window_on_monitor(&win, &monitor_id, fullscreen, maximize);
    Ok(WindowMonitorMoveResult {
        fell_back_to_primary,
        target_monitor_label,
    })
}

#[tauri::command]
pub fn dismiss_pager_banner_cmd(
    state: State<'_, AppState>,
    log_signature: String,
) -> AppResult<AppSnapshot> {
    let mut cfg = state.config.lock().unwrap().clone();
    cfg.dismissed_pager_log_signature = log_signature;
    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg;
    get_app_state(state)
}

#[tauri::command]
pub fn list_managed_projects_cmd() -> Vec<ManagedProject> {
    list_managed_projects()
}

#[tauri::command]
pub async fn discover_project_from_source_cmd(
    source_input: String,
    custom_name: Option<String>,
) -> AppResult<ManagedProject> {
    discover_project_from_source(&source_input, custom_name.as_deref()).await
}

#[tauri::command]
pub fn add_or_update_managed_project_cmd(
    project: ManagedProject,
) -> AppResult<Vec<ManagedProject>> {
    let reg = crate::config::app_data_dir().join("projects.json");
    let adapters = crate::config::app_data_dir().join("adapters");
    let mut list = load_projects_at(&reg);
    if let Some(pos) = list
        .iter()
        .position(|p| p.manifest.id == project.manifest.id)
    {
        list[pos] = project;
    } else {
        list.push(project);
    }
    save_projects_at(&reg, &adapters, &list)?;
    Ok(list)
}

#[tauri::command]
pub fn remove_managed_project_cmd(project_id: String) -> AppResult<Vec<ManagedProject>> {
    let reg = crate::config::app_data_dir().join("projects.json");
    let adapters = crate::config::app_data_dir().join("adapters");
    let mut list = load_projects_at(&reg);
    if list
        .iter()
        .any(|p| p.manifest.id == project_id && p.is_builtin)
    {
        return Err(AppError::Validation(
            "Adaptadores oficiais embutidos não podem ser removidos.".into(),
        ));
    }
    list.retain(|p| p.manifest.id != project_id);
    save_projects_at(&reg, &adapters, &list)?;
    Ok(list)
}

#[tauri::command]
pub async fn fetch_project_releases_cmd(
    project_id: String,
    force_refresh: Option<bool>,
) -> AppResult<Vec<ProjectReleaseInfo>> {
    let reg = crate::config::app_data_dir().join("projects.json");
    let adapters = crate::config::app_data_dir().join("adapters");
    let mut list = load_projects_at(&reg);
    let idx = list
        .iter()
        .position(|p| p.manifest.id == project_id)
        .ok_or_else(|| AppError::Validation(format!("Projeto não encontrado: {project_id}")))?;
    let rels = fetch_project_releases(&list[idx], force_refresh.unwrap_or(false)).await?;
    if let Some(first) = rels.first() {
        list[idx].latest_remote_tag = Some(first.tag_name.clone());
        list[idx].latest_remote_published_at = Some(first.published_at.clone());
        list[idx].last_checked_at = Some(chrono::Local::now().to_rfc3339());
        let _ = save_projects_at(&reg, &adapters, &list);
    }
    Ok(rels)
}

#[tauri::command]
pub async fn install_project_release_cmd(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    tag: String,
    asset_url: String,
    asset_name: String,
    expected_sha256: Option<String>,
) -> AppResult<ManagedProject> {
    ensure_not_running(&state.process)?;
    install_project_release(
        Some(&app),
        &project_id,
        &tag,
        &asset_url,
        &asset_name,
        expected_sha256.as_deref(),
    )
    .await
}

/// Explicit user action in the Projects view, separate from the LARP runtime.
#[tauri::command]
pub async fn repair_vodka_dependencies_cmd(state: State<'_, AppState>) -> AppResult<()> {
    let process = state.process.clone();
    tokio::task::spawn_blocking(move || {
        let _gate = crate::process::LAUNCH_GATE.lock().unwrap();
        ensure_not_running(&process)?;
        let engines = crate::project_manager::engines_install_root();
        let relative = Path::new("nexus-vodka").join(crate::project_manager::sanitize_slug(crate::vodka::TAG));
        let path = engines.join(&relative);
        if path.canonicalize()? != engines.canonicalize()?.join(relative) {
            return Err(AppError::InvalidPath(path.display().to_string()));
        }
        crate::vodka::install_dependencies(&path)
    }).await.map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub fn launch_independent_project_cmd(app: tauri::AppHandle, state: State<'_, AppState>, project_id: String, tag: String) -> AppResult<()> {
    ensure_not_running(&state.process)?;
    let project = list_managed_projects().into_iter().find(|p| p.manifest.id == project_id)
        .ok_or_else(|| AppError::Validation("Projeto desconhecido.".into()))?;
    let ver = project.installed_versions.iter().find(|v| v.tag == tag)
        .ok_or_else(|| AppError::Validation("Instalação desconhecida.".into()))?;
    let dir = Path::new(&ver.install_dir).canonicalize()?;
    let exe = Path::new(&ver.executable_path).canonicalize()?;
    let rel = Path::new(&project.manifest.executable_rel_path);
    if project.manifest.compatibility != "independent" || rel.is_absolute() || !exe.starts_with(&dir)
        || !exe.is_file() || !exe.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))
        || dir.join(rel).canonicalize()? != exe
    {
        return Err(AppError::Validation("Executável independente incompatível com o manifest desta instalação.".into()));
    }
    let cwd = if project.manifest.working_dir_mode == "exe_dir" { exe.parent().unwrap_or(&dir) } else { &dir };
    // Earlier auto-discovery assigned the LARP template to standalone programs.
    let legacy = ["run", "{game_exe}", "--execute"];
    let mut cmd = std::process::Command::new(&exe);
    if project_id == "nexus-vodka" {
        let cfg = state.config.lock().unwrap().clone();
        crate::vodka::launch(&app, &state.process, &cfg, &dir, &tag)?;
        return Ok(());
    } else if project.manifest.launch_args_template != legacy {
        cmd.args(&project.manifest.launch_args_template);
    }
    let mut child = cmd.current_dir(cwd).envs(&project.manifest.extra_env).spawn()?;
    std::thread::spawn(move || { let _ = child.wait(); });
    Ok(())
}

#[tauri::command]
pub fn activate_project_version_cmd(
    state: State<'_, AppState>,
    project_id: String,
    tag: String,
) -> AppResult<AppSnapshot> {
    ensure_not_running(&state.process)?;
    let reg = crate::config::app_data_dir().join("projects.json");
    let adapters = crate::config::app_data_dir().join("adapters");
    let mut list = load_projects_at(&reg);
    let idx = list
        .iter()
        .position(|p| p.manifest.id == project_id)
        .ok_or_else(|| AppError::Validation(format!("Projeto não encontrado: {project_id}")))?;

    let ver = list[idx]
        .installed_versions
        .iter()
        .find(|v| v.tag == tag)
        .ok_or_else(|| {
            AppError::Validation(format!("Versão {tag} não está instalada para {project_id}."))
        })?
        .clone();

    if !Path::new(&ver.install_dir).is_dir() {
        return Err(AppError::InvalidPath(format!(
            "Diretório da versão não encontrado: {}",
            ver.install_dir
        )));
    }
    if list[idx].manifest.compatibility == "unknown" {
        return Err(AppError::Validation(
            "Este projeto não usa a estrutura compatível do LARP; configure um perfil/adaptador compatível antes de ativá-lo como runtime principal.".into(),
        ));
    }

    // Independent runtimes (currently Nexus Hybrid/VODKA) are selectable as
    // the active launcher project, but must not be forced through the LARP
    // executable/layout validation below. Their own launch adapter validates
    // the installed executable when the user presses Play.
    if list[idx].manifest.compatibility == "independent" {
        if project_id != "nexus-vodka" {
            return Err(AppError::Validation("Este projeto independente deve ser iniciado pelo seu próprio card.".into()));
        }
        crate::vodka::validate_runtime(Path::new(&ver.install_dir))?;
        list[idx].active_version = Some(tag.clone());
        let proj_name = list[idx].manifest.name.clone();
        save_projects_at(&reg, &adapters, &list)?;
        let mut cfg = state.config.lock().unwrap().clone();
        cfg.active_project_id = project_id.clone();
        cfg.active_project_version = tag.clone();
        cfg.mod_shader_isolate_cache_by_version = true;
        save_config(&cfg)?;
        *state.config.lock().unwrap() = cfg;
        append_launcher_log("INFO", &format!("Ativado runtime independente {tag} do projeto {proj_name} em {}.", ver.install_dir));
        append_operation_history("update", &format!("Projeto ativado: {proj_name} ({tag})"), "Runtime independente com dados e cache isolados.", true);
        return get_app_state(state);
    }

    let dir = Path::new(&ver.install_dir).canonicalize()?;
    let exe = Path::new(&ver.executable_path).canonicalize()?;
    if !exe.starts_with(&dir) || crate::larp_install::resolve_runtime_exe(&dir)
        .and_then(|(p, _)| p.canonicalize().ok()).as_ref() != Some(&exe) {
        return Err(AppError::Validation("O perfil selecionado não resolve um executável LARP compatível dentro da instalação.".into()));
    }
    list[idx].active_version = Some(tag.clone());
    let proj_name = list[idx].manifest.name.clone();
    save_projects_at(&reg, &adapters, &list)?;

    let mut cfg = state.config.lock().unwrap().clone();
    cfg.active_project_id = project_id.clone();
    cfg.active_project_version = tag.clone();
    if project_id == "iceboerg-larp-amd" {
        cfg.larp_edition = "amd-fork".to_string();
    } else if project_id == "larpcity-larp" {
        cfg.larp_edition = if tag.to_ascii_lowercase().contains("amd") || fs::read_to_string(dir.join("BUILD.txt")).unwrap_or_default().lines().next().unwrap_or("").to_ascii_lowercase().contains("amd") {
            "amd".to_string()
        } else {
            "nvidia".to_string()
        };
    }
    cfg.larp_dir = ver.install_dir.clone();
    cfg.mod_shader_isolate_cache_by_version = true;
    if !cfg.game_dir.trim().is_empty() && Path::new(cfg.game_dir.trim()).is_dir() {
        let _ = write_game_dir_txt(Path::new(&cfg.larp_dir), Path::new(cfg.game_dir.trim()));
    }
    save_config(&cfg)?;
    *state.config.lock().unwrap() = cfg;

    append_launcher_log(
        "INFO",
        &format!("Ativada versão {tag} do projeto {proj_name} em {}.", ver.install_dir),
    );
    append_operation_history(
        "update",
        &format!("Projeto ativado: {proj_name} ({tag})"),
        "Cache isolado mantido ativo para evitar mistura de pipelines incompatíveis.",
        true,
    );
    get_app_state(state)
}

#[tauri::command]
pub fn uninstall_project_version_cmd(
    state: State<'_, AppState>,
    project_id: String,
    tag: String,
) -> AppResult<ManagedProject> {
    ensure_not_running(&state.process)?;
    let cfg = state.config.lock().unwrap().clone();
    let engines_root = crate::project_manager::engines_install_root();
    if cfg.active_project_id == project_id && cfg.active_project_version == tag {
        return Err(AppError::Validation("Ative outra versão antes de remover o runtime em uso.".into()));
    }
    let reg = crate::config::app_data_dir().join("projects.json");
    let adapters = crate::config::app_data_dir().join("adapters");
    uninstall_project_version_at(&reg, &adapters, &engines_root, &project_id, &tag)
}

#[tauri::command]
pub fn export_adapter_manifest_cmd(project_id: String, dest_path: String) -> AppResult<()> {
    let list = list_managed_projects();
    let proj = list
        .into_iter()
        .find(|p| p.manifest.id == project_id)
        .ok_or_else(|| AppError::Validation(format!("Projeto não encontrado: {project_id}")))?;
    let json = serde_json::to_string_pretty(&proj.manifest)?;
    atomic_write_str(Path::new(dest_path.trim()), &json)
}

#[tauri::command]
pub fn import_adapter_manifest_cmd(src_path: String) -> AppResult<ManagedProject> {
    let raw = fs::read_to_string(src_path.trim())?;
    let manifest: UniversalAdapterManifest = serde_json::from_str(&raw)?;
    if manifest.id.trim().is_empty() || manifest.name.trim().is_empty() {
        return Err(AppError::Validation(
            "Manifest inválido: campos `id` e `name` são obrigatórios.".into(),
        ));
    }
    let proj = ManagedProject {
        manifest,
        installed_versions: Vec::new(),
        active_version: None,
        latest_remote_tag: None,
        latest_remote_published_at: None,
        readme_excerpt: None,
        last_checked_at: Some(chrono::Local::now().to_rfc3339()),
        is_builtin: false,
    };
    let reg = crate::config::app_data_dir().join("projects.json");
    let adapters = crate::config::app_data_dir().join("adapters");
    let mut list = load_projects_at(&reg);
    list.retain(|p| p.manifest.id != proj.manifest.id);
    list.push(proj.clone());
    save_projects_at(&reg, &adapters, &list)?;
    Ok(proj)
}

pub fn init_app_state() -> AppState {
    let mut cfg = load_config();
    if cfg.runtime_engine.trim() != "larp" {
        cfg.runtime_engine = "larp".to_string();
        let _ = save_config(&cfg);
    }
    crate::mods::sanitize_legacy_preset_artifacts(&mut cfg);
    AppState {
        config: Mutex::new(cfg),
        process: Arc::new(Mutex::new(ProcessManager::default())),
        discord_rpc: Arc::new(Mutex::new(DiscordRpcManager::default())),
    }
}
