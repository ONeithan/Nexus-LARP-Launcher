use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::Serialize;
use sysinfo::System;
use tauri::{Emitter, Manager};

use crate::config::{
    append_launcher_log, append_operation_history, game_icon_file_path, LauncherConfig,
    OnLaunchAction,
};
use crate::effective_settings::{build_launch_preview, LaunchPreview};
use crate::error::{AppError, AppResult};
use crate::larp_install::{read_title_id_from_game_dir, validate_larp_dir, write_game_dir_txt};
use crate::saves::{create_save_backup_at, prune_old_backups, resolve_backups_root};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
const GAME_ICON_ICO: &[u8] = include_bytes!("../icons/game-icon.ico");

#[cfg(windows)]
static GAME_HICONS: OnceLock<(isize, isize)> = OnceLock::new();

#[cfg(windows)]
static LOGGED_GAME_ICON_WINDOWS: OnceLock<Mutex<HashSet<(isize, u32)>>> = OnceLock::new();

#[cfg(windows)]
static POSITIONED_GAME_WINDOWS: OnceLock<Mutex<HashSet<(isize, u32)>>> = OnceLock::new();

#[cfg(windows)]
pub fn route_game_window_to_monitor_and_focus(pid: u32, saved_monitor_id: &str) -> bool {
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetForegroundWindow, GetWindow, GetWindowThreadProcessId,
        IsWindowVisible, SetForegroundWindow, SetWindowPos, GW_OWNER, SWP_FRAMECHANGED,
        SWP_NOZORDER, SWP_SHOWWINDOW,
    };

    struct FindPayload {
        target_pid: u32,
        found: Option<(HWND, u32)>,
    }

    unsafe extern "system" fn find_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let p = &mut *(lparam.0 as *mut FindPayload);
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        if GetWindow(hwnd, GW_OWNER).map(|o| !o.0.is_null()).unwrap_or(false) {
            return BOOL(1);
        }
        let mut wpid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut wpid));
        let mut matched = wpid == p.target_pid;
        if !matched {
            let mut buf = [0u16; 128];
            let len = GetClassNameW(hwnd, &mut buf);
            if len > 0 && String::from_utf16_lossy(&buf[..len as usize]).eq_ignore_ascii_case("larp") {
                matched = true;
            }
        }
        if matched {
            p.found = Some((hwnd, wpid));
            return BOOL(0);
        }
        BOOL(1)
    }

    let mut payload = FindPayload {
        target_pid: pid,
        found: None,
    };
    unsafe {
        let _ = EnumWindows(Some(find_cb), LPARAM(&mut payload as *mut _ as isize));
    }
    let Some((hwnd, found_pid)) = payload.found else {
        return false;
    };

    let set = POSITIONED_GAME_WINDOWS.get_or_init(|| Mutex::new(HashSet::new()));
    let key = (hwnd.0 as isize, found_pid);
    {
        let mut guard = set.lock().unwrap();
        if !guard.insert(key) {
            return true;
        }
    }

    let monitors = crate::hardware::list_monitors();
    let (target_mon, fell_back) = crate::hardware::resolve_target_monitor(saved_monitor_id, &monitors);
    let custom_non_primary = !saved_monitor_id.trim().is_empty()
        && !saved_monitor_id.trim().eq_ignore_ascii_case("primary");

    if let Some(mon) = target_mon {
        if custom_non_primary || fell_back {
            unsafe {
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    mon.x,
                    mon.y,
                    mon.width,
                    mon.height,
                    SWP_NOZORDER | SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                );
            }
            append_launcher_log(
                "INFO",
                &format!(
                    "Janela do jogo posicionada no monitor {} ({}x{} em {},{}){}.",
                    mon.friendly_name,
                    mon.width,
                    mon.height,
                    mon.x,
                    mon.y,
                    if fell_back {
                        " [fallback automático para monitor padrão]"
                    } else {
                        ""
                    }
                ),
            );
        }
    }

    // Entrega foco inicial ao jogo apenas na abertura para manter should_hide_pad_cursor ativo
    unsafe {
        if GetForegroundWindow() != hwnd {
            let _ = SetForegroundWindow(hwnd);
        }
    }
    true
}

