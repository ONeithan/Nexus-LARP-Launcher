#[cfg(windows)]
mod game_spawn;
mod sessions;
pub use sessions::archive_saved_logs;
pub mod adaptive_streaming;
pub mod atomic;
pub mod asset_diagnostics;
pub mod cache;
pub mod commands;
pub mod config;
pub mod controller;
pub mod diagnostics;
pub mod discord_rpc;
pub mod effective_settings;
pub mod error;
pub mod graphics_schema;
pub mod hardware;
pub mod ini;
pub mod larp_install;
pub mod launcher_updater;
pub mod mods;
pub mod process;
mod preview_telemetry;
pub mod profiles;
pub mod project_manager;
pub mod saves;
pub mod storage_migration;
pub mod updater;
pub mod vodka;

use tauri::Manager;

#[cfg(windows)]
fn apply_native_taskbar_icon(win: &tauri::WebviewWindow) {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::Shell::ExtractIconExW;
    use windows::Win32::UI::WindowsAndMessaging::{
        SendMessageW, SetClassLongPtrW, GCLP_HICON, GCLP_HICONSM, HICON, WM_SETICON,
    };

    let Ok(raw_hwnd) = win.hwnd() else { return };
    let hwnd = HWND(raw_hwnd.0);
    let Ok(exe_path) = std::env::current_exe() else { return };
    let wide: Vec<u16> = format!("{}\0", exe_path.display()).encode_utf16().collect();
    let mut large = HICON::default();
    let mut small = HICON::default();
    unsafe {
        let count = ExtractIconExW(PCWSTR(wide.as_ptr()), 0, Some(&mut large), Some(&mut small), 1);
        if count > 0 {
            if !large.is_invalid() {
                SendMessageW(hwnd, WM_SETICON, WPARAM(1), LPARAM(large.0 as isize));
                SetClassLongPtrW(hwnd, GCLP_HICON, large.0 as isize);
            }
            if !small.is_invalid() {
                SendMessageW(hwnd, WM_SETICON, WPARAM(0), LPARAM(small.0 as isize));
                SetClassLongPtrW(hwnd, GCLP_HICONSM, small.0 as isize);
            }
        }
    }
}

fn isolated_webview2_folder_name() -> String {
    use sha2::{Digest, Sha256};

    let key = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_string_lossy().to_ascii_lowercase()))
        .unwrap_or_else(|| "default".to_string());
    let hash = Sha256::digest(key.as_bytes());
    let short = hex::encode(&hash[..4]);
    format!("WebView2-{short}")
}

#[cfg(windows)]
pub fn position_launcher_window_on_monitor(
    win: &tauri::WebviewWindow,
    saved_monitor_id: &str,
    fullscreen: bool,
    maximize: bool,
) -> (bool, String) {
    let monitors = hardware::list_monitors();
    let (target_opt, fell_back) = hardware::resolve_target_monitor(saved_monitor_id, &monitors);
    let label = target_opt
        .as_ref()
        .map(|m| m.friendly_name.clone())
        .unwrap_or_else(|| "Monitor Padrão".to_string());

    if let Some(mon) = target_opt {
        if let Err(e) = win.set_fullscreen(false) {
            config::append_launcher_log("WARN", &format!("Falha ao resetar fullscreen: {e}"));
        }
        let _ = win.unmaximize();
        let _ = win.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
            x: mon.work_x + 40,
            y: mon.work_y + 40,
        }));
    }

    if fullscreen {
        let _ = win.set_fullscreen(true);
    } else if maximize {
        let _ = win.maximize();
    }

    if fell_back {
        config::append_launcher_log(
            "WARN",
            &format!(
                "Monitor salvo '{}' indisponível; launcher movido automaticamente para o monitor padrão '{}'.",
                saved_monitor_id, label
            ),
        );
    }
    (fell_back, label)
}

