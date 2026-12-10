use crate::atomic::{atomic_write_str, sha256_file};
use crate::config::{app_data_dir, LauncherConfig};
use crate::diagnostics::{extract_telemetry, strip_ansi};
use crate::effective_settings::LaunchPreview;
use crate::error::{AppError, AppResult};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const LOGS: [&str; 2] = ["play.log", "play.log.err"];
const PENDING: &str = ".nexus-active-session.json";

#[derive(Serialize, Deserialize)]
struct SessionStart {
    started_at: DateTime<Local>,
    version: String,
    profile: String,
    execution_mode: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
    crash_log: PathBuf,
    crash_before: Option<String>,
}

pub fn begin(
    logs: &Path,
    cfg: &LauncherConfig,
    preview: &LaunchPreview,
    version: &str,
) -> AppResult<()> {
    let crash_log = Path::new(&preview.effective_data_dir)
        .join(&preview.title_id)
        .join("crashes.log");
    let start = SessionStart {
        started_at: Local::now(),
        version: version.into(),
        profile: cfg.active_profile_id.clone(),
        execution_mode: cfg.execution_mode.clone(),
        args: preview.args.clone(),
        env: preview.env_vars.clone(),
        crash_before: if crash_log.is_file() {
            Some(sha256_file(&crash_log)?)
        } else {
            None
        },
        crash_log,
    };
    atomic_write_str(&logs.join(PENDING), &serde_json::to_string(&start)?)
}

fn sessions_dir() -> PathBuf {
    app_data_dir().join("sessions")
}

pub fn archive(logs: &Path, duration: Option<u64>, exit_code: Option<i32>) -> AppResult<()> {
    archive_to(&sessions_dir(), logs, duration, exit_code)
}

pub fn archive_saved_logs(logs: &Path, archive_dir: &Path) -> AppResult<()> {
    if !logs.is_dir() || !(logs.join("play.log").is_file() || logs.join("play.log.err").is_file()) {
        return Err(AppError::InvalidPath(logs.display().to_string()));
    }
    archive_to(archive_dir, logs, None, None)
}

fn archive_to(
    root: &Path,
    logs: &Path,
    duration: Option<u64>,
    exit_code: Option<i32>,
) -> AppResult<()> {
    let pending = logs.join(PENDING);
    let start: Option<SessionStart> = if pending.exists() {
        Some(serde_json::from_slice(&fs::read(&pending)?)?)
    } else {
        None
    };
    let mut identity = Sha256::new();
    let mut latest = None;
    for name in LOGS {
        let path = logs.join(name);
        if !path.is_file() {
            continue;
        }
        let mtime = fs::metadata(&path)?.modified()?;
        latest = Some(latest.map_or(mtime, |t: std::time::SystemTime| t.max(mtime)));
        identity.update(format!("{name}:{mtime:?}:{}", sha256_file(&path)?));
    }
    let Some(mtime) = latest else { return Ok(()) };
    let observed: DateTime<Local> = mtime.into();
    let id = format!(
        "{}-{}",
        observed.format("%Y%m%d-%H%M%S"),
        &hex::encode(identity.finalize())[..16]
    );
    let dest = root.join(&id);
    if dest.join("session.json").is_file() {
        return Ok(());
    }
    fs::create_dir_all(root)?;
    let stage = root.join(format!(
        ".pending-{}-{}",
        std::process::id(),
        Local::now().timestamp_nanos_opt().unwrap_or_default()
    ));
    fs::create_dir(&stage)?;
    let publish = (|| -> AppResult<()> {
        let mut text = String::new();
        for name in LOGS {
            let src = logs.join(name);
            if src.is_file() {
                fs::copy(&src, stage.join(name))?;
                text.push_str(&String::from_utf8_lossy(&fs::read(stage.join(name))?));
                text.push('\n');
            }
        }
        if let Some(st) = &start {
            if st.crash_log.is_file() && Some(sha256_file(&st.crash_log)?) != st.crash_before {
                fs::copy(&st.crash_log, stage.join("crashes.log"))?;
            }
        }
        let clean = strip_ansi(&text);
        let telemetry = extract_telemetry(&clean, None);
        let xefg = clean
            .lines()
            .filter(|l| {
                l.contains("XeFG_Dx12::")
                    && l.contains("SetEnabled:")
                    && l.contains("RESULT_SUCCESS")
            })
            .last()
            .map(|l| l.contains("SetEnabled: true"));
        let version = clean
            .lines()
            .find_map(|l| {
                l.split_once("larp build ")
                    .and_then(|(_, s)| s.split_whitespace().next())
            })
            .or_else(|| start.as_ref().map(|s| s.version.as_str()));
        let summary = json!({
            "id":id, "recorded_at":observed, "started_at":start.as_ref().map(|s|s.started_at),
            "version":version, "profile":start.as_ref().map(|s|&s.profile),
            "execution_mode":start.as_ref().map(|s|&s.execution_mode),
            "launch_args":start.as_ref().map(|s|&s.args),"launch_env":start.as_ref().map(|s|&s.env),
            "duration_seconds":duration, "exit_code":exit_code,
            "aggregates":telemetry.aggregates,"streaming":telemetry.streamed_metrics,
            "render":telemetry.internal_render_resolution,"swap_chain":telemetry.configured_resolution,
            "fg":telemetry.fg_effective,"xefg_last_enabled":xefg,
        });
        fs::write(
            stage.join("session.json"),
            serde_json::to_vec_pretty(&summary)?,
        )?;
        fs::rename(&stage, &dest)?;
        Ok(())
    })();
    if publish.is_err() {
        let _ = fs::remove_dir_all(&stage);
    }
    publish
}