#[cfg(windows)]
fn ensure_game_icon_file() -> std::path::PathBuf {
    let primary = game_icon_file_path();
    if let Some(parent) = primary.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let needs_write = fs::metadata(&primary)
        .map(|m| m.len() != GAME_ICON_ICO.len() as u64)
        .unwrap_or(true);
    if needs_write {
        let _ = crate::atomic::atomic_write(&primary, GAME_ICON_ICO);
    }
    if fs::metadata(&primary)
        .map(|m| m.len() == GAME_ICON_ICO.len() as u64)
        .unwrap_or(false)
    {
        return primary;
    }

    let fallback = std::env::temp_dir().join("nexus-larp-game-icon.ico");
    let _ = crate::atomic::atomic_write(&fallback, GAME_ICON_ICO);
    fallback
}

#[cfg(windows)]
fn load_or_get_game_hicons() -> Option<(isize, isize, std::path::PathBuf)> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, LoadImageW, IMAGE_ICON, LR_LOADFROMFILE, LR_SHARED, SM_CXICON,
        SM_CXSMICON, SM_CYICON, SM_CYSMICON,
    };

    let ico_path = ensure_game_icon_file();
    if let Some(&pair) = GAME_HICONS.get() {
        return Some((pair.0, pair.1, ico_path));
    }

    let wide: Vec<u16> = format!("{}\0", ico_path.display()).encode_utf16().collect();
    unsafe {
        let cx_big = GetSystemMetrics(SM_CXICON).max(32);
        let cy_big = GetSystemMetrics(SM_CYICON).max(32);
        let cx_sm = GetSystemMetrics(SM_CXSMICON).max(16);
        let cy_sm = GetSystemMetrics(SM_CYSMICON).max(16);
        let big = LoadImageW(
            None,
            PCWSTR(wide.as_ptr()),
            IMAGE_ICON,
            cx_big,
            cy_big,
            LR_LOADFROMFILE | LR_SHARED,
        )
        .ok()?;
        let small = LoadImageW(
            None,
            PCWSTR(wide.as_ptr()),
            IMAGE_ICON,
            cx_sm,
            cy_sm,
            LR_LOADFROMFILE | LR_SHARED,
        )
        .ok()?;
        if big.0.is_null() || small.0.is_null() {
            return None;
        }
        let pair = (big.0 as isize, small.0 as isize);
        let _ = GAME_HICONS.set(pair);
        Some((pair.0, pair.1, ico_path))
    }
}

#[cfg(windows)]
fn apply_shell_window_icon_properties(
    hwnd: windows::Win32::Foundation::HWND,
    ico_path: &Path,
) -> bool {
    use windows::core::{GUID, PROPVARIANT};
    use windows::Win32::UI::Shell::PropertiesSystem::{
        IPropertyStore, SHGetPropertyStoreForWindow, PROPERTYKEY,
    };

    // PKEY_AppUserModel_RelaunchIconResource = {9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3}, 3
    // PKEY_AppUserModel_RelaunchDisplayNameResource = {9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3}, 4
    // PKEY_AppUserModel_ID = {9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3}, 5
    const FMTID_APP_USER_MODEL: GUID = GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3);
    const PKEY_RELAUNCH_ICON: PROPERTYKEY = PROPERTYKEY {
        fmtid: FMTID_APP_USER_MODEL,
        pid: 3,
    };
    const PKEY_RELAUNCH_NAME: PROPERTYKEY = PROPERTYKEY {
        fmtid: FMTID_APP_USER_MODEL,
        pid: 4,
    };
    const PKEY_AUMID: PROPERTYKEY = PROPERTYKEY {
        fmtid: FMTID_APP_USER_MODEL,
        pid: 5,
    };

    unsafe fn set_str_prop(
        store: &IPropertyStore,
        key: &PROPERTYKEY,
        val: &str,
    ) -> windows::core::Result<()> {
        let pv = PROPVARIANT::from(val);
        store.SetValue(key, &pv)
    }

    unsafe {
        let Ok(store) = SHGetPropertyStoreForWindow::<_, IPropertyStore>(hwnd) else {
            return false;
        };
        let icon_spec = format!("{},0", ico_path.display());
        let ok_id = set_str_prop(&store, &PKEY_AUMID, "NexusLARPLauncher.GameSession")
            .is_ok();
        let ok_icon = set_str_prop(&store, &PKEY_RELAUNCH_ICON, &icon_spec).is_ok();
        let ok_name = set_str_prop(&store, &PKEY_RELAUNCH_NAME, "Grand Theft Auto VI (LARP)")
            .is_ok();
        let ok_commit = store.Commit().is_ok();
        ok_id && ok_icon && ok_name && ok_commit
    }
}

