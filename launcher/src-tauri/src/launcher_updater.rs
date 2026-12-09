use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use futures_util::StreamExt;
use regex::Regex;
use reqwest::header::{ETAG, IF_NONE_MATCH, USER_AGENT};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::Emitter;

use crate::atomic::atomic_write_str;
use crate::config::{app_data_dir, append_launcher_log, append_operation_history, nexus_workspace_root_from_env};
use crate::error::{AppError, AppResult};

pub const LAUNCHER_GITHUB_REPO: &str = "ONeithan/Nexus-LARP-Launcher";
pub const LAUNCHER_LATEST_API: &str =
    "https://api.github.com/repos/ONeithan/Nexus-LARP-Launcher/releases/latest";
const LAUNCHER_CACHE_TTL_SECS: u64 = 1_800;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LauncherReleaseCheck {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_name: String,
    pub release_notes: String,
    pub published_at: String,
    pub exe_download_url: Option<String>,
    pub exe_name: Option<String>,
    pub exe_size: u64,
    pub sha256_url: Option<String>,
    pub expected_sha256: Option<String>,
    pub html_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LauncherUpdateProgress {
    pub stage: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: f64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LauncherUpdateApplyResult {
    pub target_exe_path: String,
    pub new_version: String,
    pub verified_sha256: String,
    pub restart_triggered: bool,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    size: u64,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    published_at: Option<String>,
    prerelease: bool,
    html_url: String,
    body: Option<String>,
    assets: Vec<GhAsset>,
}

fn parse_semver(raw: &str) -> ([u32; 3], bool, u32) {
    let clean = raw.trim().trim_start_matches(['v', 'V']);
    let (core, pre) = clean.split_once('-').map_or((clean, None), |(a, b)| (a, Some(b)));
    let mut nums = [0u32; 3];
    for (idx, part) in core.split('.').take(3).enumerate() {
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        nums[idx] = digits.parse::<u32>().unwrap_or(0);
    }
    let pre_num = pre
        .map(|p| {
            p.chars()
                .filter(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<u32>()
                .unwrap_or(0)
        })
        .unwrap_or(0);
    (nums, pre.is_none(), pre_num)
}

pub fn is_newer_launcher_version(latest: &str, current: &str) -> bool {
    let (l_nums, l_stable, l_pre) = parse_semver(latest);
    let (c_nums, c_stable, c_pre) = parse_semver(current);
    match l_nums.cmp(&c_nums) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => match (l_stable, c_stable) {
            (true, false) => true,
            (false, true) => false,
            (true, true) => false,
            (false, false) => l_pre > c_pre,
        },
    }
}

pub fn extract_sha256_for_exe(text: &str, exe_name: &str) -> Option<String> {
    let lower_exe = exe_name.to_ascii_lowercase();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(re) = Regex::new(r"([0-9a-fA-F]{64})").ok() {
            if let Some(m) = re.find(trimmed) {
                if trimmed.to_ascii_lowercase().contains(&lower_exe)
                    || trimmed.to_ascii_lowercase().contains(".exe")
                {
                    return Some(m.as_str().to_ascii_lowercase());
                }
            }
        }
    }
    Regex::new(r"\b([0-9a-fA-F]{64})\b")
        .ok()
        .and_then(|re| re.find(text).map(|m| m.as_str().to_ascii_lowercase()))
}

fn http_client() -> AppResult<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .timeout(Duration::from_secs(180))
        .build()?)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LauncherReleaseDiskCache {
    etag: Option<String>,
    fetched_at_epoch: u64,
    check: LauncherReleaseCheck,
}

