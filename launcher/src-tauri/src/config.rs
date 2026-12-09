use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::atomic::{atomic_write_str, copy_dir_recursive};
use crate::error::AppResult;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OnLaunchAction {
    KeepOpen,
    Minimize,
    Close,
}

impl Default for OnLaunchAction {
    fn default() -> Self {
        Self::Minimize
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LauncherConfig {
    pub larp_dir: String,
    pub game_dir: String,
    pub active_profile_id: String,
    pub persistent_data_dir: Option<String>,
    pub persistent_cache_dir: Option<String>,
    pub persistent_pipeline_cache_dir: Option<String>,
    pub backups_dir: Option<String>,
    pub auto_backup_on_launch: bool,
    pub backup_after_exit: bool,
    pub backup_before_update: bool,
    pub backup_on_change: bool,
    pub backup_check_interval_sec: u32,
    pub backup_retention_count: u32,
    pub play_intro_video: bool,
    pub on_launch_action: OnLaunchAction,
    pub language: String,
    pub custom_cover_path: Option<String>,
    pub diag_dred: bool,
    pub diag_byte_views_off: bool,
    pub diag_shader_replace_off: bool,
    pub warn_no_controller: bool,
    pub controller_visual_profile: String,
    pub sidebar_collapsed: bool,
    pub room_mode_enabled: bool,
    pub animations_enabled: bool,
    pub custom_larp_env: BTreeMap<String, String>,
    pub migration_banner_dismissed: bool,
    pub mod_shader_turbo_cache: bool,
    pub mod_shader_preload_threads: String,
    pub mod_shader_kept_mips_mb: u32,
    pub mod_shader_preload_all_pso: bool,
    pub mod_shader_isolate_cache_by_version: bool,
    pub mod_fps_boost: bool,
    pub mod_fps_boost_fg: bool,
    pub mod_fps_boost_lock_30: bool,
    pub mod_quality_fps_boost: bool,
    pub mod_quality_fps_tier: String,
    pub mod_quality_fps_fg: String,
    pub mod_quality_fps_mfg_unlocker: bool,
    pub apply_game_taskbar_icon: bool,
    pub auto_check_updates: bool,
    #[serde(default = "default_true")]
    pub auto_update_launcher: bool,
    #[serde(default = "default_true")]
    pub discord_rpc_enabled: bool,
    #[serde(default)]
    pub discord_app_id: String,
    #[serde(default = "default_true")]
    pub larp_trainer_enabled: bool,
    #[serde(default)]
    pub larp_hdr_enabled: bool,
    #[serde(default)]
    pub larp_edition: String,
    #[serde(default = "default_true")]
    pub amd_compiler_guard: bool,
    #[serde(default)]
    pub amd_antilag2: bool,
    #[serde(default = "default_true")]
    pub amd_pipeline_hold_drawn: bool,
    #[serde(default = "default_amd_fg_backend")]
    pub amd_fg_backend: String,
    #[serde(default = "default_runtime_engine")]
    pub runtime_engine: String,
    #[serde(default)]
    pub doomsday_nvidia_dir: String,
    #[serde(default)]
    pub doomsday_amd_dir: String,
    #[serde(default)]
    pub nexus_booster_enabled: bool,
    #[serde(default)]
    pub doomsday_audio_fix: bool,
    #[serde(default)]
    pub doomsday_safe_queues: bool,
    #[serde(default = "default_doomsday_owned_addons")]
    pub doomsday_owned_addons: String,
    #[serde(default)]
    pub last_seen_launcher_version: String,
    #[serde(default)]
    pub initial_setup_completed: bool,
    #[serde(default)]
    pub dlss_preset: String,
    #[serde(default = "default_execution_mode")]
    pub execution_mode: String,
    #[serde(default = "default_memory_profile")]
    pub memory_profile: String,
    #[serde(default = "default_true")]
    pub adaptive_streaming_enabled: bool,
    #[serde(default = "default_nvme_cache_limit_gb")]
    pub nvme_cache_limit_gb: u32,
    #[serde(default)]
    pub auto_clamp_oversized_resolution: bool,
    #[serde(default)]
    pub experimental_wait_spin_us: u32,
    #[serde(default)]
    pub diag_card_times: bool,
    #[serde(default)]
    pub diag_d3d12_debug: bool,
    #[serde(default)]
    pub active_project_id: String,
    #[serde(default)]
    pub active_project_version: String,
    #[serde(default = "default_primary_monitor")]
    pub launcher_monitor_id: String,
    #[serde(default = "default_primary_monitor")]
    pub game_monitor_id: String,
    #[serde(default = "default_primary_monitor")]
    pub game_picture_monitor_id: String,
    #[serde(default)]
    pub start_in_game_picture: bool,
    #[serde(default = "default_true")]
    pub always_start_maximized: bool,
    #[serde(default)]
    pub dismissed_pager_log_signature: String,
}

fn default_true() -> bool {
    true
}

fn default_execution_mode() -> String {
    "nexus_optimized".to_string()
}

fn default_memory_profile() -> String {
    "balanced".to_string()
}

fn default_nvme_cache_limit_gb() -> u32 {
    25
}

fn default_primary_monitor() -> String {
    "primary".to_string()
}

fn default_amd_fg_backend() -> String {
    "fsr".to_string()
}

fn default_runtime_engine() -> String {
    "larp".to_string()
}

fn default_doomsday_owned_addons() -> String {
    "all".to_string()
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            larp_dir: String::new(),
            game_dir: String::new(),
            active_profile_id: "series-s-padrao".to_string(),
            persistent_data_dir: None,
            persistent_cache_dir: None,
            persistent_pipeline_cache_dir: None,
            backups_dir: None,
            auto_backup_on_launch: true,
            backup_after_exit: true,
            backup_before_update: true,
            backup_on_change: true,
            backup_check_interval_sec: 60,
            backup_retention_count: 20,
            play_intro_video: false,
            on_launch_action: OnLaunchAction::Minimize,
            language: "pt-BR".to_string(),
            custom_cover_path: None,
            diag_dred: false,
            diag_byte_views_off: false,
            diag_shader_replace_off: false,
            warn_no_controller: true,
            controller_visual_profile: "8bitdo-ultimate-24g-purple".to_string(),
            sidebar_collapsed: false,
            room_mode_enabled: false,
            animations_enabled: true,
            custom_larp_env: BTreeMap::new(),
            migration_banner_dismissed: false,
            mod_shader_turbo_cache: false,
            mod_shader_preload_threads: "max".to_string(),
            mod_shader_kept_mips_mb: 4096,
            mod_shader_preload_all_pso: false,
            mod_shader_isolate_cache_by_version: false,
            mod_fps_boost: false,
            mod_fps_boost_fg: true,
            mod_fps_boost_lock_30: false,
            mod_quality_fps_boost: false,
            mod_quality_fps_tier: "quality".to_string(),
            mod_quality_fps_fg: "2x".to_string(),
            mod_quality_fps_mfg_unlocker: false,
            apply_game_taskbar_icon: true,
            auto_check_updates: true,
            auto_update_launcher: true,
            discord_rpc_enabled: true,
            discord_app_id: String::new(),
            larp_trainer_enabled: true,
            larp_hdr_enabled: false,
            larp_edition: String::new(),
            amd_compiler_guard: true,
            amd_antilag2: false,
            amd_pipeline_hold_drawn: true,
            amd_fg_backend: "fsr".to_string(),
            runtime_engine: "larp".to_string(),
            doomsday_nvidia_dir: String::new(),
            doomsday_amd_dir: String::new(),
            nexus_booster_enabled: false,
            doomsday_audio_fix: false,
            doomsday_safe_queues: false,
            doomsday_owned_addons: "all".to_string(),
            last_seen_launcher_version: String::new(),
            initial_setup_completed: false,
            dlss_preset: String::new(),
            execution_mode: default_execution_mode(),
            memory_profile: default_memory_profile(),
            adaptive_streaming_enabled: true,
            nvme_cache_limit_gb: default_nvme_cache_limit_gb(),
            auto_clamp_oversized_resolution: false,
            experimental_wait_spin_us: 0,
            diag_card_times: false,
            diag_d3d12_debug: false,
            active_project_id: String::new(),
            active_project_version: String::new(),
            launcher_monitor_id: default_primary_monitor(),
            game_monitor_id: default_primary_monitor(),
            game_picture_monitor_id: default_primary_monitor(),
            start_in_game_picture: false,
            always_start_maximized: true,
            dismissed_pager_log_signature: String::new(),
        }
    }
}