#[cfg(windows)]
struct IconEnumPayload {
    pids: Vec<u32>,
    big: isize,
    small: isize,
    ico_path: std::path::PathBuf,
    applied: Vec<(isize, u32, bool)>,
}

#[cfg(windows)]
unsafe extern "system" fn enum_game_window_proc(
    hwnd: windows::Win32::Foundation::HWND,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::BOOL {
    use windows::Win32::Foundation::{BOOL, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetWindow, GetWindowThreadProcessId, IsWindowVisible, SendMessageTimeoutW,
        SetWindowPos, GW_OWNER, SMTO_ABORTIFHUNG, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE, SWP_NOZORDER, WM_GETICON, WM_SETICON,
    };

    let payload = &mut *(lparam.0 as *mut IconEnumPayload);
    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }
    if GetWindow(hwnd, GW_OWNER).map(|o| !o.0.is_null()).unwrap_or(false) {
        return BOOL(1);
    }

    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    let mut matched = payload.pids.contains(&pid);
    if !matched {
        let mut class_buf = [0u16; 128];
        let len = GetClassNameW(hwnd, &mut class_buf);
        if len > 0 {
            let cls = String::from_utf16_lossy(&class_buf[..len as usize]);
            if cls.eq_ignore_ascii_case("larp") {
                matched = true;
            }
        }
    }
    if !matched {
        return BOOL(1);
    }

    let mut cur_big: usize = 0;
    let got = SendMessageTimeoutW(
        hwnd,
        WM_GETICON,
        WPARAM(1),
        LPARAM(0),
        SMTO_ABORTIFHUNG,
        250,
        Some(&mut cur_big),
    );
    if got.0 != 0 && cur_big == payload.big as usize {
        return BOOL(1);
    }

    let _ = SendMessageTimeoutW(
        hwnd,
        WM_SETICON,
        WPARAM(1),
        LPARAM(payload.big),
        SMTO_ABORTIFHUNG,
        500,
        None,
    );
    let _ = SendMessageTimeoutW(
        hwnd,
        WM_SETICON,
        WPARAM(0),
        LPARAM(payload.small),
        SMTO_ABORTIFHUNG,
        500,
        None,
    );
    let _ = SendMessageTimeoutW(
        hwnd,
        WM_SETICON,
        WPARAM(2),
        LPARAM(payload.small),
        SMTO_ABORTIFHUNG,
        500,
        None,
    );
    let shell_ok = apply_shell_window_icon_properties(hwnd, &payload.ico_path);
    let _ = SetWindowPos(
        hwnd,
        None,
        0,
        0,
        0,
        0,
        SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
    );

    payload.applied.push((hwnd.0 as isize, pid, shell_ok));
    BOOL(1)
}

#[cfg(windows)]
pub fn apply_game_window_icon_to_running_game() -> usize {
    use windows::Win32::Foundation::LPARAM;
    use windows::Win32::UI::WindowsAndMessaging::EnumWindows;

    let Some((big, small, ico_path)) = load_or_get_game_hicons() else {
        return 0;
    };

    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let mut pids = Vec::new();
    for (pid, proc_) in sys.processes() {
        let name = proc_.name().to_string_lossy().to_ascii_lowercase();
        if name == "larp.exe" || name == "game_scarlett_master.exe" {
            pids.push(pid.as_u32());
        }
    }

    let mut payload = IconEnumPayload {
        pids,
        big,
        small,
        ico_path,
        applied: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(
            Some(enum_game_window_proc),
            LPARAM(&mut payload as *mut IconEnumPayload as isize),
        );
    }
    let count = payload.applied.len();
    if count > 0 {
        let logged = LOGGED_GAME_ICON_WINDOWS.get_or_init(|| Mutex::new(HashSet::new()));
        let mut guard = logged.lock().unwrap();
        for (raw_hwnd, pid, shell_ok) in payload.applied {
            if guard.insert((raw_hwnd, pid)) {
                append_launcher_log(
                    "INFO",
                    &format!(
                        "Ícone personalizado aplicado à janela do jogo (PID={pid}, HWND={raw_hwnd}, ShellPropertyStore={shell_ok})."
                    ),
                );
            }
        }
    }
    count
}