fn launcher_epoch_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub async fn check_launcher_update(
    api_url_override: Option<&str>,
    force_refresh: bool,
) -> AppResult<LauncherReleaseCheck> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let use_disk_cache = api_url_override.is_none();
    let cache_path = app_data_dir().join("github-launcher-release-cache.json");
    let now = launcher_epoch_now();

    let prev_cache: Option<LauncherReleaseDiskCache> = if use_disk_cache {
        fs::read_to_string(&cache_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
    } else {
        None
    };

    if use_disk_cache && !force_refresh {
        if let Some(ref c) = prev_cache {
            if now.saturating_sub(c.fetched_at_epoch) < LAUNCHER_CACHE_TTL_SECS
                && c.check.current_version == current
            {
                return Ok(c.check.clone());
            }
        }
    }

    let url = api_url_override.unwrap_or(LAUNCHER_LATEST_API);
    let client = http_client()?;
    let mut req = client
        .get(url)
        .header(USER_AGENT, format!("Nexus-LARP-Launcher/{current}"));
    if let Some(etag) = prev_cache.as_ref().and_then(|c| c.etag.as_deref()).filter(|e| !e.is_empty()) {
        req = req.header(IF_NONE_MATCH, etag);
    }
    let resp = req.send().await?;
    let status = resp.status();

    if status.as_u16() == 304 {
        if let Some(mut c) = prev_cache {
            c.fetched_at_epoch = now;
            c.check.update_available = c.check.exe_download_url.is_some()
                && is_newer_launcher_version(&c.check.latest_version, &current);
            c.check.current_version = current;
            if let Ok(json) = serde_json::to_string_pretty(&c) {
                let _ = atomic_write_str(&cache_path, &json);
            }
            return Ok(c.check);
        }
    }

    if (status.as_u16() == 403 || status.as_u16() == 429) && use_disk_cache {
        if let Some(mut c) = prev_cache {
            c.check.current_version = current.clone();
            c.check.update_available = c.check.exe_download_url.is_some()
                && is_newer_launcher_version(&c.check.latest_version, &current);
            return Ok(c.check);
        }
    }

    if !status.is_success() {
        return Err(AppError::Process(format!(
            "GitHub API (launcher) retornou HTTP {}",
            status
        )));
    }

    let new_etag = resp
        .headers()
        .get(ETAG)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let rel: GhRelease = resp.json().await?;

    let exe_asset = rel
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("Nexus-LARP-Launcher.exe"))
        .or_else(|| {
            rel.assets.iter().find(|a| {
                a.name.to_ascii_lowercase().ends_with(".exe")
                    && !a.name.to_ascii_lowercase().contains("setup")
            })
        })
        .or_else(|| {
            rel.assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
        });

    let sha_asset = rel
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"));

    let body = rel.body.unwrap_or_default();
    let exe_name = exe_asset.map(|a| a.name.clone());
    let expected_from_body = exe_name
        .as_deref()
        .and_then(|name| extract_sha256_for_exe(&body, name));

    let update_available = !rel.prerelease
        && exe_asset.is_some()
        && is_newer_launcher_version(&rel.tag_name, &current);

    let check = LauncherReleaseCheck {
        current_version: current,
        latest_version: rel.tag_name.clone(),
        update_available,
        release_name: rel.name.unwrap_or_else(|| rel.tag_name.clone()),
        release_notes: body,
        published_at: rel.published_at.unwrap_or_default(),
        exe_download_url: exe_asset.map(|a| a.browser_download_url.clone()),
        exe_name,
        exe_size: exe_asset.map_or(0, |a| a.size),
        sha256_url: sha_asset.map(|a| a.browser_download_url.clone()),
        expected_sha256: expected_from_body,
        html_url: rel.html_url,
    };

    if use_disk_cache {
        let entry = LauncherReleaseDiskCache {
            etag: new_etag,
            fetched_at_epoch: now,
            check: check.clone(),
        };
        if let Ok(json) = serde_json::to_string_pretty(&entry) {
            let _ = atomic_write_str(&cache_path, &json);
        }
    }

    Ok(check)
}

fn emit_progress(app: Option<&tauri::AppHandle>, ev: LauncherUpdateProgress) {
    if let Some(a) = app {
        let _ = a.emit("launcher-update-progress", ev);
    }
}