#[cfg(windows)]
pub fn write_registry_workspace_root(root: &std::path::Path) {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_WRITE,
        REG_OPTION_NON_VOLATILE, REG_SZ,
    };

    let subkey = HSTRING::from("Software\\NexusLARPLauncher");
    let value_name = HSTRING::from("WorkspaceRoot");
    let mut hkey = HKEY::default();
    let create_res = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            &subkey,
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
    };
    if create_res != ERROR_SUCCESS {
        return;
    }

    let wide: Vec<u16> = root
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let bytes = unsafe {
        std::slice::from_raw_parts(
            wide.as_ptr() as *const u8,
            wide.len() * std::mem::size_of::<u16>(),
        )
    };
    unsafe {
        let _ = RegSetValueExW(hkey, &value_name, 0, REG_SZ, Some(bytes));
        let _ = RegCloseKey(hkey);
    }
}

#[cfg(not(windows))]
pub fn write_registry_workspace_root(_root: &std::path::Path) {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationHistoryEntry {
    pub id: String,
    pub timestamp: String,
    pub kind: String, // "backup" | "restore" | "cache" | "migration" | "update" | "profile" | "launch" | "config"
    pub title: String,
    pub details: String,
    pub success: bool,
}

pub fn legacy_app_data_dir() -> PathBuf {
    dirs::config_dir()
        .or_else(dirs::data_local_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("NexusLarpLauncher")
}

pub fn nexus_workspace_root_from_env() -> Option<PathBuf> {
    std::env::var_os("NEXUS_LARP_ROOT")
        .map(|v| v.to_string_lossy().trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

pub fn app_data_dir() -> PathBuf {
    if let Some(custom) = std::env::var_os("NEXUS_LAUNCHER_DATA_DIR") {
        let s = custom.to_string_lossy().trim().to_string();
        if !s.is_empty() {
            return PathBuf::from(s);
        }
    }
    if let Some(root) = nexus_workspace_root_from_env() {
        return root.join("launcher");
    }
    dirs::data_local_dir()
        .or_else(dirs::config_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("NexusLARPLauncher")
}

pub fn config_file_path() -> PathBuf {
    app_data_dir().join("config.json")
}

pub fn launcher_logs_dir() -> PathBuf {
    app_data_dir().join("logs")
}

pub fn launcher_log_file() -> PathBuf {
    launcher_logs_dir().join("launcher.log")
}

pub fn profiles_file_path() -> PathBuf {
    app_data_dir().join("profiles.json")
}

pub fn operations_history_path() -> PathBuf {
    app_data_dir().join("operations.json")
}

pub fn migration_rollback_file_path() -> PathBuf {
    app_data_dir().join("migration-rollback.json")
}

pub fn fps_boost_snapshot_path() -> PathBuf {
    app_data_dir().join("fps-boost-snapshot.json")
}

pub fn quality_fps_boost_snapshot_path() -> PathBuf {
    app_data_dir().join("quality-fps-boost-snapshot.json")
}

pub fn game_icon_file_path() -> PathBuf {
    app_data_dir().join("game-icon.ico")
}

fn migrate_legacy_app_data_if_needed() {
    let new_dir = app_data_dir();
    let new_cfg = new_dir.join("config.json");
    if new_cfg.is_file() {
        return;
    }
    let old_dir = legacy_app_data_dir();
    let old_cfg = old_dir.join("config.json");
    if !old_cfg.is_file() || old_dir == new_dir {
        return;
    }

    if fs::create_dir_all(&new_dir).is_err() {
        return;
    }
    for fname in [
        "config.json",
        "profiles.json",
        "operations.json",
        "migration-rollback.json",
        "fps-boost-snapshot.json",
        "quality-fps-boost-snapshot.json",
        "game-icon.ico",
    ] {
        let src = old_dir.join(fname);
        let dst = new_dir.join(fname);
        if src.is_file() && !dst.exists() {
            let _ = fs::copy(&src, &dst);
        }
    }
    let old_logs = old_dir.join("logs");
    let new_logs = new_dir.join("logs");
    if old_logs.is_dir() && !new_logs.exists() {
        let _ = copy_dir_recursive(&old_logs, &new_logs);
    }
    append_launcher_log(
        "INFO",
        &format!(
            "Preferências migradas com segurança de {} para {}",
            old_dir.display(),
            new_dir.display()
        ),
    );
}

pub fn effective_larp_edition(cfg: &LauncherConfig, host_gpu_vendor: &str) -> &'static str {
    let ed = cfg.larp_edition.trim();
    if ed.eq_ignore_ascii_case("amd") || ed.eq_ignore_ascii_case("amd-fork") {
        "amd"
    } else if ed.eq_ignore_ascii_case("nvidia") {
        "nvidia"
    } else if host_gpu_vendor.eq_ignore_ascii_case("AMD") {
        "amd"
    } else {
        "nvidia"
    }
}

/// Retorna o canal selecionado na interface (`nvidia`, `amd` Oficial ou `amd-fork` iceboerg00).
pub fn effective_updates_channel(cfg: &LauncherConfig, host_gpu_vendor: &str) -> &'static str {
    let ed = cfg.larp_edition.trim();
    if ed.eq_ignore_ascii_case("amd-fork") {
        "amd-fork"
    } else if ed.eq_ignore_ascii_case("amd") {
        "amd"
    } else if ed.eq_ignore_ascii_case("nvidia") {
        "nvidia"
    } else if host_gpu_vendor.eq_ignore_ascii_case("AMD") {
        "amd"
    } else {
        "nvidia"
    }
}

pub fn effective_runtime_engine(_cfg: &LauncherConfig) -> &'static str {
    "larp"
}

pub fn active_runtime_dir(cfg: &LauncherConfig, _host_gpu_vendor: &str) -> String {
    cfg.larp_dir.trim().to_string()
}

pub fn recover_game_dir_from_larp_dir(cfg: &mut LauncherConfig) -> bool {
    if !cfg.game_dir.trim().is_empty() {
        return false;
    }
    for candidate_dir in [
        cfg.larp_dir.trim(),
        cfg.doomsday_nvidia_dir.trim(),
        cfg.doomsday_amd_dir.trim(),
    ] {
        if candidate_dir.is_empty() {
            continue;
        }
        let game_dir_txt = std::path::Path::new(candidate_dir).join("game-dir.txt");
        if let Ok(raw) = fs::read_to_string(&game_dir_txt) {
            let candidate = raw.lines().next().unwrap_or("").trim().to_string();
            if !candidate.is_empty() && std::path::Path::new(&candidate).is_dir() {
                cfg.game_dir = candidate;
                return true;
            }
        }
    }
    false
}

pub fn load_config() -> LauncherConfig {
    let portable_override = std::env::var_os("NEXUS_LAUNCHER_DATA_DIR")
        .map(|v| !v.to_string_lossy().trim().is_empty())
        .unwrap_or(false)
        || nexus_workspace_root_from_env().is_some();
    if !portable_override {
        migrate_legacy_app_data_if_needed();
    }
    let path = config_file_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut cfg) = serde_json::from_str::<LauncherConfig>(&raw) {
            let mut dirty = false;
            if cfg.active_profile_id.ends_with("-sala") {
                cfg.active_profile_id = "series-s-padrao".to_string();
                dirty = true;
            }
            if recover_game_dir_from_larp_dir(&mut cfg) {
                dirty = true;
            }
            if !cfg.initial_setup_completed
                && !cfg.larp_dir.trim().is_empty()
                && (!cfg.game_dir.trim().is_empty()
                    || PathBuf::from(cfg.larp_dir.trim())
                        .join("bin")
                        .join("larp.exe")
                        .is_file())
            {
                cfg.initial_setup_completed = true;
                dirty = true;
            }
            if dirty {
                let _ = save_config(&cfg);
            }
            return cfg;
        }
    }
    let mut cfg = LauncherConfig::default();
    if let Some(root) = nexus_workspace_root_from_env() {
        cfg.larp_dir = root.join("larp").to_string_lossy().to_string();
        cfg.doomsday_nvidia_dir = root.join("doomsday-nvidia").to_string_lossy().to_string();
        cfg.doomsday_amd_dir = root.join("doomsday-amd").to_string_lossy().to_string();
        cfg.persistent_data_dir = Some(root.join("data").to_string_lossy().to_string());
        cfg.persistent_cache_dir = Some(root.join("cache").to_string_lossy().to_string());
        cfg.backups_dir = Some(root.join("backups").to_string_lossy().to_string());
    }
    recover_game_dir_from_larp_dir(&mut cfg);
    let _ = save_config(&cfg);
    cfg
}

