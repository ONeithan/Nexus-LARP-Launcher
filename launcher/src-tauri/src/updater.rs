use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::Local;
use futures_util::StreamExt;
use regex::Regex;
use reqwest::header::{ETAG, IF_NONE_MATCH, USER_AGENT};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::Emitter;

use crate::atomic::{atomic_write_str, copy_dir_recursive, safe_extract_zip};
use crate::config::{app_data_dir, append_launcher_log, append_operation_history};
use crate::error::{AppError, AppResult};
use crate::saves::create_save_backup_at;

const RELEASES_API: &str = "https://api.github.com/repos/larpcity/larp/releases?per_page=15";
pub const LARP_AMD_RELEASES_API: &str =
    "https://api.github.com/repos/iceboerg00/larp-amd/releases?per_page=15";
const GITHUB_RELEASES_CACHE_TTL_SECS: u64 = 1_800;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseAssetInfo {
    pub name: String,
    pub size: u64,
    pub download_url: String,
    pub package_kind: String, // "FULL" | "UPDATE" | "Outro"
    pub platform: String,     // "Windows" | "Linux" | "Outro"
    pub gpu_channel: String,  // "NVIDIA" | "AMD" | "Geral"
    pub expected_sha256: Option<String>,
    pub compatible_with_host: bool,
    pub compatibility_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub published_at: String,
    pub prerelease: bool,
    pub html_url: String,
    pub body: String,
    pub assets: Vec<ReleaseAssetInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateProgressEvent {
    pub stage: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: f64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PreparedUpdate {
    pub tag_name: String,
    pub asset_name: String,
    pub zip_path: String,
    pub extracted_dir: String,
    pub computed_sha256: String,
    pub expected_sha256: Option<String>,
    pub sha256_verified: Option<bool>,
    pub package_kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackSnapshot {
    pub id: String,
    pub created_at: String,
    pub previous_version: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportDoomsdayResult {
    pub edition: String,
    pub dest_dir: String,
    pub version: String,
    pub sha256: Option<String>,
    pub official_hash_match: Option<bool>,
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

pub fn parse_sha256_table(body: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    // 1. Formato Markdown tabela (v1.2.x): | `file.zip` | 127 MB | `HEX64` |
    if let Ok(re_md) = Regex::new(r"`([^`]+\.zip)`[^`\n]*\|[^`\n]*\|[^`\n]*`([0-9a-fA-F]{64})`") {
        for cap in re_md.captures_iter(body) {
            map.insert(cap[1].to_string(), cap[2].to_lowercase());
        }
    }
    // 2. Formato bloco texto plano (v1.3.0+): filename.zip   HEX64
    if let Ok(re_plain) = Regex::new(r"(?m)^\s*([^\s`]+\.zip)\s+([0-9a-fA-F]{64})\b") {
        for cap in re_plain.captures_iter(body) {
            map.entry(cap[1].to_string())
                .or_insert_with(|| cap[2].to_lowercase());
        }
    }
    map
}

pub fn classify_asset(
    name: &str,
    size: u64,
    download_url: &str,
    host_gpu_vendor: &str,
    expected_sha256: Option<String>,
) -> ReleaseAssetInfo {
    classify_asset_for_edition(
        name,
        size,
        download_url,
        host_gpu_vendor,
        expected_sha256,
        "nvidia",
    )
}

pub fn classify_asset_for_edition(
    name: &str,
    size: u64,
    download_url: &str,
    host_gpu_vendor: &str,
    expected_sha256: Option<String>,
    edition: &str,
) -> ReleaseAssetInfo {
    let lower = name.to_lowercase();
    let is_amd_edition =
        edition.eq_ignore_ascii_case("amd") || edition.eq_ignore_ascii_case("amd-fork");
    let is_linux = lower.contains("linux");
    let is_amd_asset =
        lower.contains("-amd-") || lower.contains("windows-amd") || lower.starts_with("larp-amd");

    let package_kind = if lower.contains("-full") {
        "FULL".to_string()
    } else if lower.contains("update") {
        "UPDATE".to_string()
    } else if is_amd_edition && is_amd_asset {
        "FULL".to_string()
    } else {
        "Outro".to_string()
    };

    let platform = if is_linux {
        "Linux".to_string()
    } else if lower.contains("windows") || (is_amd_edition && is_amd_asset) {
        "Windows".to_string()
    } else {
        "Outro".to_string()
    };

    let gpu_channel = if is_linux {
        "Linux".to_string()
    } else if is_amd_asset {
        "AMD".to_string()
    } else {
        "NVIDIA".to_string()
    };

    let (compatible_with_host, compatibility_note) = if platform != "Windows" {
        (false, "Pacote para Linux/Proton (incompatível com Windows).".to_string())
    } else if is_amd_edition && gpu_channel == "AMD" {
        let note = if lower.starts_with("larp-amd-") {
            "Pacote larp-amd (iceboerg00/larp-amd): otimizado para AMD Radeon RX 6000/7000/9000 e também compatível com NVIDIA/Intel."
        } else {
            "Build AMD oficial do LarpCity: compatível com placas AMD Radeon no Windows preservando data/ e cache/."
        };
        (true, note.to_string())
    } else if is_amd_edition && gpu_channel == "NVIDIA" {
        (false, "Build para NVIDIA; canal AMD selecionado no launcher.".to_string())
    } else if !is_amd_edition && (host_gpu_vendor.eq_ignore_ascii_case("AMD") && gpu_channel == "NVIDIA") {
        (false, "Build focada em NVIDIA; sua GPU detectada é AMD.".to_string())
    } else if gpu_channel == "AMD" {
        (false, "Build para AMD Radeon; canal NVIDIA selecionado no launcher.".to_string())
    } else if package_kind == "UPDATE" {
        (
            true,
            "Pacote incremental UPDATE: aplique somente sobre versão compatível com binários já instalados (ou prefira FULL em caso de dúvida).".to_string(),
        )
    } else {
        (
            true,
            "Pacote completo FULL: compatível com este Windows NVIDIA e seguro para substituir binários preservando data/ e cache/.".to_string(),
        )
    };

    ReleaseAssetInfo {
        name: name.to_string(),
        size,
        download_url: download_url.to_string(),
        package_kind,
        platform,
        gpu_channel,
        expected_sha256,
        compatible_with_host,
        compatibility_note,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RepoCacheEntry {
    etag: Option<String>,
    fetched_at_epoch: u64,
    releases: Vec<ReleaseInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ReleasesDiskCache {
    fetched_at_epoch: u64,
    repos: std::collections::HashMap<String, RepoCacheEntry>,
    merged: Vec<ReleaseInfo>,
}

fn epoch_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn releases_cache_path(edition: &str) -> PathBuf {
    let key = if edition.eq_ignore_ascii_case("amd-fork") {
        "amd-fork"
    } else if edition.eq_ignore_ascii_case("amd") {
        "amd"
    } else {
        "nvidia"
    };
    app_data_dir().join(format!("github-releases-cache-{key}.json"))
}

fn parse_gh_releases(raw: Vec<GhRelease>, host_gpu_vendor: &str, edition: &str) -> Vec<ReleaseInfo> {
    let mut out = Vec::with_capacity(raw.len());
    for r in raw {
        let body = r.body.unwrap_or_default();
        let sha_map = parse_sha256_table(&body);
        let assets = r
            .assets
            .into_iter()
            .filter(|a| a.name.to_lowercase().ends_with(".zip"))
            .map(|a| {
                let sha = sha_map.get(&a.name).cloned();
                classify_asset_for_edition(
                    &a.name,
                    a.size,
                    &a.browser_download_url,
                    host_gpu_vendor,
                    sha,
                    edition,
                )
            })
            .collect();

        out.push(ReleaseInfo {
            tag_name: r.tag_name,
            name: r.name.unwrap_or_default(),
            published_at: r.published_at.unwrap_or_default(),
            prerelease: r.prerelease,
            html_url: r.html_url,
            body,
            assets,
        });
    }
    out
}

async fn fetch_single_repo_with_cache(
    client: &reqwest::Client,
    api_url: &str,
    host_gpu_vendor: &str,
    edition: &str,
    prev: Option<&RepoCacheEntry>,
) -> AppResult<RepoCacheEntry> {
    let now = epoch_now_secs();
    let mut req = client
        .get(api_url)
        .header(USER_AGENT, "Nexus-LARP-Launcher/1.0");
    if let Some(etag) = prev.and_then(|p| p.etag.as_deref()).filter(|e| !e.is_empty()) {
        req = req.header(IF_NONE_MATCH, etag);
    }
    let resp = req.send().await?;
    let status = resp.status().as_u16();
    if status == 304 {
        if let Some(p) = prev {
            return Ok(RepoCacheEntry {
                etag: p.etag.clone(),
                fetched_at_epoch: now,
                releases: p.releases.clone(),
            });
        }
    }
    if status == 403 || status == 429 {
        if let Some(p) = prev {
            append_launcher_log(
                "WARN",
                &format!("GitHub API HTTP {status} em {api_url}; usando cache local em disco."),
            );
            return Ok(p.clone());
        }
        return Err(AppError::Network(format!(
            "Limite temporário da API do GitHub atingido (HTTP {status}). Aguarde alguns minutos e tente novamente."
        )));
    }
    let etag = resp
        .headers()
        .get(ETAG)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let resp = resp.error_for_status()?;
    let raw: Vec<GhRelease> = resp.json().await?;
    Ok(RepoCacheEntry {
        etag,
        fetched_at_epoch: now,
        releases: parse_gh_releases(raw, host_gpu_vendor, edition),
    })
}

pub fn read_cached_releases_if_fresh(cache_path: &Path, now_secs: u64, ttl_secs: u64) -> Option<Vec<ReleaseInfo>> {
    let raw = fs::read_to_string(cache_path).ok()?;
    let cache: ReleasesDiskCache = serde_json::from_str(&raw).ok()?;
    if !cache.merged.is_empty() && now_secs.saturating_sub(cache.fetched_at_epoch) < ttl_secs {
        Some(cache.merged)
    } else {
        None
    }
}

pub async fn fetch_releases(
    host_gpu_vendor: &str,
    edition: &str,
    force_refresh: bool,
) -> AppResult<Vec<ReleaseInfo>> {
    let cache_path = releases_cache_path(edition);
    let now = epoch_now_secs();
    if !force_refresh {
        if let Some(fresh) = read_cached_releases_if_fresh(&cache_path, now, GITHUB_RELEASES_CACHE_TTL_SECS) {
            return Ok(fresh);
        }
    }

    let prev_disk: ReleasesDiskCache = fs::read_to_string(&cache_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let client = reqwest::Client::builder().build()?;
    let is_amd_fork = edition.eq_ignore_ascii_case("amd-fork");
    let is_amd_official = edition.eq_ignore_ascii_case("amd");

    let mut repos_map = prev_disk.repos.clone();
    let merged = if is_amd_fork {
        // Canal Fork larp-amd (`iceboerg00/larp-amd`): separado do LarpCity oficial
        match fetch_single_repo_with_cache(
            &client,
            LARP_AMD_RELEASES_API,
            host_gpu_vendor,
            edition,
            prev_disk.repos.get(LARP_AMD_RELEASES_API),
        )
        .await
        {
            Ok(entry) => {
                repos_map.insert(LARP_AMD_RELEASES_API.to_string(), entry.clone());
                entry
                    .releases
                    .into_iter()
                    .map(|mut r| {
                        if !r.name.contains("iceboerg00") {
                            r.name = if r.name.trim().is_empty() {
                                format!("{} [Fork iceboerg00/larp-amd]", r.tag_name)
                            } else {
                                format!("{} [Fork iceboerg00/larp-amd]", r.name)
                            };
                        }
                        r
                    })
                    .collect()
            }
            Err(e) => {
                if let Some(stale) = prev_disk.repos.get(LARP_AMD_RELEASES_API) {
                    stale.releases.clone()
                } else if !prev_disk.merged.is_empty() {
                    return Ok(prev_disk.merged);
                } else {
                    return Err(e);
                }
            }
        }
    } else if is_amd_official {
        // Canal LarpCity AMD Oficial (`larpcity/larp`): exibe apenas builds AMD oficiais
        match fetch_single_repo_with_cache(
            &client,
            RELEASES_API,
            host_gpu_vendor,
            edition,
            prev_disk.repos.get(RELEASES_API),
        )
        .await
        {
            Ok(entry) => {
                repos_map.insert(RELEASES_API.to_string(), entry.clone());
                entry
                    .releases
                    .into_iter()
                    .filter(|r| r.assets.iter().any(|a| a.gpu_channel == "AMD"))
                    .collect()
            }
            Err(e) => {
                if let Some(stale) = prev_disk.repos.get(RELEASES_API) {
                    stale
                        .releases
                        .iter()
                        .filter(|r| r.assets.iter().any(|a| a.gpu_channel == "AMD"))
                        .cloned()
                        .collect()
                } else if !prev_disk.merged.is_empty() {
                    return Ok(prev_disk.merged);
                } else {
                    return Err(e);
                }
            }
        }
    } else {
        // Canal LarpCity NVIDIA (`larpcity/larp`)
        match fetch_single_repo_with_cache(
            &client,
            RELEASES_API,
            host_gpu_vendor,
            edition,
            prev_disk.repos.get(RELEASES_API),
        )
        .await
        {
            Ok(entry) => {
                repos_map.insert(RELEASES_API.to_string(), entry.clone());
                entry.releases
            }
            Err(e) => {
                if !prev_disk.merged.is_empty() {
                    return Ok(prev_disk.merged);
                }
                return Err(e);
            }
        }
    };

    let updated = ReleasesDiskCache {
        fetched_at_epoch: now,
        repos: repos_map,
        merged: merged.clone(),
    };
    if let Ok(json) = serde_json::to_string_pretty(&updated) {
        let _ = atomic_write_str(&cache_path, &json);
    }
    Ok(merged)
}

pub async fn download_and_prepare_update(
    app: &tauri::AppHandle,
    tag_name: &str,
    asset: &ReleaseAssetInfo,
) -> AppResult<PreparedUpdate> {
    let stage_root = std::env::temp_dir().join("nexus-larp-updates").join(tag_name);
    fs::create_dir_all(&stage_root)?;
    let zip_path = stage_root.join(&asset.name);
    let extract_dir = stage_root.join("extracted");
    if extract_dir.exists() {
        fs::remove_dir_all(&extract_dir)?;
    }

    let _ = app.emit(
        "update-progress",
        UpdateProgressEvent {
            stage: "downloading".into(),
            downloaded_bytes: 0,
            total_bytes: Some(asset.size),
            percent: 0.0,
            message: format!("Baixando {}...", asset.name),
        },
    );

    let client = reqwest::Client::builder().build()?;
    let resp = client
        .get(&asset.download_url)
        .header(USER_AGENT, "Nexus-LARP-Launcher/1.0")
        .send()
        .await?
        .error_for_status()?;

    let total = resp.content_length().or(Some(asset.size));
    let mut stream = resp.bytes_stream();
    let mut out_file = fs::File::create(&zip_path)?;
    let mut hasher = Sha256::new();
    let mut downloaded = 0u64;
    let mut last_pct = -1.0;

    while let Some(chunk) = stream.next().await {
        let bytes = chunk?;
        std::io::Write::write_all(&mut out_file, &bytes)?;
        hasher.update(&bytes);
        downloaded += bytes.len() as u64;

        let pct = total
            .filter(|&t| t > 0)
            .map_or(0.0, |t| (downloaded as f64 / t as f64) * 100.0);
        if pct - last_pct >= 1.5 || Some(downloaded) == total {
            last_pct = pct;
            let _ = app.emit(
                "update-progress",
                UpdateProgressEvent {
                    stage: "downloading".into(),
                    downloaded_bytes: downloaded,
                    total_bytes: total,
                    percent: pct.min(100.0),
                    message: format!("Baixado {:.1} MB", downloaded as f64 / 1_048_576.0),
                },
            );
        }
    }
    out_file.sync_all()?;

    let computed_sha256 = hex::encode(hasher.finalize());
    let sha256_verified = asset
        .expected_sha256
        .as_ref()
        .map(|exp| exp.eq_ignore_ascii_case(&computed_sha256));

    if sha256_verified == Some(false) {
        return Err(AppError::Security(format!(
            "SHA-256 inválido! Esperado {}, obtido {}.",
            asset.expected_sha256.as_deref().unwrap_or(""),
            computed_sha256
        )));
    }

    let _ = app.emit(
        "update-progress",
        UpdateProgressEvent {
            stage: "extracting".into(),
            downloaded_bytes: downloaded,
            total_bytes: total,
            percent: 100.0,
            message: "Extraindo em área temporária segura...".into(),
        },
    );

    let zip_clone = zip_path.clone();
    let extract_clone = extract_dir.clone();
    tokio::task::spawn_blocking(move || safe_extract_zip(&zip_clone, &extract_clone))
        .await
        .map_err(|e| AppError::Process(e.to_string()))??;

    let _ = app.emit(
        "update-progress",
        UpdateProgressEvent {
            stage: "ready".into(),
            downloaded_bytes: downloaded,
            total_bytes: total,
            percent: 100.0,
            message: "Pacote validado e pronto para aplicação manual.".into(),
        },
    );

    Ok(PreparedUpdate {
        tag_name: tag_name.to_string(),
        asset_name: asset.name.clone(),
        zip_path: zip_path.to_string_lossy().to_string(),
        extracted_dir: extract_dir.to_string_lossy().to_string(),
        computed_sha256,
        expected_sha256: asset.expected_sha256.clone(),
        sha256_verified,
        package_kind: asset.package_kind.clone(),
    })
}

fn rollback_root(larp_dir: &Path) -> PathBuf {
    larp_dir.join("Nexus-Rollback")
}

pub fn list_rollbacks(larp_dir: &Path) -> Vec<RollbackSnapshot> {
    let root = rollback_root(larp_dir);
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(root) {
        for e in entries.flatten() {
            let meta_path = e.path().join("rollback-meta.json");
            if let Ok(raw) = fs::read_to_string(meta_path) {
                if let Ok(m) = serde_json::from_str::<RollbackSnapshot>(&raw) {
                    out.push(m);
                }
            }
        }
    }
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    out
}

/// Aplica atualização já extraída preservando `data/`, `cache/`, `game-dir.txt`, `controls.ini`, `options.ini`
/// e criando snapshot de rollback + backup de saves antes. Nunca executa binários automaticamente.
pub fn apply_prepared_update(
    larp_dir: &Path,
    effective_data_dir: &str,
    custom_backups_dir: Option<&str>,
    backup_before_update: bool,
    title_id: &str,
    current_version: &str,
    extracted_dir: &Path,
) -> AppResult<RollbackSnapshot> {
    apply_prepared_update_with_progress(
        None,
        larp_dir,
        effective_data_dir,
        custom_backups_dir,
        backup_before_update,
        title_id,
        current_version,
        extracted_dir,
    )
}

pub fn find_larp_source_root(extracted_dir: &Path) -> Option<PathBuf> {
    let has_bin = |dir: &Path| {
        dir.join("bin").join("larp.exe").is_file() || dir.join("bin").join("larp-amd.exe").is_file()
    };
    if has_bin(extracted_dir) {
        return Some(extracted_dir.to_path_buf());
    }
    let larp_sub = extracted_dir.join("Larp");
    if larp_sub.is_dir() && has_bin(&larp_sub) {
        return Some(larp_sub);
    }
    if let Ok(entries) = fs::read_dir(extracted_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && has_bin(&p) {
                return Some(p);
            }
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
pub fn apply_prepared_update_with_progress(
    app: Option<&tauri::AppHandle>,
    larp_dir: &Path,
    effective_data_dir: &str,
    custom_backups_dir: Option<&str>,
    backup_before_update: bool,
    title_id: &str,
    current_version: &str,
    extracted_dir: &Path,
) -> AppResult<RollbackSnapshot> {
    let emit_stage = |stage: &str, percent: f64, msg: &str| {
        if let Some(handle) = app {
            let _ = handle.emit(
                "update-progress",
                UpdateProgressEvent {
                    stage: stage.to_string(),
                    downloaded_bytes: 0,
                    total_bytes: None,
                    percent,
                    message: msg.to_string(),
                },
            );
        }
    };

    let source_root = find_larp_source_root(extracted_dir).ok_or_else(|| {
        AppError::Validation("Pacote extraído não contém bin\\larp.exe válido.".into())
    })?;

    fs::create_dir_all(larp_dir)?;
    let dst_bin = larp_dir.join("bin");
    let src_bin = source_root.join("bin");
    let is_full_bundle = src_bin.join("dlss").is_dir()
        || src_bin.join("fsr").is_dir()
        || src_bin.join("D3D12").is_dir()
        || src_bin.join("shader-replace").is_dir();
    let is_fresh_install = !dst_bin.join("larp.exe").is_file();

    if is_fresh_install && !is_full_bundle {
        return Err(AppError::Validation(
            "Para instalação limpa do LARP pela primeira vez, selecione um pacote FULL (não UPDATE)."
                .into(),
        ));
    }

    // 1. Backup automático pré-atualização quando habilitado e já existem dados ativos.
    if !is_fresh_install
        && backup_before_update
        && Path::new(effective_data_dir).join(title_id).is_dir()
    {
        emit_stage("backup", 15.0, "Criando backup prévio dos saves...");
        let _ = create_save_backup_at(
            effective_data_dir,
            custom_backups_dir,
            title_id,
            current_version,
            "pre-update",
        )?;
    }

    // 2. Snapshot de rollback apenas quando atualizando uma instalação existente (sem duplicar data/ ou cache/).
    let snap_meta = if is_fresh_install {
        emit_stage(
            "rollback",
            45.0,
            "Preparando instalação limpa do LARP na pasta configurada...",
        );
        RollbackSnapshot {
            id: "initial-install".to_string(),
            created_at: Local::now().to_rfc3339(),
            previous_version: "fresh".to_string(),
            path: larp_dir.to_string_lossy().to_string(),
        }
    } else {
        emit_stage(
            "rollback",
            45.0,
            "Salvando snapshot de rollback da versão atual...",
        );
        let ts = Local::now().format("%Y%m%d-%H%M%S").to_string();
        let snap_id = format!("rollback-{current_version}-{ts}");
        let snap_dir = rollback_root(larp_dir).join(&snap_id);
        fs::create_dir_all(&snap_dir)?;

        if larp_dir.join("bin").is_dir() {
            copy_dir_recursive(&larp_dir.join("bin"), &snap_dir.join("bin"))?;
        }
        for f in [
            "BUILD.txt",
            "README.txt",
            "configure.cmd",
            "series-s.cmd",
            "series-x.cmd",
            "options.ini",
            "controls.example.ini",
        ] {
            let p = larp_dir.join(f);
            if p.is_file() {
                fs::copy(&p, snap_dir.join(f))?;
            }
        }

        let meta = RollbackSnapshot {
            id: snap_id,
            created_at: Local::now().to_rfc3339(),
            previous_version: current_version.to_string(),
            path: snap_dir.to_string_lossy().to_string(),
        };
        fs::write(
            snap_dir.join("rollback-meta.json"),
            serde_json::to_string_pretty(&meta)?,
        )?;
        meta
    };

    // 3. Substitui `bin/` de forma segura usando staging (FULL substitui completo; UPDATE mescla sobre bin atual)
    // mantendo `data/`, `cache/`, `game-dir.txt`, `controls.ini`, `options.ini`.
    emit_stage("applying", 75.0, "Aplicando novos binários e scripts do LARP...");
    let old_nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let staging_bin = larp_dir.join(format!("bin.staging.{old_nonce}"));
    if staging_bin.exists() {
        let _ = fs::remove_dir_all(&staging_bin);
    }

    if !is_full_bundle && dst_bin.is_dir() {
        // Pacote incremental UPDATE: preserva dlss/, fsr/, D3D12/, shader-replace/ e SDL3.dll existentes
        copy_dir_recursive(&dst_bin, &staging_bin)?;
        copy_dir_recursive(&src_bin, &staging_bin)?;
    } else {
        copy_dir_recursive(&src_bin, &staging_bin)?;
        if dst_bin.join("SDL3.dll").is_file() && !staging_bin.join("SDL3.dll").is_file() {
            let _ = fs::copy(dst_bin.join("SDL3.dll"), staging_bin.join("SDL3.dll"));
        }
    }

    if dst_bin.exists() {
        let temp_old = larp_dir.join(format!("bin.old.{old_nonce}"));
        if let Err(e) = fs::rename(&dst_bin, &temp_old) {
            let _ = fs::remove_dir_all(&staging_bin);
            return Err(AppError::Io(e));
        }
        if let Err(e) = fs::rename(&staging_bin, &dst_bin) {
            let _ = fs::rename(&temp_old, &dst_bin);
            let _ = fs::remove_dir_all(&staging_bin);
            return Err(AppError::Io(e));
        }
        let _ = fs::remove_dir_all(&temp_old);
    } else {
        fs::rename(&staging_bin, &dst_bin)?;
    }

    for f in [
        "BUILD.txt",
        "README.txt",
        "README.md",
        "CHANGELOG.md",
        "configure.cmd",
        "series-s.cmd",
        "series-x.cmd",
        "controls.example.ini",
    ] {
        let s = source_root.join(f);
        if s.is_file() {
            fs::copy(&s, larp_dir.join(f))?;
        }
    }
    if is_full_bundle
        && !source_root.join("BUILD.txt").is_file()
        && larp_dir.join("BUILD.txt").is_file()
    {
        let _ = fs::remove_file(larp_dir.join("BUILD.txt"));
    }
    if source_root.join("xess").is_dir() {
        copy_dir_recursive(&source_root.join("xess"), &larp_dir.join("xess"))?;
    }
    // Se options.ini não existia antes, copia o padrão; se já existia, preserva o do usuário.
    if !larp_dir.join("options.ini").exists() && source_root.join("options.ini").is_file() {
        fs::copy(source_root.join("options.ini"), larp_dir.join("options.ini"))?;
    }

    emit_stage("done", 100.0, "Atualização aplicada com sucesso!");
    append_operation_history(
        "update",
        "Atualização do LARP aplicada",
        &format!("Snapshot de rollback {} criado (anterior: {current_version}).", snap_meta.id),
        true,
    );
    Ok(snap_meta)
}

pub fn restore_rollback(larp_dir: &Path, snapshot_id: &str) -> AppResult<()> {
    let snap_dir = rollback_root(larp_dir).join(snapshot_id);
    if !snap_dir.join("bin").join("larp.exe").is_file() {
        return Err(AppError::InvalidPath(format!(
            "Snapshot de rollback inválido ou ausente: {snapshot_id}"
        )));
    }
    let dst_bin = larp_dir.join("bin");
    if dst_bin.exists() {
        fs::remove_dir_all(&dst_bin)?;
    }
    copy_dir_recursive(&snap_dir.join("bin"), &dst_bin)?;

    for f in [
        "BUILD.txt",
        "README.txt",
        "configure.cmd",
        "series-s.cmd",
        "series-x.cmd",
        "options.ini",
        "controls.example.ini",
    ] {
        let s = snap_dir.join(f);
        if s.is_file() {
            fs::copy(&s, larp_dir.join(f))?;
        }
    }
    Ok(())
}

pub const DOOMSDAY_071_AMD_SHA256: &str =
    "df3fe2ab3e031f28bb84a75d8cd2f543f02177a039c8750bbddeacb3bc79e75c";
pub const DOOMSDAY_071_NVIDIA_SHA256: &str =
    "d813ffb764430cde3d38372a2a0e5a12b9508e2c69b54d4489733be2732364a8";

fn find_doomsday_source_root(dir: &Path) -> Option<PathBuf> {
    if dir.join("bin").join("doomsday.exe").is_file() {
        return Some(dir.to_path_buf());
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && p.join("bin").join("doomsday.exe").is_file() {
                return Some(p);
            }
        }
    }
    None
}

pub fn import_doomsday_package(
    source_path: &Path,
    dest_dir: &Path,
    edition: &str,
) -> AppResult<ImportDoomsdayResult> {
    let norm_ed = if edition.trim().eq_ignore_ascii_case("amd") {
        "amd"
    } else {
        "nvidia"
    };

    let mut stage_temp: Option<PathBuf> = None;
    let mut sha256_hex: Option<String> = None;
    let mut official_hash_match: Option<bool> = None;

    let source_root = if source_path.is_file() {
        let ext_ok = source_path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
        if !ext_ok {
            return Err(AppError::Validation(
                "Selecione um arquivo .zip do Doomsday ou a pasta extraída contendo bin\\doomsday.exe."
                    .into(),
            ));
        }
        let h = crate::atomic::sha256_file(source_path)?;
        let expected = if norm_ed == "amd" {
            DOOMSDAY_071_AMD_SHA256
        } else {
            DOOMSDAY_071_NVIDIA_SHA256
        };
        official_hash_match = Some(
            h.eq_ignore_ascii_case(DOOMSDAY_071_AMD_SHA256)
                || h.eq_ignore_ascii_case(DOOMSDAY_071_NVIDIA_SHA256)
                || h.eq_ignore_ascii_case(expected),
        );
        sha256_hex = Some(h);

        let stage = std::env::temp_dir().join(format!(
            "nexus-doomsday-import-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
        ));
        fs::create_dir_all(&stage)?;
        safe_extract_zip(source_path, &stage)?;
        let found = find_doomsday_source_root(&stage).ok_or_else(|| {
            let _ = fs::remove_dir_all(&stage);
            AppError::Validation(
                "O arquivo .zip selecionado não contém bin\\doomsday.exe.".into(),
            )
        })?;
        stage_temp = Some(stage);
        found
    } else if source_path.is_dir() {
        find_doomsday_source_root(source_path).ok_or_else(|| {
            AppError::Validation(
                "A pasta selecionada não contém bin\\doomsday.exe.".into(),
            )
        })?
    } else {
        return Err(AppError::InvalidPath(format!(
            "Origem Doomsday inválida: {}",
            source_path.display()
        )));
    };

    fs::create_dir_all(dest_dir)?;
    for sub in ["bin", "scripts", "licenses"] {
        let src_sub = source_root.join(sub);
        if src_sub.is_dir() {
            let dst_sub = dest_dir.join(sub);
            if sub == "bin" && dst_sub.exists() {
                let _ = fs::remove_dir_all(&dst_sub);
            }
            copy_dir_recursive(&src_sub, &dst_sub)?;
        }
    }
    for meta_file in ["README.md", "README.txt", "CHANGELOG.md"] {
        let s = source_root.join(meta_file);
        if s.is_file() {
            let _ = fs::copy(&s, dest_dir.join(meta_file));
        }
    }

    let version = crate::larp_install::detect_fallback_build_info(
        &source_root,
        &dest_dir.join("bin").join("doomsday.exe"),
        "doomsday",
    )
    .map(|b| b.version)
    .unwrap_or_else(|| "doomsday-0.7.1".to_string());
    let channel = if norm_ed == "amd" {
        "Doomsday AMD"
    } else {
        "Doomsday NVIDIA"
    };
    let marker = serde_json::json!({
        "version": version,
        "channel": channel,
        "runtime": "doomsday"
    });
    let _ = fs::write(dest_dir.join(".nexus-larp-release.json"), marker.to_string());

    if let Some(st) = stage_temp {
        let _ = fs::remove_dir_all(st);
    }

    append_operation_history(
        "update",
        &format!("Pacote Doomsday ({}) importado", norm_ed.to_uppercase()),
        &format!("Versão {} instalada em {}", version, dest_dir.display()),
        true,
    );

    Ok(ImportDoomsdayResult {
        edition: norm_ed.to_string(),
        dest_dir: dest_dir.to_string_lossy().to_string(),
        version,
        sha256: sha256_hex,
        official_hash_match,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_release_sha256_and_classifies_assets() {
        let md = "| `larp-v1.2.3-windows-FULL.zip` | 127.44 MB | `FE327978F17801C4FB8E0AFB344DB21D95FE9382C462578DB70C8ADF6FD37449` |\n| `larp-v1.2.3-windows-UPDATE.zip` | 16.92 MB | `FF6B23208EA651117D78908FA6C2B6804B7BF2022FE4DE68CDCCBA21E6179ACA` |";
        let map = parse_sha256_table(md);
        assert_eq!(
            map.get("larp-v1.2.3-windows-FULL.zip").map(String::as_str),
            Some("fe327978f17801c4fb8e0afb344db21d95fe9382c462578db70c8adf6fd37449")
        );

        let a_nv = classify_asset("larp-v1.2.3-windows-UPDATE.zip", 100, "u", "NVIDIA", None);
        assert_eq!(a_nv.package_kind, "UPDATE");
        assert_eq!(a_nv.gpu_channel, "NVIDIA");
        assert!(a_nv.compatible_with_host);

        let a_amd = classify_asset("larp-v1.2.3-amd.2-windows-amd-FULL.zip", 100, "u", "NVIDIA", None);
        assert_eq!(a_amd.package_kind, "FULL");
        assert_eq!(a_amd.gpu_channel, "AMD");
        assert!(!a_amd.compatible_with_host);
    }

    #[test]
    fn incremental_update_preserves_dlss_and_data_while_creating_rollback() {
        let base = std::env::temp_dir().join(format!("nexus-upd-test-{}", std::process::id()));
        let larp = base.join("larp");
        let data = larp.join("data");
        let extracted = base.join("extracted");

        fs::create_dir_all(larp.join("bin").join("dlss")).unwrap();
        fs::write(larp.join("bin").join("larp.exe"), b"OLD_EXE").unwrap();
        fs::write(larp.join("bin").join("dlss").join("nvngx_dlss.dll"), b"DLSS_DLL").unwrap();
        fs::write(larp.join("BUILD.txt"), "larp v1.2.3 (Windows NVIDIA FULL)\n").unwrap();
        fs::create_dir_all(data.join("7952987A").join("saves")).unwrap();
        fs::write(data.join("7952987A").join("saves").join("slot.bin"), b"SAVE_OK").unwrap();

        fs::create_dir_all(extracted.join("Larp").join("bin")).unwrap();
        fs::write(extracted.join("Larp").join("bin").join("larp.exe"), b"NEW_EXE").unwrap();
        fs::write(extracted.join("Larp").join("BUILD.txt"), "larp v1.2.4 (Windows NVIDIA UPDATE)\n").unwrap();

        let snap = apply_prepared_update(
            &larp,
            &data.to_string_lossy(),
            None,
            false,
            "7952987A",
            "v1.2.3",
            &extracted,
        )
        .unwrap();

        assert_eq!(fs::read(larp.join("bin").join("larp.exe")).unwrap(), b"NEW_EXE");
        assert!(larp.join("bin").join("dlss").join("nvngx_dlss.dll").is_file());
        assert!(data.join("7952987A").join("saves").join("slot.bin").is_file());
        assert!(Path::new(&snap.path).join("bin").join("larp.exe").is_file());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn full_v124_update_copies_nested_shader_replace_subdirs() {
        let base = std::env::temp_dir().join(format!("nexus-v124-test-{}", std::process::id()));
        let larp = base.join("larp");
        let data = larp.join("data");
        let extracted = base.join("extracted");

        fs::create_dir_all(larp.join("bin")).unwrap();
        fs::write(larp.join("bin").join("larp.exe"), b"OLD").unwrap();
        fs::write(larp.join("BUILD.txt"), "larp v1.2.3 (Windows NVIDIA FULL)\n").unwrap();

        let src_bin = extracted.join("Larp").join("bin");
        fs::create_dir_all(src_bin.join("dlss")).unwrap();
        fs::create_dir_all(src_bin.join("shader-replace").join("nvidia-od").join("heap-2097152")).unwrap();
        fs::create_dir_all(src_bin.join("shader-replace").join("heap-2097152")).unwrap();
        fs::write(src_bin.join("larp.exe"), b"V124_EXE").unwrap();
        fs::write(src_bin.join("dlss").join("nvngx_dlss.dll"), b"DLSS").unwrap();
        fs::write(src_bin.join("update-from-old-folder.ps1"), b"# v1.2.4").unwrap();
        fs::write(
            src_bin
                .join("shader-replace")
                .join("nvidia-od")
                .join("heap-2097152")
                .join("test.dxil"),
            b"DXIL",
        )
        .unwrap();
        fs::write(
            extracted.join("Larp").join("BUILD.txt"),
            "LarpCity v1.2.4 - Windows NVIDIA (FULL)\n",
        )
        .unwrap();

        let _ = apply_prepared_update(
            &larp,
            &data.to_string_lossy(),
            None,
            false,
            "7952987A",
            "v1.2.3",
            &extracted,
        )
        .unwrap();

        assert!(larp
            .join("bin")
            .join("shader-replace")
            .join("nvidia-od")
            .join("heap-2097152")
            .join("test.dxil")
            .is_file());
        assert!(larp.join("bin").join("update-from-old-folder.ps1").is_file());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn fresh_install_into_empty_nexus_larp_dir_works() {
        let base = std::env::temp_dir().join(format!("nexus-fresh-install-{}", std::process::id()));
        let workspace = base.join("Nexus-LARP");
        let larp = workspace.join("larp");
        let data = workspace.join("data");
        let extracted_full = base.join("extracted_full");
        let extracted_upd = base.join("extracted_upd");

        let src_full = extracted_full.join("Larp").join("bin");
        fs::create_dir_all(src_full.join("dlss")).unwrap();
        fs::write(src_full.join("larp.exe"), b"FRESH_EXE").unwrap();
        fs::write(src_full.join("dlss").join("nvngx_dlss.dll"), b"DLSS").unwrap();
        fs::write(
            extracted_full.join("Larp").join("BUILD.txt"),
            "LarpCity v1.2.4 - Windows NVIDIA (FULL)\n",
        )
        .unwrap();

        let src_upd = extracted_upd.join("Larp").join("bin");
        fs::create_dir_all(&src_upd).unwrap();
        fs::write(src_upd.join("larp.exe"), b"UPD_EXE").unwrap();

        // UPDATE em pasta vazia deve ser recusado com mensagem amigável
        let err = apply_prepared_update(
            &larp,
            &data.to_string_lossy(),
            None,
            true,
            "7952987A",
            "desconhecida",
            &extracted_upd,
        );
        assert!(err.is_err());

        // FULL em pasta vazia instala direto sem criar rollback vazio
        let snap = apply_prepared_update(
            &larp,
            &data.to_string_lossy(),
            None,
            true,
            "7952987A",
            "desconhecida",
            &extracted_full,
        )
        .unwrap();
        assert_eq!(snap.id, "initial-install");
        assert_eq!(fs::read(larp.join("bin").join("larp.exe")).unwrap(), b"FRESH_EXE");
        assert!(!larp.join("Nexus-Rollback").exists());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn classifies_larp_amd_release_assets() {
        let asset = classify_asset_for_edition(
            "larp-amd-4.6.1.zip",
            125_000_000,
            "https://github.com/iceboerg00/larp-amd/releases/download/amd-4.6.1/larp-amd-4.6.1.zip",
            "AMD",
            None,
            "amd",
        );
        assert_eq!(asset.platform, "Windows");
        assert_eq!(asset.gpu_channel, "AMD");
        assert_eq!(asset.package_kind, "FULL");
        assert!(asset.compatible_with_host);
        assert!(asset.compatibility_note.contains("iceboerg00/larp-amd"));

        let base = std::env::temp_dir().join(format!("nexus-amd-root-{}", std::process::id()));
        let nested = base.join("larp-amd-4.6.1").join("bin");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("larp.exe"), b"MZ").unwrap();
        let resolved = find_larp_source_root(&base).expect("deve encontrar raiz aninhada larp-amd");
        assert_eq!(resolved, base.join("larp-amd-4.6.1"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn parses_v130_plain_checksum_block_and_classifies_official_amd_and_disk_cache() {
        let v130_body = r#"
### Checksums (SHA-256)
```
larp-v1.3.0-windows-FULL.zip                 4B8E5AA91FEB90FF199679624EFEF402DC9864D11773533FC7D075D734873BE7
larp-v1.3.0-amd-windows-amd-FULL.zip         E767D83F171E1FBBE5526382F6FC766B973D24FCB01E4C45D59FA1BDEA256F73
```
"#;
        let map = parse_sha256_table(v130_body);
        assert_eq!(
            map.get("larp-v1.3.0-windows-FULL.zip").map(String::as_str),
            Some("4b8e5aa91feb90ff199679624efef402dc9864d11773533fc7d075d734873be7")
        );
        assert_eq!(
            map.get("larp-v1.3.0-amd-windows-amd-FULL.zip").map(String::as_str),
            Some("e767d83f171e1fbbe5526382f6fc766b973d24fcb01e4c45d59fa1bdea256f73")
        );

        let amd_on_amd = classify_asset_for_edition(
            "larp-v1.3.0-amd-windows-amd-FULL.zip",
            130_000_000,
            "https://github.com/larpcity/larp/releases/download/v1.3.0/larp-v1.3.0-amd-windows-amd-FULL.zip",
            "AMD",
            map.get("larp-v1.3.0-amd-windows-amd-FULL.zip").cloned(),
            "amd",
        );
        assert_eq!(amd_on_amd.platform, "Windows");
        assert_eq!(amd_on_amd.gpu_channel, "AMD");
        assert!(amd_on_amd.compatible_with_host);

        let amd_on_nvidia = classify_asset_for_edition(
            "larp-v1.3.0-amd-windows-amd-FULL.zip",
            130_000_000,
            "u",
            "NVIDIA",
            None,
            "nvidia",
        );
        assert!(!amd_on_nvidia.compatible_with_host);

        let base = std::env::temp_dir().join(format!("nexus-relcache-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&base);
        let cache_p = base.join("cache.json");
        let sample = ReleasesDiskCache {
            fetched_at_epoch: 1000,
            repos: std::collections::HashMap::new(),
            merged: vec![ReleaseInfo {
                tag_name: "v1.3.0".into(),
                name: "LarpCity v1.3.0".into(),
                published_at: "".into(),
                prerelease: false,
                html_url: "".into(),
                body: "".into(),
                assets: vec![amd_on_amd],
            }],
        };
        atomic_write_str(&cache_p, &serde_json::to_string(&sample).unwrap()).unwrap();
        assert!(read_cached_releases_if_fresh(&cache_p, 1500, 1800).is_some());
        assert!(read_cached_releases_if_fresh(&cache_p, 3000, 1800).is_none());
        let p_nv = releases_cache_path("nvidia");
        let p_amd = releases_cache_path("amd");
        let p_fork = releases_cache_path("amd-fork");
        assert_ne!(p_nv, p_amd);
        assert_ne!(p_amd, p_fork);
        assert_ne!(p_nv, p_fork);
        assert!(p_fork
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.contains("amd-fork")));

        let fork_asset = classify_asset_for_edition(
            "larp-amd-4.5.1.zip",
            121_000_000,
            "https://github.com/iceboerg00/larp-amd/releases/download/v2026.12.06-amd-4.5.1/larp-amd-4.5.1.zip",
            "AMD",
            None,
            "amd-fork",
        );
        assert_eq!(fork_asset.platform, "Windows");
        assert_eq!(fork_asset.gpu_channel, "AMD");
        assert_eq!(fork_asset.package_kind, "FULL");
        assert!(fork_asset.compatible_with_host);

        let _ = fs::remove_dir_all(&base);
    }
}