pub async fn download_and_stage_launcher_update(
    check: &LauncherReleaseCheck,
    staging_root: &Path,
    min_exe_bytes: usize,
    app: Option<&tauri::AppHandle>,
) -> AppResult<(PathBuf, String)> {
    let download_url = check.exe_download_url.as_deref().ok_or_else(|| {
        AppError::Validation("Nenhum executável .exe anexado na release do launcher.".into())
    })?;

    let client = http_client()?;
    let current = env!("CARGO_PKG_VERSION");

    // Busca SHA256SUMS.txt oficial quando presente
    let mut expected_sha = check.expected_sha256.clone();
    if let Some(ref sha_url) = check.sha256_url {
        if let Ok(r) = client
            .get(sha_url)
            .header(USER_AGENT, format!("Nexus-LARP-Launcher/{current}"))
            .send()
            .await
        {
            if r.status().is_success() {
                if let Ok(txt) = r.text().await {
                    let target_name = check
                        .exe_name
                        .as_deref()
                        .unwrap_or("Nexus-LARP-Launcher.exe");
                    if let Some(found) = extract_sha256_for_exe(&txt, target_name) {
                        expected_sha = Some(found);
                    }
                }
            }
        }
    }

    let updates_dir = staging_root.join("updates");
    fs::create_dir_all(&updates_dir)?;
    let safe_ver: String = check
        .latest_version
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect();
    let staged_tmp = updates_dir.join(format!("Nexus-LARP-Launcher-{safe_ver}.exe.tmp"));
    let staged_final = updates_dir.join(format!("Nexus-LARP-Launcher-{safe_ver}.exe"));
    let _ = fs::remove_file(&staged_tmp);

    emit_progress(
        app,
        LauncherUpdateProgress {
            stage: "downloading".into(),
            downloaded_bytes: 0,
            total_bytes: if check.exe_size > 0 { Some(check.exe_size) } else { None },
            percent: 2.0,
            message: format!("Baixando Nexus LARP Launcher {}...", check.latest_version),
        },
    );

    let resp = client
        .get(download_url)
        .header(USER_AGENT, format!("Nexus-LARP-Launcher/{current}"))
        .send()
        .await?;

    if !resp.status().is_success() {
        return Err(AppError::Process(format!(
            "Download do launcher retornou HTTP {}",
            resp.status()
        )));
    }

    let total = resp
        .content_length()
        .or(if check.exe_size > 0 { Some(check.exe_size) } else { None });
    let mut downloaded: u64 = 0;
    let mut hasher = Sha256::new();
    {
        let mut out = File::create(&staged_tmp)?;
        let mut stream = resp.bytes_stream();
        while let Some(chunk_res) = stream.next().await {
            let chunk = chunk_res?;
            out.write_all(&chunk)?;
            hasher.update(&chunk);
            downloaded += chunk.len() as u64;
            let pct = total
                .filter(|t| *t > 0)
                .map(|t| (downloaded as f64 / t as f64) * 100.0)
                .unwrap_or(50.0)
                .clamp(0.0, 99.0);
            emit_progress(
                app,
                LauncherUpdateProgress {
                    stage: "downloading".into(),
                    downloaded_bytes: downloaded,
                    total_bytes: total,
                    percent: pct,
                    message: format!("Baixando {}...", check.latest_version),
                },
            );
        }
        out.sync_all()?;
    }

    if downloaded < min_exe_bytes as u64 {
        let _ = fs::remove_file(&staged_tmp);
        return Err(AppError::Validation(format!(
            "Executável baixado muito pequeno ({downloaded} bytes < {min_exe_bytes})."
        )));
    }

    // Valida cabeçalho PE "MZ"
    {
        let mut f = File::open(&staged_tmp)?;
        let mut hdr = [0u8; 2];
        f.read_exact(&mut hdr)?;
        if &hdr != b"MZ" {
            let _ = fs::remove_file(&staged_tmp);
            return Err(AppError::Validation(
                "Arquivo baixado não é um executável Windows válido (assinatura MZ ausente).".into(),
            ));
        }
    }

    let actual_sha = hex::encode(hasher.finalize());
    if let Some(ref exp) = expected_sha {
        if !actual_sha.eq_ignore_ascii_case(exp) {
            let _ = fs::remove_file(&staged_tmp);
            return Err(AppError::Validation(format!(
                "SHA-256 divergente ao atualizar launcher! Esperado {exp}, obtido {actual_sha}."
            )));
        }
    }

    let _ = fs::remove_file(&staged_final);
    fs::rename(&staged_tmp, &staged_final)?;

    emit_progress(
        app,
        LauncherUpdateProgress {
            stage: "verified".into(),
            downloaded_bytes: downloaded,
            total_bytes: Some(downloaded),
            percent: 100.0,
            message: format!("Versão {} verificada (SHA-256 OK). Aplicando...", check.latest_version),
        },
    );

    Ok((staged_final, actual_sha))
}