#[tauri::command]
pub async fn list_game_sessions(
    state: tauri::State<'_, crate::commands::AppState>,
) -> AppResult<Vec<Value>> {
    let larp_dir = state.config.lock().unwrap().larp_dir.clone();
    let mgr = state.process.clone();
    tokio::task::spawn_blocking(move || {
        {
            let _guard = crate::process::LAUNCH_GATE.lock().unwrap();
            if Path::new(&larp_dir).is_absolute()
                && !crate::process::get_running_status(&mgr).running
            {
                archive(&Path::new(&larp_dir).join("logs"), None, None)?;
            }
        }
        let root = sessions_dir();
        if !root.exists() {
            return Ok(vec![]);
        }
        let mut dirs = fs::read_dir(root)?.collect::<Result<Vec<_>, _>>()?;
        dirs.sort_by_key(|d| std::cmp::Reverse(d.file_name()));
        let mut items = Vec::new();
        for d in dirs {
            if d.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let meta = d.path().join("session.json");
            if meta.is_file() {
                items.push(serde_json::from_slice(&fs::read(meta)?)?);
            }
        }
        Ok(items)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

#[tauri::command]
pub async fn export_game_session(id: String, destination: String) -> AppResult<()> {
    tokio::task::spawn_blocking(move || {
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
            return Err(AppError::Validation("Invalid session ID".into()));
        }
        let src = sessions_dir().join(id);
        if !src.join("session.json").is_file() {
            return Err(AppError::Validation("Unknown session".into()));
        }
        let path = Path::new(&destination);
        if !path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("zip"))
        {
            return Err(AppError::Validation("Expected a .zip file".into()));
        }
        let mut zip = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        for name in ["session.json", "play.log", "play.log.err", "crashes.log"] {
            let path = src.join(name);
            if path.is_file() {
                zip.start_file(
                    name,
                    zip::write::SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Deflated),
                )?;
                io::copy(&mut fs::File::open(path)?, &mut zip)?;
            }
        }
        crate::atomic::atomic_write(path, &zip.finish()?.into_inner())
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archives_complete_logs_once_and_retains_distinct_sessions() {
        let root = std::env::temp_dir().join(format!(
            "nexus-sessions-{}-{}",
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap()
        ));
        let logs = root.join("logs");
        let archive = root.join("sessions");
        fs::create_dir_all(&logs).unwrap();
        fs::write(logs.join("play.log"), "larp build v1.3.0\nXeFG_Dx12::Activate SetEnabled: true, result: XEFG_SWAPCHAIN_RESULT_SUCCESS (0)").unwrap();
        fs::write(logs.join("play.log.err"), "2026-12-09T21:55:48.222511Z INFO larp_gpu::host: 3.8 fps, 260.1 ms/frame (0 being made), the card about 100% busy").unwrap();
        let crash = root.join("crashes.log");
        fs::write(&crash, "changed").unwrap();
        let start = SessionStart {
            started_at: Local::now(),
            version: "v1.3.0".into(),
            profile: "quality".into(),
            execution_mode: "original".into(),
            args: vec![],
            env: vec![],
            crash_before: None,
            crash_log: crash,
        };
        fs::write(logs.join(PENDING), serde_json::to_vec(&start).unwrap()).unwrap();
        archive_to(&archive, &logs, Some(11), Some(0)).unwrap();
        archive_to(&archive, &logs, None, None).unwrap();
        let dirs: Vec<_> = fs::read_dir(&archive).unwrap().flatten().collect();
        assert_eq!(dirs.len(), 1);
        let folder = dirs[0].path();
        let meta: Value =
            serde_json::from_slice(&fs::read(folder.join("session.json")).unwrap()).unwrap();
        assert_eq!(meta["duration_seconds"], 11);
        assert_eq!(meta["exit_code"], 0);
        assert_eq!(meta["profile"], "quality");
        assert_eq!(meta["xefg_last_enabled"], true);
        assert_eq!(meta["aggregates"]["avg_fps"], 3.8);
        assert!(folder.join("play.log.err").exists());
        assert!(folder.join("crashes.log").exists());
        fs::write(logs.join("play.log"), "another session").unwrap();
        archive_to(&archive, &logs, None, None).unwrap();
        assert_eq!(fs::read_dir(&archive).unwrap().count(), 2);
        fs::remove_dir_all(root).unwrap();
    }
}