pub fn save_config(cfg: &LauncherConfig) -> AppResult<()> {
    let json = serde_json::to_string_pretty(cfg)?;
    atomic_write_str(&config_file_path(), &json)
}

pub fn append_launcher_log(level: &str, message: &str) {
    let dir = launcher_logs_dir();
    let _ = fs::create_dir_all(&dir);
    let path = launcher_log_file();
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let ts = Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(f, "[{ts}] [{level}] {message}");
    }
}

pub fn read_launcher_log(max_lines: usize) -> Vec<String> {
    let path = launcher_log_file();
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let lines: Vec<String> = raw.lines().map(|l| l.to_string()).collect();
    if lines.len() <= max_lines {
        lines
    } else {
        lines[lines.len() - max_lines..].to_vec()
    }
}

pub fn list_operation_history() -> Vec<OperationHistoryEntry> {
    let path = operations_history_path();
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<OperationHistoryEntry>>(&raw).unwrap_or_default()
}

pub fn append_operation_history(kind: &str, title: &str, details: &str, success: bool) {
    let mut entries = list_operation_history();
    let entry = OperationHistoryEntry {
        id: format!("op-{}", Local::now().format("%Y%m%d%H%M%S%3f")),
        timestamp: Local::now().to_rfc3339(),
        kind: kind.to_string(),
        title: title.to_string(),
        details: details.to_string(),
        success,
    };
    entries.insert(0, entry);
    if entries.len() > 100 {
        entries.truncate(100);
    }
    if let Ok(json) = serde_json::to_string_pretty(&entries) {
        let _ = atomic_write_str(&operations_history_path(), &json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn app_data_dir_and_config_respect_nexus_root_env() {
        let _guard = ENV_LOCK.lock().unwrap();
        let tmp = std::env::temp_dir().join(format!(
            "nexus_cfg_root_test_{}",
            Local::now().timestamp_nanos_opt().unwrap_or(1)
        ));
        let root = tmp.join("Nexus-LARP");
        fs::create_dir_all(&root).unwrap();

        let prev_root = std::env::var_os("NEXUS_LARP_ROOT");
        let prev_data = std::env::var_os("NEXUS_LAUNCHER_DATA_DIR");
        std::env::set_var("NEXUS_LARP_ROOT", &root);
        std::env::remove_var("NEXUS_LAUNCHER_DATA_DIR");

        assert_eq!(app_data_dir(), root.join("launcher"));
        let cfg = load_config();
        assert_eq!(cfg.larp_dir, root.join("larp").to_string_lossy());
        assert_eq!(
            cfg.persistent_data_dir.as_deref(),
            Some(root.join("data").to_string_lossy().as_ref())
        );
        assert!(root.join("launcher").join("config.json").is_file());

        // Verify game_dir recovery from <larp_dir>\game-dir.txt when game_dir is empty.
        let fake_game = tmp.join("GTA6Game");
        fs::create_dir_all(root.join("larp")).unwrap();
        fs::create_dir_all(&fake_game).unwrap();
        fs::write(
            root.join("larp").join("game-dir.txt"),
            format!("{}\r\n", fake_game.to_string_lossy()),
        )
        .unwrap();
        let recovered = load_config();
        assert_eq!(recovered.game_dir, fake_game.to_string_lossy());
        assert!(recovered.initial_setup_completed);

        // Existing config without `initial_setup_completed` field auto-migrates to true once configured.
        let legacy_cfg_json = format!(
            r#"{{ "larp_dir": "{}", "game_dir": "{}" }}"#,
            root.join("larp").to_string_lossy().replace('\\', "\\\\"),
            fake_game.to_string_lossy().replace('\\', "\\\\"),
        );
        fs::write(root.join("launcher").join("config.json"), legacy_cfg_json).unwrap();
        let migrated = load_config();
        assert!(migrated.initial_setup_completed);

        match prev_root {
            Some(v) => std::env::set_var("NEXUS_LARP_ROOT", v),
            None => std::env::remove_var("NEXUS_LARP_ROOT"),
        }
        match prev_data {
            Some(v) => std::env::set_var("NEXUS_LAUNCHER_DATA_DIR", v),
            None => std::env::remove_var("NEXUS_LAUNCHER_DATA_DIR"),
        }
        let _ = fs::remove_dir_all(&tmp);
    }
}