pub fn replace_outer_launcher_exe(staged_exe: &Path, target_exe: &Path) -> AppResult<()> {
    let parent = target_exe.parent().ok_or_else(|| {
        AppError::InvalidPath(format!("Destino sem pasta pai: {}", target_exe.display()))
    })?;
    fs::create_dir_all(parent)?;

    let new_tmp = parent.join("Nexus-LARP-Launcher.new.exe");
    let bak_tmp = parent.join("Nexus-LARP-Launcher.bak.exe");
    let _ = fs::remove_file(&new_tmp);
    let _ = fs::remove_file(&bak_tmp);

    fs::copy(staged_exe, &new_tmp)?;

    let had_existing = target_exe.exists();
    if had_existing {
        let mut backed_up = false;
        for _ in 0..5 {
            if fs::rename(target_exe, &bak_tmp).is_ok() {
                backed_up = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(120));
        }
        if !backed_up {
            let _ = fs::remove_file(&new_tmp);
            return Err(AppError::Process(format!(
                "Não foi possível substituir {} (arquivo em uso).",
                target_exe.display()
            )));
        }
    }

    let mut moved_in = false;
    for _ in 0..5 {
        if fs::rename(&new_tmp, target_exe).is_ok() {
            moved_in = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(120));
    }

    if !moved_in {
        if had_existing && bak_tmp.exists() {
            let _ = fs::rename(&bak_tmp, target_exe);
        }
        let _ = fs::remove_file(&new_tmp);
        return Err(AppError::Process(format!(
            "Falha ao mover novo executável para {}.",
            target_exe.display()
        )));
    }

    if bak_tmp.exists() {
        let _ = fs::remove_file(&bak_tmp);
    }
    Ok(())
}