#[cfg(not(windows))]
pub fn apply_game_window_icon_to_running_game() -> usize {
    0
}

pub fn start_game_icon_watcher(app: tauri::AppHandle) {
    #[cfg(windows)]
    std::thread::spawn(move || loop {
        let enabled = app
            .try_state::<crate::commands::AppState>()
            .map(|st| st.config.lock().unwrap().apply_game_taskbar_icon)
            .unwrap_or(false);
        if enabled {
            let _ = apply_game_window_icon_to_running_game();
        }
        std::thread::sleep(Duration::from_millis(1500));
    });
    #[cfg(not(windows))]
    let _ = app;
}

#[derive(Debug, Clone, Serialize)]
pub struct RunningGameStatus {
    pub running: bool,
    pub pid: Option<u32>,
    pub elapsed_seconds: Option<u64>,
    pub launched_by_nexus: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct GameExitedEvent {
    pub exit_code: Option<i32>,
    pub duration_seconds: u64,
    pub log_path: String,
    pub post_exit_backup_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DryRunResult {
    pub success: bool,
    pub exit_code: Option<i32>,
    pub output: String,
}

pub struct ProcessManager {
    pub child: Option<Child>,
    pub started_at: Option<Instant>,
}

impl Default for ProcessManager {
    fn default() -> Self {
        Self {
            child: None,
            started_at: None,
        }
    }
}

pub fn is_larp_game_process(proc_name: &str, cmd_args: &[String]) -> bool {
    let lower = proc_name.trim().to_ascii_lowercase();
    if lower == "game_scarlett_master.exe" {
        return true;
    }
    if lower != "larp.exe" && lower != "larp-amd.exe" && lower != "doomsday.exe" {
        return false;
    }

    // Ignore short-lived CLI helper invocations such as `larp.exe config`, `larp.exe nv-profile`, or `doomsday.exe pipelines`.
    let args: Vec<String> = cmd_args
        .iter()
        .skip(1)
        .map(|a| a.trim().to_ascii_lowercase())
        .filter(|a| !a.is_empty() && !a.contains('\\') && !a.contains('/'))
        .collect();

    const HELPER_SUBCOMMANDS: &[&str] = &[
        "config",
        "nv-profile",
        "zip-logs",
        "inspect",
        "census",
        "pipelines",
        "version",
        "--version",
        "-v",
        "help",
        "--help",
        "-h",
    ];

    if args.iter().any(|a| HELPER_SUBCOMMANDS.contains(&a.as_str())) {
        return false;
    }

    true
}

pub fn is_external_larp_running() -> Option<u32> {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    for (pid, proc_) in sys.processes() {
        let name = proc_.name().to_string_lossy().to_string();
        let cmd_args: Vec<String> = proc_
            .cmd()
            .iter()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        if is_larp_game_process(&name, &cmd_args) {
            return Some(pid.as_u32());
        }
    }
    None
}

pub fn get_running_status(mgr: &Arc<Mutex<ProcessManager>>) -> RunningGameStatus {
    let mut guard = mgr.lock().unwrap();
    if let Some(ref mut child) = guard.child {
        match child.try_wait() {
            Ok(None) => {
                return RunningGameStatus {
                    running: true,
                    pid: Some(child.id()),
                    elapsed_seconds: guard.started_at.map(|t| t.elapsed().as_secs()),
                    launched_by_nexus: true,
                };
            }
            _ => {
                guard.child = None;
                guard.started_at = None;
            }
        }
    }
    drop(guard);

    if let Some(ext_pid) = is_external_larp_running() {
        RunningGameStatus {
            running: true,
            pid: Some(ext_pid),
            elapsed_seconds: None,
            launched_by_nexus: false,
        }
    } else {
        RunningGameStatus {
            running: false,
            pid: None,
            elapsed_seconds: None,
            launched_by_nexus: false,
        }
    }
}

pub fn ensure_not_running(mgr: &Arc<Mutex<ProcessManager>>) -> AppResult<()> {
    if get_running_status(mgr).running {
        return Err(AppError::GameRunning);
    }
    Ok(())
}

fn prepare_larp_command(
    cfg: &LauncherConfig,
    execute: bool,
) -> AppResult<(Command, LaunchPreview)> {
    let host_vendor = crate::hardware::detect_gpu_vendor_fast();
    let runtime_dir_str = crate::config::active_runtime_dir(cfg, &host_vendor);
    let larp_dir = Path::new(runtime_dir_str.trim());
    let game_dir = Path::new(cfg.game_dir.trim());
    let (_larp_exe, runtime_kind) = crate::larp_install::resolve_runtime_exe(larp_dir)
        .ok_or_else(|| {
            AppError::InvalidPath(format!(
                "bin\\larp.exe ou bin\\doomsday.exe não encontrado em {}",
                larp_dir.display()
            ))
        })?;
    let game_exe = game_dir.join("game_scarlett_master.exe");

    if !game_exe.is_file() {
        return Err(AppError::InvalidPath(format!(
            "game_scarlett_master.exe não encontrado em {}",
            game_dir.display()
        )));
    }

    write_game_dir_txt(larp_dir, game_dir)?;
    if runtime_kind == "doomsday" {
        let g_clean = game_dir
            .to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        let _ = crate::atomic::atomic_write_str(
            &larp_dir.join("doomsday.toml"),
            &format!("game_dir = \"{g_clean}\"\n"),
        );
    }

    let preview = build_launch_preview(cfg, execute);
    let mut cmd = Command::new(&preview.larp_exe);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.current_dir(larp_dir);

    for (k, _) in std::env::vars() {
        if k.starts_with("LARP_") || k.starts_with("DOOMSDAY_") {
            cmd.env_remove(&k);
        }
    }
    for (k, v) in &preview.env_vars {
        cmd.env(k, v);
    }
    for a in &preview.args {
        cmd.arg(a);
    }

    Ok((cmd, preview))
}

pub fn run_doomsday_compile_pipelines(cfg: &LauncherConfig, full: bool) -> AppResult<String> {
    let host_vendor = crate::hardware::detect_gpu_vendor_fast();
    let runtime_dir_str = if !cfg.doomsday_amd_dir.trim().is_empty()
        && crate::config::effective_larp_edition(cfg, &host_vendor) == "amd"
    {
        cfg.doomsday_amd_dir.clone()
    } else if !cfg.doomsday_nvidia_dir.trim().is_empty() {
        cfg.doomsday_nvidia_dir.clone()
    } else {
        crate::config::active_runtime_dir(cfg, &host_vendor)
    };
    let root = Path::new(runtime_dir_str.trim());
    let exe = root.join("bin").join("doomsday.exe");
    if !exe.is_file() {
        return Err(AppError::InvalidPath(format!(
            "bin\\doomsday.exe não encontrado em {}",
            root.display()
        )));
    }
    let val = validate_larp_dir(
        &runtime_dir_str,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let mut cmd = Command::new(&exe);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.current_dir(root)
        .env("DOOMSDAY_DATA_DIR", &val.effective_data_dir)
        .env("DOOMSDAY_CACHE_DIR", &val.effective_cache_dir)
        .args(["pipelines", "compile"]);
    if full {
        cmd.arg("--full");
    }
    let out = cmd.output()?;
    let txt = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .trim()
    .to_string();
    Ok(if txt.is_empty() {
        format!("exit code {:?}", out.status.code())
    } else {
        txt
    })
}

pub fn dry_run_larp(cfg: &LauncherConfig) -> AppResult<DryRunResult> {
    let (mut cmd, _) = prepare_larp_command(cfg, false)?;
    let out = cmd.output()?;
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .trim()
    .to_string();
    Ok(DryRunResult {
        success: out.status.success(),
        exit_code: out.status.code(),
        output: text,
    })
}

pub fn launch_game(
    app: &tauri::AppHandle,
    mgr: &Arc<Mutex<ProcessManager>>,
    cfg: &LauncherConfig,
) -> AppResult<RunningGameStatus> {
    ensure_not_running(mgr)?;

    let host_vendor = crate::hardware::detect_gpu_vendor_fast();
    let runtime_dir_str = crate::config::active_runtime_dir(cfg, &host_vendor);
    let larp_dir = Path::new(runtime_dir_str.trim());
    let val = validate_larp_dir(
        &runtime_dir_str,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let title_id = read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
    let larp_ver = val
        .build_info
        .as_ref()
        .map_or("desconhecida", |b| b.version.as_str())
        .to_string();

    if cfg.auto_backup_on_launch && Path::new(&val.effective_data_dir).join(&title_id).is_dir() {
        append_launcher_log("INFO", "Criando backup automático pré-lançamento...");
        let _ = create_save_backup_at(
            &val.effective_data_dir,
            cfg.backups_dir.as_deref(),
            &title_id,
            &larp_ver,
            "auto-pre-launch",
        )?;
        let root = resolve_backups_root(
            Path::new(&val.effective_data_dir),
            cfg.backups_dir.as_deref(),
        );
        let _ = prune_old_backups(&root, cfg.backup_retention_count);
    }

    let base_cache_path = Path::new(&val.effective_cache_dir);
    let resolved_cache_str = crate::effective_settings::resolve_versioned_cache_dir(
        &val.effective_cache_dir,
        val.build_info.as_ref().map(|b| b.version.as_str()),
        cfg.mod_shader_isolate_cache_by_version,
    );
    let resolved_cache_path = Path::new(&resolved_cache_str);
    if !cfg.mod_shader_isolate_cache_by_version {
        if base_cache_path.join("versions").is_dir() {
            if let Ok(rep) = crate::cache::sync_shader_cache_duality(base_cache_path, &[]) {
                let total_new = rep.linked_files + rep.copied_files;
                if total_new > 0 {
                    append_launcher_log(
                        "INFO",
                        &format!(
                            "Dualidade de Shaders: {total_new} arquivos reaproveitados no pool comum."
                        ),
                    );
                }
            }
        }
    } else if resolved_cache_path != base_cache_path {
        if let Ok(rep) =
            crate::cache::seed_versioned_cache_from_pool(base_cache_path, resolved_cache_path)
        {
            let total_new = rep.linked_files + rep.copied_files;
            if total_new > 0 {
                append_launcher_log(
                    "INFO",
                    &format!(
                        "Cache isolado pré-semeado por Dualidade: {total_new} shaders/blobs vinculados."
                    ),
                );
            }
        }
    }

    let logs_dir = larp_dir.join("logs");
    fs::create_dir_all(&logs_dir)?;
    let play_log = logs_dir.join("play.log");
    let play_err = logs_dir.join("play.log.err");

    let stdout_file = File::create(&play_log)?;
    let stderr_file = File::create(&play_err)?;

    let (mut cmd, preview) = prepare_larp_command(cfg, true)?;
    cmd.stdout(Stdio::from(stdout_file))
        .stderr(Stdio::from(stderr_file));

    append_launcher_log("INFO", &format!("Iniciando LARP: {}", preview.full_command_line));
    append_operation_history(
        "launch",
        "Execução do jogo iniciada",
        &preview.full_command_line,
        true,
    );

    let child = std::thread::spawn(move || cmd.spawn())
        .join()
        .map_err(|_| AppError::Process("Falha na thread de inicialização do jogo.".into()))??;
    let pid = child.id();
    let started_at = Instant::now();

    let game_monitor_cfg = cfg.game_monitor_id.clone();
    #[cfg(windows)]
    std::thread::spawn(move || {
        for _ in 0..45 {
            if route_game_window_to_monitor_and_focus(pid, &game_monitor_cfg) {
                break;
            }
            std::thread::sleep(Duration::from_millis(350));
        }
    });

    if cfg.apply_game_taskbar_icon {
        #[cfg(windows)]
        std::thread::spawn(move || {
            for _ in 0..40 {
                if apply_game_window_icon_to_running_game() > 0 {
                    break;
                }
                std::thread::sleep(Duration::from_millis(500));
            }
        });
    }

    {
        let mut guard = mgr.lock().unwrap();
        guard.child = Some(child);
        guard.started_at = Some(started_at);
    }

    let mgr_clone = Arc::clone(mgr);
    let app_clone = app.clone();
    let log_path_str = play_log.to_string_lossy().to_string();
    let err_path_buf = play_err.clone();
    let log_path_buf = play_log.clone();
    let eff_data_clone = val.effective_data_dir.clone();
    let backups_dir_clone = cfg.backups_dir.clone();
    let backup_after_exit = cfg.backup_after_exit;
    let retention_count = cfg.backup_retention_count;
    let title_id_clone = title_id.clone();

    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(600));
        let mut exit_code: Option<i32> = None;
        let mut finished = false;
        let mut elapsed = 0u64;
        {
            let mut guard = mgr_clone.lock().unwrap();
            if let Some(ref mut ch) = guard.child {
                if let Ok(Some(status)) = ch.try_wait() {
                    exit_code = status.code();
                    finished = true;
                    elapsed = guard.started_at.map_or(0, |t| t.elapsed().as_secs());
                    guard.child = None;
                    guard.started_at = None;
                }
            } else {
                finished = true;
            }
        }
        if finished {
            if let Ok(err_bytes) = fs::read(&err_path_buf) {
                if let Ok(mut out) = OpenOptions::new().create(true).append(true).open(&log_path_buf)
                {
                    let _ = std::io::Write::write_all(&mut out, &err_bytes);
                }
                let _ = fs::remove_file(&err_path_buf);
            }

            let mut post_exit_backup_id = None;
            if backup_after_exit && Path::new(&eff_data_clone).join(&title_id_clone).is_dir() {
                if let Ok(meta) = create_save_backup_at(
                    &eff_data_clone,
                    backups_dir_clone.as_deref(),
                    &title_id_clone,
                    &larp_ver,
                    "auto-post-exit",
                ) {
                    post_exit_backup_id = Some(meta.id);
                    let root = resolve_backups_root(
                        Path::new(&eff_data_clone),
                        backups_dir_clone.as_deref(),
                    );
                    let _ = prune_old_backups(&root, retention_count);
                }
            }

            append_launcher_log(
                "INFO",
                &format!("Sessão do jogo encerrada (exit_code={exit_code:?}, duração={elapsed}s)"),
            );
            let _ = app_clone.emit(
                "game-exited",
                GameExitedEvent {
                    exit_code,
                    duration_seconds: elapsed,
                    log_path: log_path_str,
                    post_exit_backup_id,
                },
            );
            break;
        }
    });

    if let Some(win) = app.get_webview_window("main") {
        match cfg.on_launch_action {
            OnLaunchAction::Minimize => {
                let _ = win.minimize();
            }
            OnLaunchAction::Close => {
                let win_c = win.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(350));
                    let _ = win_c.close();
                });
            }
            OnLaunchAction::KeepOpen => {}
        }
    }

    Ok(RunningGameStatus {
        running: true,
        pid: Some(pid),
        elapsed_seconds: Some(0),
        launched_by_nexus: true,
    })
}

