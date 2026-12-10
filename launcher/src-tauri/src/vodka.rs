//! VODKA adapter: separate data/cache, common Nexus process lifecycle.
use std::{fs, path::Path, process::Command, sync::{Arc, Mutex}};
use crate::{config::{app_data_dir, LauncherConfig}, effective_settings::LaunchPreview,
    error::{AppError, AppResult}, process::{ProcessManager, RunningGameStatus}};

pub const TAG: &str = "v0.4.14";
pub const ZIP_SHA256: &str = "823c48236a1b2f9ca13b171c555b5b853c9e998c6464626e296606fa67a9c212";

// Use the reviewed publisher manifest built into Nexus, including its hash and
// Authenticode checks. Never execute a script from a downloaded project.
const RUNTIME_SCRIPT: &[u8] = include_bytes!("../../../docs/Vodka/vodka-win64/scripts/get-runtimes.ps1");

pub fn install_dependencies(dir: &Path) -> AppResult<()> {
    let exe_hash = crate::atomic::sha256_file(&dir.join("vodka.exe"))?;
    if !exe_hash.eq_ignore_ascii_case("5035e9dca74128c983fc4b095ca8f65a7ac40e140cb8bcee7374fc55532cf4ee") {
        return Err(AppError::Validation("Os runtimes verificados exigem o vodka.exe oficial v0.4.14.".into()));
    }
    for (file, expected) in [
        ("7c649c422f6208e4.pixel.dxil", "c341207ffe65247deaa85313a78d1cf6e4488c2266a4f272d92c9baf75942cf5"),
        ("b96880482a17f632.compute.dxil", "58850d35d2d38b9f68b32cb3b11980fe99ef53e8dc4c7febd587661ae5c2232d"),
        ("c4183d3cbee28e8e.compute.dxil", "d6f6892321191e78974422f41c4eba557357043705aa8772b293c51b3a4ea3fb"),
    ] {
        if !crate::atomic::sha256_file(&dir.join("shader-replace").join(file))?.eq_ignore_ascii_case(expected) {
            return Err(AppError::Validation(format!("O shader {file} difere da release VODKA v0.4.14.")));
        }
    }
    let temp = tempfile::tempdir()?;
    let script = temp.path().join("runtimes.ps1");
    fs::write(&script, RUNTIME_SCRIPT)?;
    let system = std::env::var_os("SystemRoot").ok_or_else(|| AppError::Process("SystemRoot ausente.".into()))?;
    let mut cmd = Command::new(Path::new(&system).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let result = cmd.env("PSModulePath", Path::new(&system).join(r"System32\WindowsPowerShell\v1.0\Modules"))
        .env("NEXUS_VERIFIED_SCRIPT", script).env("NEXUS_VODKA_DEST", dir)
        .args(["-NoProfile", "-NonInteractive", "-Command",
            "$ErrorActionPreference='Stop'; & $env:NEXUS_VERIFIED_SCRIPT -Destination $env:NEXUS_VODKA_DEST -Components D3D12,DLSS,SDL3,Streamline,FSR"])
        .output()?;
    if !result.status.success() {
        return Err(AppError::Process(format!("Instalação das DLLs do VODKA: {}", String::from_utf8_lossy(&result.stderr))));
    }
    validate_runtime(dir)
}

pub fn validate_runtime(dir: &Path) -> AppResult<()> {
    for name in ["vodka.exe", "D3D12/D3D12Core.dll", "dlss/nvngx_dlss.dll", "SDL3.dll"] {
        if !dir.join(name).is_file() {
            return Err(AppError::Validation(format!("Instalação VODKA incompleta: falta {name}. Reinstale o pacote com os runtimes.")));
        }
    }
    if !dir.join("shader-replace").is_dir() {
        return Err(AppError::Validation("VODKA: pasta shader-replace ausente.".into()));
    }
    Ok(())
}

#[cfg(test)]
mod recovery_tests {
    use super::*;
    #[test]
    fn incomplete_runtime_is_rejected_before_activation() {
        let root = std::env::temp_dir().join(format!("nexus-vodka-validation-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("vodka.exe"), b"test fixture, never executed").unwrap();
        assert!(validate_runtime(&root).is_err());
        for file in ["D3D12/D3D12Core.dll", "dlss/nvngx_dlss.dll", "SDL3.dll"] {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"fixture").unwrap();
        }
        assert!(validate_runtime(&root).is_err());
        fs::create_dir_all(root.join("shader-replace")).unwrap();
        assert!(validate_runtime(&root).is_ok());
        fs::remove_dir_all(root).unwrap();
    }
}

pub fn launch(app: &tauri::AppHandle, mgr: &Arc<Mutex<ProcessManager>>,
    cfg: &LauncherConfig, dir: &Path, tag: &str) -> AppResult<RunningGameStatus> {
    let _gate = crate::process::LAUNCH_GATE.lock().unwrap();
    crate::process::ensure_not_running(mgr)?;
    validate_runtime(dir)?;
    if !crate::hardware::detect_gpu_vendor_fast().to_lowercase().contains("nvidia") {
        return Err(AppError::Validation("Esta versão do VODKA requer GPU NVIDIA RTX.".into()));
    }
    #[cfg(target_arch = "x86_64")]
    if !std::is_x86_feature_detected!("avx2") {
        return Err(AppError::Validation("Esta versão do VODKA requer CPU com AVX2.".into()));
    }
    let game = Path::new(cfg.game_dir.trim()).join("game_scarlett_master.exe");
    if !game.is_file() { return Err(AppError::InvalidPath("Configure a pasta do jogo: game_scarlett_master.exe não encontrado.".into())); }
    let exe = dir.join("vodka.exe");
    let data = app_data_dir().join("vodka-data");
    let cache = app_data_dir().join("vodka-cache").join(crate::atomic::sha256_file(&exe)?);
    fs::create_dir_all(&data)?;
    fs::create_dir_all(&cache)?;
    let title = crate::larp_install::read_title_id_from_game_dir(Path::new(cfg.game_dir.trim()));
    if cfg.auto_backup_on_launch && data.join(&title).is_dir() {
        crate::saves::create_save_backup_at(&data.to_string_lossy(), cfg.backups_dir.as_deref(),
            &title, tag, "vodka-pre-launch")?;
    }
    let args = vec!["run".into(), game.to_string_lossy().into_owned(), "--execute".into(), "--console".into(), "series-s".into()];
    let mut env_vars = vec![
        ("LARP_DATA_DIR".into(), data.to_string_lossy().into_owned()),
        ("LARP_CACHE_DIR".into(), cache.to_string_lossy().into_owned()),
        ("LARP_DLSS_PATH".into(), dir.join("dlss").to_string_lossy().into_owned()),
        ("LARP_FSR_PATH".into(), dir.join("fsr").to_string_lossy().into_owned()),
        ("LARP_STREAMLINE_DIR".into(), dir.join("streamline").to_string_lossy().into_owned()),
        ("LARP_SHADER_REPLACE".into(), dir.join("shader-replace").to_string_lossy().into_owned()),
    ];
    let unlocker = dir.join("mfg/MFGUnlocker.dll");
    if unlocker.is_file() {
        env_vars.push(("LARP_MFG_UNLOCKER".into(), unlocker.to_string_lossy().into_owned()));
    }
    let mut cmd = Command::new(&exe);
    cmd.current_dir(dir).args(&args);
    for (key, _) in std::env::vars() {
        if key.starts_with("LARP_") || key.starts_with("DOOMSDAY_") { cmd.env_remove(key); }
    }
    cmd.envs(env_vars.iter().cloned());
    let preview = LaunchPreview {
        larp_exe: exe.to_string_lossy().into_owned(), game_exe: game.to_string_lossy().into_owned(),
        full_command_line: format!("{} run {:?} --execute --console series-s", exe.display(), game),
        args, env_vars, effective_data_dir: data.to_string_lossy().into_owned(),
        effective_cache_dir: cache.to_string_lossy().into_owned(), effective_pipeline_cache_dir: cache.join("pipelines").to_string_lossy().into_owned(),
        title_id: title.clone(), ini_paths: vec![], warnings: vec![],
    };
    let mut session_cfg = cfg.clone();
    session_cfg.execution_mode = "vodka".into();
    crate::process::launch_prepared(app, mgr, &session_cfg, dir.join("logs"),
        data.to_string_lossy().into_owned(), format!("Nexus Hybrid {tag}"), title, cmd, preview)
}