#[cfg(not(windows))]
pub fn position_launcher_window_on_monitor(
    win: &tauri::WebviewWindow,
    _saved_monitor_id: &str,
    fullscreen: bool,
    maximize: bool,
) -> (bool, String) {
    if fullscreen {
        let _ = win.set_fullscreen(true);
    } else if maximize {
        let _ = win.maximize();
    }
    (false, "Default".to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_none() {
        let wv_dir = config::app_data_dir().join(isolated_webview2_folder_name());
        let _ = std::fs::create_dir_all(&wv_dir);
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", wv_dir);
    }

    config::append_launcher_log("INFO", "Nexus LARP Launcher v1.0.13 iniciado.");
    let app_state = commands::init_app_state();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            if let Some(win) = app.get_webview_window("main") {
                if let Ok(icon) =
                    tauri::image::Image::from_bytes(include_bytes!("../icons/128x128@2x.png"))
                {
                    let _ = win.set_icon(icon);
                }
                #[cfg(windows)]
                apply_native_taskbar_icon(&win);

                let st = app.state::<commands::AppState>();
                let cfg_snap = st.config.lock().unwrap().clone();
                let target_mon = if cfg_snap.start_in_game_picture {
                    cfg_snap.game_picture_monitor_id.as_str()
                } else {
                    cfg_snap.launcher_monitor_id.as_str()
                };
                position_launcher_window_on_monitor(
                    &win,
                    target_mon,
                    cfg_snap.start_in_game_picture,
                    cfg_snap.always_start_maximized,
                );
            }
            process::start_game_icon_watcher(app.handle().clone());

            let handle_rpc = app.handle().clone();
            std::thread::spawn(move || loop {
                {
                    let st = handle_rpc.state::<commands::AppState>();
                    let cfg = st.config.lock().unwrap().clone();
                    commands::sync_discord_rpc_snapshot(&cfg, &st.process, &st.discord_rpc);
                }
                std::thread::sleep(std::time::Duration::from_secs(4));
            });

            Ok(())
        })
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            commands::get_app_state,
            commands::save_launcher_config,
            commands::setup_nexus_workspace_cmd,
            commands::get_effective_settings_cmd,
            commands::get_launch_preview_cmd,
            commands::inspect_storage_migration_cmd,
            commands::execute_storage_migration_cmd,
            commands::rollback_storage_migration_cmd,
            sessions::list_game_sessions,
            sessions::export_game_session,
            commands::get_controllers_status_cmd,
            commands::poll_controller_live_cmd,
            commands::test_controller_vibration_cmd,
            commands::get_graphics_schema_cmd,
            commands::read_all_ini_settings,
            asset_diagnostics::inspect_game_assets,
            commands::optiscaler_settings,
            commands::install_optiscaler,
            commands::save_graphics_settings,
            commands::reset_all_graphics_defaults,
            commands::save_controls_settings,
            commands::list_profiles_cmd,
            commands::save_profile_cmd,
            commands::delete_profile_cmd,
            commands::reset_builtin_profile_cmd,
            commands::activate_profile_cmd,
            commands::export_profile_cmd,
            commands::import_profile_cmd,
            commands::scan_saves_cmd,
            commands::list_save_backups_cmd,
            commands::create_save_backup_cmd,
            commands::restore_save_backup_cmd,
            commands::prioritize_manual_slot_cmd,
            commands::import_external_save_cmd,
            commands::export_saves_zip_cmd,
            commands::check_saves_fingerprint_cmd,
            commands::configure_persistent_data_dir_cmd,
            commands::scan_caches_cmd,
            commands::clear_cache_category_cmd,
            commands::query_nv_heap_cmd,
            commands::set_nv_shader_heap_cmd,
            commands::fetch_releases_cmd,
            commands::switch_larp_edition_cmd,
            commands::download_prepare_update_cmd,
            commands::apply_prepared_update_cmd,
            commands::uninstall_larp_cmd,
            commands::list_rollbacks_cmd,
            commands::restore_rollback_cmd,
            commands::inspect_background_vram_cmd,
            commands::close_background_vram_apps_cmd,
            commands::analyze_logs_cmd,
            commands::export_technical_report_cmd,
            commands::run_official_zip_logs_cmd,
            commands::read_launcher_log_cmd,
            commands::read_raw_log_tail_cmd,
            commands::list_operation_history_cmd,
            commands::reset_launcher_ui_preferences_cmd,
            commands::set_shader_turbo_mod_cmd,
            commands::set_fps_boost_mod_cmd,
            commands::set_quality_fps_boost_mod_cmd,
            commands::export_shader_cache_pack_cmd,
            commands::import_shader_cache_pack_cmd,
            commands::launch_game_cmd,
            commands::dry_run_larp_cmd,
            commands::get_running_status_cmd,
            commands::terminate_running_game_cmd,
            commands::open_folder_in_explorer,
            commands::sync_shader_cache_duality_cmd,
            commands::get_discord_rpc_status_cmd,
            commands::set_discord_rpc_enabled_cmd,
            commands::save_discord_rpc_config_cmd,
            commands::check_launcher_update_cmd,
            commands::apply_launcher_update_cmd,
            commands::switch_runtime_engine_cmd,
            commands::set_nexus_booster_cmd,
            commands::import_doomsday_package_cmd,
            commands::compile_doomsday_pipelines_cmd,
            commands::mark_whats_new_seen_cmd,
            commands::get_adaptive_streaming_plan_cmd,
            commands::apply_recommended_streaming_fix_cmd,
            commands::list_managed_projects_cmd,
            commands::discover_project_from_source_cmd,
            commands::add_or_update_managed_project_cmd,
            commands::remove_managed_project_cmd,
            commands::fetch_project_releases_cmd,
            commands::install_project_release_cmd,
            commands::repair_vodka_dependencies_cmd,
            commands::activate_project_version_cmd,
            commands::launch_independent_project_cmd,
            commands::uninstall_project_version_cmd,
            commands::export_adapter_manifest_cmd,
            commands::import_adapter_manifest_cmd,
            commands::list_monitors_cmd,
            commands::apply_window_monitor_cmd,
            commands::dismiss_pager_banner_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("Erro ao executar Nexus LARP Launcher");
}