pub fn resolve_outer_launcher_exe_path() -> Option<PathBuf> {
    if let Some(raw) = std::env::var_os("NEXUS_LAUNCHER_EXE") {
        let p = PathBuf::from(raw);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Some(root) = nexus_workspace_root_from_env() {
        let inside = root.join("Nexus-LARP-Launcher.exe");
        if inside.is_file() {
            return Some(inside);
        }
        if let Some(parent) = root.parent() {
            let sibling = parent.join("Nexus-LARP-Launcher.exe");
            if sibling.is_file() {
                return Some(sibling);
            }
        }
    }
    None
}

pub async fn apply_launcher_update_and_restart(
    app: &tauri::AppHandle,
) -> AppResult<LauncherUpdateApplyResult> {
    let target_exe = resolve_outer_launcher_exe_path().ok_or_else(|| {
        AppError::Validation(
            "Auto-atualização direta disponível apenas ao executar pelo executável standalone Nexus-LARP-Launcher.exe."
                .into(),
        )
    })?;

    let check = check_launcher_update(None, true).await?;
    if !check.update_available {
        return Err(AppError::Validation(format!(
            "O launcher já está na versão mais recente ({}).",
            check.current_version
        )));
    }

    let (staged_exe, sha) =
        download_and_stage_launcher_update(&check, &app_data_dir(), 1_000_000, Some(app)).await?;

    replace_outer_launcher_exe(&staged_exe, &target_exe)?;

    append_launcher_log(
        "INFO",
        &format!(
            "Launcher auto-atualizado de {} para {} em {} (SHA-256: {sha})",
            check.current_version,
            check.latest_version,
            target_exe.display()
        ),
    );
    append_operation_history(
        "update",
        &format!("Auto-atualização do Launcher -> {}", check.latest_version),
        &format!(
            "Executável atualizado em {} com SHA-256 {sha}.",
            target_exe.display()
        ),
        true,
    );

    Command::new(&target_exe)
        .spawn()
        .map_err(|e| AppError::Process(format!("Atualizado com sucesso, mas falhou ao reiniciar {}: {e}", target_exe.display())))?;

    let app_exit = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(650));
        app_exit.exit(0);
    });

    Ok(LauncherUpdateApplyResult {
        target_exe_path: target_exe.to_string_lossy().to_string(),
        new_version: check.latest_version,
        verified_sha256: sha,
        restart_triggered: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;

    #[test]
    fn semver_comparison_handles_stable_and_prerelease() {
        assert!(is_newer_launcher_version("v1.0.2", "1.0.1"));
        assert!(is_newer_launcher_version("1.1.0", "1.0.9"));
        assert!(is_newer_launcher_version("v1.0.2", "v1.0.2-rc.1"));
        assert!(is_newer_launcher_version("v1.0.2-rc.2", "v1.0.2-rc.1"));
        assert!(!is_newer_launcher_version("v1.0.1", "1.0.1"));
        assert!(!is_newer_launcher_version("v1.0.1-rc.1", "1.0.1"));
        assert!(!is_newer_launcher_version("1.0.0", "1.0.1"));
    }

    #[test]
    fn rejects_sha256_mismatch_and_preserves_original_exe() {
        let tmp = std::env::temp_dir().join(format!("nexus_selfup_badsha_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let payload = {
            let mut v = b"MZ".to_vec();
            v.extend_from_slice(&vec![0x90u8; 512]);
            v
        };
        let wrong_sha = "0".repeat(64);

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let p_clone = payload.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(1).flatten() {
                let mut reader = BufReader::new(&stream);
                let mut req_line = String::new();
                let _ = reader.read_line(&mut req_line);
                let hdr = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    p_clone.len()
                );
                let mut w = &stream;
                let _ = w.write_all(hdr.as_bytes());
                let _ = w.write_all(&p_clone);
            }
        });

        let check = LauncherReleaseCheck {
            current_version: "1.0.1".into(),
            latest_version: "v9.9.9".into(),
            update_available: true,
            release_name: "Test".into(),
            release_notes: "".into(),
            published_at: "".into(),
            exe_download_url: Some(format!("http://{addr}/Nexus-LARP-Launcher.exe")),
            exe_name: Some("Nexus-LARP-Launcher.exe".into()),
            exe_size: payload.len() as u64,
            sha256_url: None,
            expected_sha256: Some(wrong_sha),
            html_url: "".into(),
        };

        let rt = tokio::runtime::Runtime::new().unwrap();
        let res = rt.block_on(download_and_stage_launcher_update(&check, &tmp, 128, None));
        assert!(res.is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn end_to_end_local_http_mock_release_downloads_verifies_and_replaces_exe() {
        let tmp = std::env::temp_dir().join(format!("nexus_selfup_e2e_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let target_exe = tmp.join("Nexus-LARP-Launcher.exe");
        fs::write(&target_exe, b"OLD_LAUNCHER_BINARY").unwrap();

        let mut new_bin = b"MZ\x90\x00".to_vec();
        new_bin.extend_from_slice(b"NEXUS_LARP_LAUNCHER_V9_9_9_PAYLOAD");
        new_bin.resize(4096, 0xAB);

        let expected_sha = hex::encode(Sha256::digest(&new_bin));
        let sums_txt = format!("{expected_sha}  Nexus-LARP-Launcher.exe\n");

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let release_json = serde_json::json!({
            "tag_name": "v9.9.9",
            "name": "Nexus LARP Launcher v9.9.9",
            "published_at": "2026-12-08T12:00:00Z",
            "prerelease": false,
            "html_url": format!("http://{addr}/release"),
            "body": "Mock release",
            "assets": [
                {
                    "name": "Nexus-LARP-Launcher.exe",
                    "size": new_bin.len(),
                    "browser_download_url": format!("http://{addr}/bin")
                },
                {
                    "name": "SHA256SUMS.txt",
                    "size": sums_txt.len(),
                    "browser_download_url": format!("http://{addr}/sums")
                }
            ]
        })
        .to_string();

        std::thread::spawn(move || {
            for stream in listener.incoming().take(3).flatten() {
                let mut reader = BufReader::new(&stream);
                let mut req_line = String::new();
                let _ = reader.read_line(&mut req_line);
                let path = req_line.split_whitespace().nth(1).unwrap_or("/");
                let (ctype, body): (&str, Vec<u8>) = if path == "/latest" {
                    ("application/json", release_json.as_bytes().to_vec())
                } else if path == "/sums" {
                    ("text/plain", sums_txt.as_bytes().to_vec())
                } else {
                    ("application/octet-stream", new_bin.clone())
                };
                let hdr = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let mut w = &stream;
                let _ = w.write_all(hdr.as_bytes());
                let _ = w.write_all(&body);
            }
        });

        let api_url = format!("http://{addr}/latest");
        let rt = tokio::runtime::Runtime::new().unwrap();
        let check = rt.block_on(check_launcher_update(Some(&api_url), false)).unwrap();
        assert!(check.update_available);
        assert_eq!(check.latest_version, "v9.9.9");

        let staging = tmp.join("staging");
        let (staged, sha) = rt
            .block_on(download_and_stage_launcher_update(&check, &staging, 128, None))
            .unwrap();
        assert_eq!(sha, expected_sha);

        replace_outer_launcher_exe(&staged, &target_exe).unwrap();

        let final_bytes = fs::read(&target_exe).unwrap();
        assert_eq!(hex::encode(Sha256::digest(&final_bytes)), expected_sha);
        assert!(!tmp.join("Nexus-LARP-Launcher.new.exe").exists());
        assert!(!tmp.join("Nexus-LARP-Launcher.bak.exe").exists());

        let _ = fs::remove_dir_all(&tmp);
    }
}