pub fn terminate_running_game(mgr: &Arc<Mutex<ProcessManager>>) -> AppResult<()> {
    let mut guard = mgr.lock().unwrap();
    if let Some(ref mut child) = guard.child {
        child.kill()?;
        guard.child = None;
        guard.started_at = None;
        return Ok(());
    }
    Err(AppError::Process(
        "Nenhum processo iniciado pelo Nexus está ativo no momento.".into(),
    ))
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn embedded_game_icon_loads_as_valid_hicon() {
        assert!(GAME_ICON_ICO.len() > 1024);
        assert_eq!(&GAME_ICON_ICO[0..4], &[0x00, 0x00, 0x01, 0x00]);
        let pair = load_or_get_game_hicons();
        assert!(pair.is_some());
    }

    #[test]
    fn is_larp_game_process_ignores_cli_helpers() {
        assert!(!is_larp_game_process(
            "larp.exe",
            &["E:\\Nexus-LARP\\larp\\bin\\larp.exe".into(), "config".into()]
        ));
        assert!(!is_larp_game_process(
            "larp.exe",
            &[
                "larp.exe".into(),
                "nv-profile".into(),
                "--json".into()
            ]
        ));
        assert!(!is_larp_game_process(
            "larp-amd.exe",
            &["larp-amd.exe".into(), "--version".into()]
        ));
        assert!(!is_larp_game_process(
            "doomsday.exe",
            &["doomsday.exe".into(), "pipelines".into(), "compile".into()]
        ));
        assert!(is_larp_game_process(
            "doomsday.exe",
            &["E:\\Nexus-LARP\\doomsday-amd\\bin\\doomsday.exe".into(), "run".into()]
        ));
        assert!(is_larp_game_process(
            "larp.exe",
            &[
                "E:\\Nexus-LARP\\larp\\bin\\larp.exe".into(),
                "E:\\GTA6".into()
            ]
        ));
        assert!(is_larp_game_process("larp.exe", &[]));
        assert!(is_larp_game_process("Game_Scarlett_Master.exe", &[]));
    }
}
