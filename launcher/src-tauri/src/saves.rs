use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::Local;
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;

use crate::atomic::{atomic_write_str, copy_dir_recursive, copy_dir_snapshot_live, sha256_file};
use crate::config::append_operation_history;
use crate::error::{AppError, AppResult};

pub const LARP_DEFAULT_XUID: &str = "0009000000000001";
pub const XGAME_SAVE_QUOTA_BYTES: u64 = 256 * 1024 * 1024; // 256 MiB

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveVerificationBreakdown {
    pub structure_valid: bool,
    pub ids_compatible: bool,
    pub schema_compatible: bool,
    pub game_recognition_verified: bool,
    pub gameplay_load_verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveContainerSummary {
    pub folder_name: String,
    pub container_name: String,
    pub display_name: String,
    pub scid: String,
    pub xuid: String,
    pub active_version: String,
    pub blob_count: usize,
    pub blob_names: Vec<String>,
    pub total_size_bytes: u64,
    pub manifest_modified_unix: i64,
    pub header_timestamp_unix: Option<u64>,
    pub mission_title: Option<String>,
    pub progress_percent: Option<f32>,
    pub slot_index: Option<u32>,
    pub schema_guid_hex: Option<String>,
    pub asav_version: Option<u32>,
    pub valid: bool,
    pub verification: SaveVerificationBreakdown,
    pub issues: Vec<String>,
    pub is_autosave: bool,
    pub is_manual_slot: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SaveConflictWarning {
    pub autosave_folder: String,
    pub autosave_title: String,
    pub autosave_mtime: i64,
    pub manual_folder: String,
    pub manual_title: String,
    pub manual_mtime: i64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SaveScanResult {
    pub effective_data_dir: String,
    pub title_id: String,
    pub xuid: String,
    pub xuid_compatible: bool,
    pub storage_exists: bool,
    pub storage_has_settings: bool,
    pub total_quota_used_bytes: u64,
    pub quota_limit_bytes: u64,
    pub containers: Vec<SaveContainerSummary>,
    pub conflict_warning: Option<SaveConflictWarning>,
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupFileEntry {
    pub relative_path: String,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveBackupMetadata {
    pub id: String,
    pub created_at: String,
    pub reason: String,
    pub title_id: String,
    pub larp_version: String,
    pub source_data_dir: String,
    pub total_size_bytes: u64,
    pub file_count: usize,
    pub files: Vec<BackupFileEntry>,
}

#[derive(Debug, Clone)]
pub struct AsavHeaderMetadata {
    pub valid_magic: bool,
    pub version: Option<u32>,
    pub header_size: Option<u32>,
    pub progress_percent: Option<f32>,
    pub slot_index: Option<u32>,
    pub schema_guid_hex: Option<String>,
}

/// Decodifica o cabeçalho binário `ASAV` (blob `0` / `Save Game Data`) sem suposições não verificadas.
pub fn parse_asav_header(bytes: &[u8]) -> AsavHeaderMetadata {
    if bytes.len() < 4 || &bytes[0..4] != b"ASAV" {
        return AsavHeaderMetadata {
            valid_magic: false,
            version: None,
            header_size: None,
            progress_percent: None,
            slot_index: None,
            schema_guid_hex: None,
        };
    }

    let version = if bytes.len() >= 8 {
        Some(u32::from_le_bytes(bytes[4..8].try_into().unwrap_or([0; 4])))
    } else {
        None
    };
    let header_size = if bytes.len() >= 12 {
        Some(u32::from_le_bytes(bytes[8..12].try_into().unwrap_or([0; 4])))
    } else {
        None
    };

    let progress_percent = if bytes.len() >= 348 {
        let raw_f = f32::from_le_bytes(bytes[344..348].try_into().unwrap_or([0; 4]));
        if raw_f.is_finite() && (0.0..=100.0).contains(&raw_f) {
            Some((raw_f * 100.0).round() / 100.0)
        } else {
            None
        }
    } else {
        None
    };

    let slot_index = if bytes.len() >= 352 {
        let idx = u32::from_le_bytes(bytes[348..352].try_into().unwrap_or([0; 4]));
        if idx <= 64 {
            Some(idx)
        } else {
            None
        }
    } else {
        None
    };

    let schema_guid_hex = if bytes.len() >= 384 {
        let slice = &bytes[368..384];
        if slice.iter().any(|&b| b != 0) {
            Some(hex::encode(slice))
        } else {
            None
        }
    } else {
        None
    };

    AsavHeaderMetadata {
        valid_magic: true,
        version,
        header_size,
        progress_percent,
        slot_index,
        schema_guid_hex,
    }
}

/// Hash FNV-1a 64-bit idêntico a `crates/larp-hle/src/modules/xgamesave.rs:109-116`.
pub fn fnv1a_64(name: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in name.as_bytes() {
        h = (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
    }
    h
}

pub fn encode_file_name(name: &str) -> String {
    name.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

pub fn expected_container_folder(name: &str) -> String {
    let mut readable = encode_file_name(name);
    if readable.len() > 100 {
        readable.truncate(100);
    }
    format!("{readable}~{:016x}", fnv1a_64(name))
}

pub fn parse_manifest(bytes: &[u8]) -> Option<(String, String, Vec<String>)> {
    let mut out = Vec::new();
    let mut rest = bytes;
    while !rest.is_empty() {
        if rest.len() < 4 {
            return None;
        }
        let len = u32::from_le_bytes(rest[..4].try_into().ok()?) as usize;
        rest = &rest[4..];
        if rest.len() < len {
            return None;
        }
        let s = std::str::from_utf8(&rest[..len]).ok()?.to_string();
        out.push(s);
        rest = &rest[len..];
    }
    if out.len() < 2 {
        return None;
    }
    let blobs = out.split_off(2);
    Some((out[0].clone(), out[1].clone(), blobs))
}

pub fn build_manifest(name: &str, display: &str, blobs: &[&str]) -> Vec<u8> {
    let mut out = Vec::new();
    for s in [name, display].into_iter().chain(blobs.iter().copied()) {
        out.extend_from_slice(&(s.len() as u32).to_le_bytes());
        out.extend_from_slice(s.as_bytes());
    }
    out
}

pub fn parse_version_number(name: &str) -> Option<u64> {
    let digits = name.strip_prefix('v')?;
    if digits.is_empty() || digits.starts_with('0') || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

pub fn parse_rockstar_header_blob(bytes: &[u8]) -> (Option<u64>, Option<String>) {
    if bytes.len() < 40 {
        return (None, None);
    }
    let ts = u64::from_le_bytes(bytes[16..24].try_into().unwrap_or([0; 8]));
    let u16_slice: Vec<u16> = bytes[36..]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&w| w != 0)
        .collect();
    let title = String::from_utf16(&u16_slice)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    (if ts > 0 { Some(ts) } else { None }, title)
}

fn mtime_unix(path: &Path) -> i64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64)
}

pub fn legacy_backups_root_dir(data_dir: &Path) -> PathBuf {
    data_dir
        .parent()
        .unwrap_or(data_dir)
        .join("Nexus-Backups")
        .join("saves")
}

pub fn resolve_backups_root(data_dir: &Path, custom_backups_dir: Option<&str>) -> PathBuf {
    if let Some(custom) = custom_backups_dir.map(str::trim).filter(|s| !s.is_empty()) {
        PathBuf::from(custom).join("saves")
    } else {
        legacy_backups_root_dir(data_dir)
    }
}

pub fn scan_saves(effective_data_dir: &str, title_id: &str) -> SaveScanResult {
    let data_root = Path::new(effective_data_dir);
    let title_root = data_root.join(title_id);
    let saves_dir = title_root.join("saves");
    let storage_dir = title_root.join("storage");
    let storage_exists = storage_dir.is_dir();
    let storage_has_settings = storage_dir.join("settings").join("settings.xml").is_file();

    let mut issues = Vec::new();
    if !title_root.is_dir() {
        issues.push(format!(
            "Diretório de dados do título não encontrado: {}",
            title_root.display()
        ));
    }
    if !storage_exists {
        issues.push(
            "Pasta storage/ ausente! Sem storage/, o jogo pode ignorar saves e iniciar do zero."
                .to_string(),
        );
    }

    let mut containers = Vec::new();
    let mut total_quota_used_bytes = 0u64;
    let mut active_xuid = LARP_DEFAULT_XUID.to_string();
    let mut xuid_compatible = true;

    if saves_dir.is_dir() {
        if let Ok(xuid_entries) = fs::read_dir(&saves_dir) {
            for xentry in xuid_entries.flatten() {
                if !xentry.path().is_dir() {
                    continue;
                }
                let xuid = xentry.file_name().to_string_lossy().to_string();
                active_xuid = xuid.clone();
                if !xuid.eq_ignore_ascii_case(LARP_DEFAULT_XUID) {
                    xuid_compatible = false;
                    issues.push(format!(
                        "XUID '{xuid}' encontrado difere do XUID fixo do LARP ({LARP_DEFAULT_XUID})."
                    ));
                }
                if let Ok(scid_entries) = fs::read_dir(xentry.path()) {
                    for sentry in scid_entries.flatten() {
                        if !sentry.path().is_dir() {
                            continue;
                        }
                        let scid = sentry.file_name().to_string_lossy().to_string();
                        if let Ok(c_entries) = fs::read_dir(sentry.path()) {
                            for centry in c_entries.flatten() {
                                let cpath = centry.path();
                                if !cpath.is_dir() {
                                    continue;
                                }
                                let folder_name = centry.file_name().to_string_lossy().to_string();
                                if folder_name.ends_with(".gone") {
                                    continue;
                                }
                                let summary = inspect_container(&cpath, &folder_name, &scid, &xuid);
                                if summary.valid {
                                    total_quota_used_bytes =
                                        total_quota_used_bytes.saturating_add(summary.total_size_bytes);
                                }
                                containers.push(summary);
                            }
                        }
                    }
                }
            }
        }
    }

    containers.sort_by(|a, b| a.container_name.cmp(&b.container_name));

    let autosave = containers.iter().find(|c| c.valid && c.is_autosave);
    let newest_manual = containers
        .iter()
        .filter(|c| c.valid && c.is_manual_slot)
        .max_by_key(|c| c.manifest_modified_unix);

    let conflict_warning = match (autosave, newest_manual) {
        (Some(auto_c), Some(man_c))
            if auto_c.manifest_modified_unix > man_c.manifest_modified_unix =>
        {
            Some(SaveConflictWarning {
                autosave_folder: auto_c.folder_name.clone(),
                autosave_title: auto_c
                    .mission_title
                    .clone()
                    .unwrap_or_else(|| auto_c.container_name.clone()),
                autosave_mtime: auto_c.manifest_modified_unix,
                manual_folder: man_c.folder_name.clone(),
                manual_title: man_c
                    .mission_title
                    .clone()
                    .unwrap_or_else(|| man_c.container_name.clone()),
                manual_mtime: man_c.manifest_modified_unix,
                message: format!(
                    "O autosave '{}' ({}) tem data mais recente que o save manual '{}' ({}). O jogo carrega o autosave automaticamente se você clicar em Continuar.",
                    auto_c.container_name,
                    auto_c.mission_title.as_deref().unwrap_or("Prólogo"),
                    man_c.container_name,
                    man_c.mission_title.as_deref().unwrap_or("Slot"),
                ),
            })
        }
        _ => None,
    };

    SaveScanResult {
        effective_data_dir: effective_data_dir.to_string(),
        title_id: title_id.to_string(),
        xuid: active_xuid,
        xuid_compatible,
        storage_exists,
        storage_has_settings,
        total_quota_used_bytes,
        quota_limit_bytes: XGAME_SAVE_QUOTA_BYTES,
        containers,
        conflict_warning,
        issues,
    }
}

fn inspect_container(cpath: &Path, folder_name: &str, scid: &str, xuid: &str) -> SaveContainerSummary {
    let mut versions: Vec<(u64, PathBuf)> = fs::read_dir(cpath)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            parse_version_number(&n).map(|num| (num, e.path()))
        })
        .collect();
    versions.sort_by(|a, b| b.0.cmp(&a.0));

    for (num, vpath) in versions {
        let mf_path = vpath.join("manifest");
        let Ok(mf_bytes) = fs::read(&mf_path) else {
            continue;
        };
        let Some((cname, dname, blobs)) = parse_manifest(&mf_bytes) else {
            continue;
        };
        let expected = expected_container_folder(&cname);
        let mut issues = Vec::new();
        let hash_matches = folder_name.eq_ignore_ascii_case(&expected);
        if !hash_matches {
            issues.push(format!(
                "Nome/hash da pasta difere do esperado para '{cname}' (esperado '{expected}')."
            ));
        }

        let mut total_size = 0u64;
        let mut blobs_ok = true;
        for idx in 0..blobs.len() {
            let bpath = vpath.join(idx.to_string());
            if let Ok(meta) = fs::metadata(&bpath) {
                if meta.is_file() {
                    total_size = total_size.saturating_add(meta.len());
                } else {
                    blobs_ok = false;
                    issues.push(format!("Blob {idx} não é um arquivo regular."));
                }
            } else {
                blobs_ok = false;
                issues.push(format!("Blob {idx} ('{}') ausente.", blobs[idx]));
            }
        }

        let mut header_ts = None;
        let mut mission_title = None;
        if let Some(h_idx) = blobs.iter().position(|b| b == "Save Game Header") {
            if let Ok(hb) = fs::read(vpath.join(h_idx.to_string())) {
                let (ts, title) = parse_rockstar_header_blob(&hb);
                header_ts = ts;
                mission_title = title;
            }
        }

        let mut progress_percent = None;
        let mut slot_index = None;
        let mut schema_guid_hex = None;
        let mut asav_version = None;
        let mut asav_valid = false;

        if let Some(d_idx) = blobs.iter().position(|b| b == "Save Game Data") {
            if let Ok(mut f) = fs::File::open(vpath.join(d_idx.to_string())) {
                let mut hdr_buf = [0u8; 400];
                if let Ok(n) = f.read(&mut hdr_buf) {
                    let meta = parse_asav_header(&hdr_buf[..n]);
                    if !meta.valid_magic {
                        issues.push("Blob de dados não inicia com assinatura ASAV esperada.".to_string());
                    } else {
                        asav_valid = true;
                        asav_version = meta.version;
                        progress_percent = meta.progress_percent;
                        slot_index = meta.slot_index;
                        schema_guid_hex = meta.schema_guid_hex;
                    }
                }
            }
        }

        let is_autosave = cname.eq_ignore_ascii_case("SARC0015");
        let is_manual_slot = cname.starts_with("SARC") && !is_autosave;
        let structure_valid = issues.is_empty() && blobs_ok;
        let ids_compatible = xuid.eq_ignore_ascii_case(LARP_DEFAULT_XUID) && hash_matches;
        let schema_compatible = asav_valid && asav_version.unwrap_or(0) >= 1;

        return SaveContainerSummary {
            folder_name: folder_name.to_string(),
            container_name: cname,
            display_name: dname,
            scid: scid.to_string(),
            xuid: xuid.to_string(),
            active_version: format!("v{num}"),
            blob_count: blobs.len(),
            blob_names: blobs,
            total_size_bytes: total_size,
            manifest_modified_unix: mtime_unix(&mf_path),
            header_timestamp_unix: header_ts,
            mission_title,
            progress_percent,
            slot_index,
            schema_guid_hex,
            asav_version,
            valid: structure_valid,
            verification: SaveVerificationBreakdown {
                structure_valid,
                ids_compatible,
                schema_compatible,
                game_recognition_verified: false,
                gameplay_load_verified: false,
            },
            issues,
            is_autosave,
            is_manual_slot,
        };
    }

    SaveContainerSummary {
        folder_name: folder_name.to_string(),
        container_name: folder_name.to_string(),
        display_name: String::new(),
        scid: scid.to_string(),
        xuid: xuid.to_string(),
        active_version: "inválido".to_string(),
        blob_count: 0,
        blob_names: Vec::new(),
        total_size_bytes: 0,
        manifest_modified_unix: 0,
        header_timestamp_unix: None,
        mission_title: None,
        progress_percent: None,
        slot_index: None,
        schema_guid_hex: None,
        asav_version: None,
        valid: false,
        verification: SaveVerificationBreakdown {
            structure_valid: false,
            ids_compatible: false,
            schema_compatible: false,
            game_recognition_verified: false,
            gameplay_load_verified: false,
        },
        issues: vec!["Nenhuma versão v<N> com manifest válido encontrada.".to_string()],
        is_autosave: false,
        is_manual_slot: false,
    }
}

pub fn create_save_backup(
    effective_data_dir: &str,
    title_id: &str,
    larp_version: &str,
    reason: &str,
) -> AppResult<SaveBackupMetadata> {
    create_save_backup_at(effective_data_dir, None, title_id, larp_version, reason)
}

pub fn create_save_backup_at(
    effective_data_dir: &str,
    custom_backups_dir: Option<&str>,
    title_id: &str,
    larp_version: &str,
    reason: &str,
) -> AppResult<SaveBackupMetadata> {
    create_save_backup_with_progress(effective_data_dir, custom_backups_dir, title_id, larp_version, reason, |_| {})
}

pub fn create_save_backup_with_progress<F>(
    effective_data_dir: &str,
    custom_backups_dir: Option<&str>,
    title_id: &str,
    larp_version: &str,
    reason: &str,
    mut on_progress: F,
) -> AppResult<SaveBackupMetadata>
where
    F: FnMut(usize),
{
    let data_root = Path::new(effective_data_dir);
    let title_dir = data_root.join(title_id);
    if !title_dir.is_dir() {
        return Err(AppError::InvalidPath(format!(
            "Diretório do título não encontrado para backup: {}",
            title_dir.display()
        )));
    }

    let id = format!("backup-{}", Local::now().format("%Y%m%d-%H%M%S"));
    let backups_root = resolve_backups_root(data_root, custom_backups_dir);
    let backup_dir = backups_root.join(&id);
    let payload_dir = backup_dir.join(title_id);
    fs::create_dir_all(&payload_dir)?;

    let mut files_meta = Vec::new();
    let mut total_size = 0u64;
    let mut copied_so_far = 0usize;

    for sub in ["saves", "storage"] {
        let src_sub = title_dir.join(sub);
        if src_sub.is_dir() {
            let base_cnt = copied_so_far;
            let added = copy_dir_snapshot_live(&src_sub, &payload_dir.join(sub), |n| {
                on_progress(base_cnt + n);
            })?;
            copied_so_far += added;
        }
    }
    for single in ["settings.ini", "menu_style.ini", "crashes.log"] {
        let src_f = title_dir.join(single);
        if src_f.is_file() {
            let _ = fs::copy(&src_f, payload_dir.join(single));
            copied_so_far += 1;
            on_progress(copied_so_far);
        }
    }

    for entry in WalkDir::new(&payload_dir).into_iter().flatten() {
        if entry.file_type().is_file() {
            let rel = entry
                .path()
                .strip_prefix(&payload_dir)
                .unwrap_or(entry.path())
                .to_string_lossy()
                .to_string();
            let sz = entry.metadata().map_or(0, |m| m.len());
            let hash = sha256_file(entry.path())?;
            total_size = total_size.saturating_add(sz);
            files_meta.push(BackupFileEntry {
                relative_path: rel,
                size_bytes: sz,
                sha256: hash,
            });
        }
    }

    let meta = SaveBackupMetadata {
        id: id.clone(),
        created_at: Local::now().to_rfc3339(),
        reason: reason.to_string(),
        title_id: title_id.to_string(),
        larp_version: larp_version.to_string(),
        source_data_dir: effective_data_dir.to_string(),
        total_size_bytes: total_size,
        file_count: files_meta.len(),
        files: files_meta,
    };

    atomic_write_str(
        &backup_dir.join("backup-meta.json"),
        &serde_json::to_string_pretty(&meta)?,
    )?;

    append_operation_history(
        "backup",
        &format!("Backup criado ({reason})"),
        &format!("{id} — {} arquivo(s) em {}", meta.file_count, backups_root.display()),
        true,
    );

    Ok(meta)
}

pub fn prune_old_backups(backups_root: &Path, retention_count: u32) -> usize {
    if retention_count == 0 || !backups_root.is_dir() {
        return 0;
    }
    let mut managed = Vec::new();
    if let Ok(entries) = fs::read_dir(backups_root) {
        for e in entries.flatten() {
            let p = e.path();
            if !p.is_dir() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("backup-") && p.join("backup-meta.json").is_file() {
                let raw = fs::read_to_string(p.join("backup-meta.json")).unwrap_or_default();
                let created = serde_json::from_str::<SaveBackupMetadata>(&raw)
                    .map(|m| m.created_at)
                    .unwrap_or_else(|_| name.clone());
                managed.push((created, p));
            }
        }
    }
    managed.sort_by(|a, b| b.0.cmp(&a.0));
    let mut removed = 0usize;
    if managed.len() > retention_count as usize {
        for (_, p) in managed.into_iter().skip(retention_count as usize) {
            if fs::remove_dir_all(p).is_ok() {
                removed += 1;
            }
        }
    }
    removed
}

pub fn list_save_backups(effective_data_dir: &str) -> Vec<SaveBackupMetadata> {
    list_save_backups_at(effective_data_dir, None)
}

pub fn list_save_backups_at(
    effective_data_dir: &str,
    custom_backups_dir: Option<&str>,
) -> Vec<SaveBackupMetadata> {
    let data_root = Path::new(effective_data_dir);
    let primary = resolve_backups_root(data_root, custom_backups_dir);
    let legacy = legacy_backups_root_dir(data_root);
    let mut roots = vec![primary];
    if roots[0] != legacy {
        roots.push(legacy);
    }

    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for root in roots {
        if let Ok(entries) = fs::read_dir(root) {
            for e in entries.flatten() {
                let meta_path = e.path().join("backup-meta.json");
                if let Ok(raw) = fs::read_to_string(meta_path) {
                    if let Ok(m) = serde_json::from_str::<SaveBackupMetadata>(&raw) {
                        if seen.insert(m.id.clone()) {
                            out.push(m);
                        }
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    out
}

pub fn restore_save_backup(
    effective_data_dir: &str,
    title_id: &str,
    backup_id: &str,
    larp_version: &str,
) -> AppResult<SaveBackupMetadata> {
    restore_save_backup_at(effective_data_dir, None, title_id, backup_id, larp_version)
}

pub fn restore_save_backup_at(
    effective_data_dir: &str,
    custom_backups_dir: Option<&str>,
    title_id: &str,
    backup_id: &str,
    larp_version: &str,
) -> AppResult<SaveBackupMetadata> {
    let data_root = Path::new(effective_data_dir);
    let primary_root = resolve_backups_root(data_root, custom_backups_dir);
    let legacy_root = legacy_backups_root_dir(data_root);

    let chosen_root = if primary_root.join(backup_id).join(title_id).is_dir() {
        primary_root
    } else if legacy_root.join(backup_id).join(title_id).is_dir() {
        legacy_root
    } else {
        return Err(AppError::InvalidPath(format!(
            "Backup não encontrado: {backup_id}"
        )));
    };

    let backup_payload = chosen_root.join(backup_id).join(title_id);

    // Segurança obrigatória: nunca sobrescrever saves sem backup prévio.
    if data_root.join(title_id).is_dir() {
        let _ = create_save_backup_at(
            effective_data_dir,
            custom_backups_dir,
            title_id,
            larp_version,
            "pre-restore",
        )?;
    }

    let target_title = data_root.join(title_id);
    fs::create_dir_all(&target_title)?;

    for sub in ["saves", "storage"] {
        let src_sub = backup_payload.join(sub);
        let dst_sub = target_title.join(sub);
        if src_sub.is_dir() {
            if dst_sub.exists() {
                fs::remove_dir_all(&dst_sub)?;
            }
            copy_dir_recursive(&src_sub, &dst_sub)?;
        }
    }

    let meta_raw = fs::read_to_string(chosen_root.join(backup_id).join("backup-meta.json"))?;
    let meta: SaveBackupMetadata = serde_json::from_str(&meta_raw)?;
    append_operation_history(
        "restore",
        &format!("Backup restaurado: {backup_id}"),
        &format!("Restaurado para {}", target_title.display()),
        true,
    );
    Ok(meta)
}

pub fn check_saves_fingerprint(effective_data_dir: &str, title_id: &str) -> String {
    let saves_dir = Path::new(effective_data_dir).join(title_id).join("saves");
    if !saves_dir.is_dir() {
        return String::new();
    }
    let mut parts = Vec::new();
    for entry in WalkDir::new(&saves_dir).into_iter().flatten() {
        if entry.file_type().is_file() {
            let rel = entry
                .path()
                .strip_prefix(&saves_dir)
                .unwrap_or(entry.path())
                .to_string_lossy()
                .to_string();
            let sz = entry.metadata().map_or(0, |m| m.len());
            let mt = mtime_unix(entry.path());
            parts.push(format!("{rel}:{sz}:{mt}"));
        }
    }
    parts.sort();
    parts.join("|")
}

/// Arquiva o autosave `SARC0015` (mediante backup prévio) e atualiza o mtime do slot manual
/// escolhido, reproduzindo exatamente a recuperação segura da Fase 0.
pub fn prioritize_manual_slot(
    effective_data_dir: &str,
    custom_backups_dir: Option<&str>,
    title_id: &str,
    manual_folder_name: &str,
    larp_version: &str,
) -> AppResult<()> {
    let _bak = create_save_backup_at(
        effective_data_dir,
        custom_backups_dir,
        title_id,
        larp_version,
        "pre-prioritize-slot",
    )?;

    let scid_dir = Path::new(effective_data_dir)
        .join(title_id)
        .join("saves")
        .join(LARP_DEFAULT_XUID)
        .join("00000000-0000-0000-0000-00007952987a");

    let autosave_dir = scid_dir.join(expected_container_folder("SARC0015"));
    if autosave_dir.is_dir() {
        fs::remove_dir_all(&autosave_dir)?;
    }

    let manual_dir = scid_dir.join(manual_folder_name);
    if !manual_dir.is_dir() {
        return Err(AppError::InvalidPath(format!(
            "Slot manual não encontrado: {}",
            manual_dir.display()
        )));
    }

    let mut best_mf = None;
    let mut best_ver = 0u64;
    if let Ok(entries) = fs::read_dir(&manual_dir) {
        for e in entries.flatten() {
            if e.path().is_dir() {
                if let Some(vn) = parse_version_number(&e.file_name().to_string_lossy()) {
                    if vn > best_ver && e.path().join("manifest").is_file() {
                        best_ver = vn;
                        best_mf = Some(e.path().join("manifest"));
                    }
                }
            }
        }
    }
    if let Some(mf) = best_mf {
        let f = fs::OpenOptions::new().write(true).open(&mf)?;
        f.set_modified(SystemTime::now())?;
    }
    append_operation_history(
        "save",
        "Slot manual priorizado",
        &format!("Slot '{manual_folder_name}' priorizado após backup prévio."),
        true,
    );
    Ok(())
}

/// Importa save externo (pasta `v1` com `0`/`1`/`manifest`, pasta de container `SARC...~...`,
/// pasta `saves`/`7952987A`, ou arquivo `.zip`) sempre criando backup antes.
pub fn import_external_save(
    source_path: &str,
    effective_data_dir: &str,
    custom_backups_dir: Option<&str>,
    title_id: &str,
    larp_version: &str,
) -> AppResult<String> {
    let src = Path::new(source_path.trim());
    if !src.exists() {
        return Err(AppError::InvalidPath(format!(
            "Origem não encontrada: {}",
            src.display()
        )));
    }

    let data_root = Path::new(effective_data_dir);
    if data_root.join(title_id).is_dir() {
        let _ = create_save_backup_at(
            effective_data_dir,
            custom_backups_dir,
            title_id,
            larp_version,
            "pre-import",
        )?;
    }

    if src.is_file() && src.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")) {
        let stage = std::env::temp_dir().join(format!(
            "nexus-import-stage-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        crate::atomic::safe_extract_zip(src, &stage)?;
        let mut inner = stage.clone();
        let entries: Vec<_> = fs::read_dir(&stage)?.flatten().collect();
        if entries.len() == 1 && entries[0].path().is_dir() {
            inner = entries[0].path();
        }
        let res = import_from_directory(&inner, data_root, title_id);
        let _ = fs::remove_dir_all(&stage);
        return res;
    }

    if src.is_dir() {
        return import_from_directory(src, data_root, title_id);
    }

    Err(AppError::Validation(
        "Selecione uma pasta de save (ex.: v1 ou SARC0000~...) ou um arquivo .zip válido."
            .to_string(),
    ))
}

fn import_from_directory(src: &Path, data_root: &Path, title_id: &str) -> AppResult<String> {
    let scid_dir = data_root
        .join(title_id)
        .join("saves")
        .join(LARP_DEFAULT_XUID)
        .join("00000000-0000-0000-0000-00007952987a");
    fs::create_dir_all(&scid_dir)?;

    if src.join("manifest").is_file() {
        let mf_bytes = fs::read(src.join("manifest"))?;
        let (cname, _, blobs) = parse_manifest(&mf_bytes).ok_or_else(|| {
            AppError::Validation("Arquivo manifest inválido ou corrompido.".to_string())
        })?;
        for idx in 0..blobs.len() {
            if !src.join(idx.to_string()).is_file() {
                return Err(AppError::Validation(format!(
                    "Save incompleto: blob '{idx}' ({}) ausente na pasta selecionada.",
                    blobs[idx]
                )));
            }
        }
        let folder = expected_container_folder(&cname);
        let container_dir = scid_dir.join(&folder);
        if container_dir.exists() {
            fs::remove_dir_all(&container_dir)?;
        }
        let v1_dir = container_dir.join("v1");
        copy_dir_recursive(src, &v1_dir)?;
        if let Ok(f) = fs::OpenOptions::new().write(true).open(v1_dir.join("manifest")) {
            let _ = f.set_modified(SystemTime::now());
        }
        let msg = format!("Slot '{cname}' importado com sucesso em {folder}\\v1.");
        append_operation_history("save", "Save externo importado", &msg, true);
        return Ok(msg);
    }

    if src.join("saves").is_dir() {
        let target_title = data_root.join(title_id);
        copy_dir_recursive(&src.join("saves"), &target_title.join("saves"))?;
        if src.join("storage").is_dir() {
            copy_dir_recursive(&src.join("storage"), &target_title.join("storage"))?;
        }
        let msg = "Estrutura completa de saves/ (e storage/ se presente) importada.".to_string();
        append_operation_history("save", "Pacote saves/ importado", &msg, true);
        return Ok(msg);
    }

    let has_version = fs::read_dir(src)?
        .flatten()
        .any(|e| e.path().is_dir() && parse_version_number(&e.file_name().to_string_lossy()).is_some());
    if has_version {
        let mut versions: Vec<(u64, PathBuf)> = fs::read_dir(src)?
            .flatten()
            .filter(|e| e.path().is_dir())
            .filter_map(|e| {
                parse_version_number(&e.file_name().to_string_lossy()).map(|n| (n, e.path()))
            })
            .collect();
        versions.sort_by(|a, b| b.0.cmp(&a.0));
        for (_, vdir) in versions {
            if vdir.join("manifest").is_file() {
                return import_from_directory(&vdir, data_root, title_id);
            }
        }
    }

    Err(AppError::Validation(
        "A pasta selecionada não contém 'manifest' nem subpastas v<N> ou saves/ válidas."
            .to_string(),
    ))
}

pub fn export_saves_zip(
    effective_data_dir: &str,
    title_id: &str,
    dest_zip: &str,
) -> AppResult<usize> {
    let title_dir = Path::new(effective_data_dir).join(title_id);
    if !title_dir.is_dir() {
        return Err(AppError::InvalidPath(format!(
            "Pasta de saves não encontrada: {}",
            title_dir.display()
        )));
    }
    let out_file = fs::File::create(dest_zip.trim())?;
    let mut zw = zip::ZipWriter::new(out_file);
    let opts = SimpleFileOptions::default();
    let mut count = 0usize;

    for sub in ["saves", "storage"] {
        let sub_dir = title_dir.join(sub);
        if !sub_dir.is_dir() {
            continue;
        }
        for entry in WalkDir::new(&sub_dir).into_iter().flatten() {
            if entry.file_type().is_file() {
                let rel = entry
                    .path()
                    .strip_prefix(&title_dir)
                    .unwrap_or(entry.path())
                    .to_string_lossy()
                    .replace('\\', "/");
                zw.start_file(rel, opts)?;
                let data = fs::read(entry.path())?;
                zw.write_all(&data)?;
                count += 1;
            }
        }
    }
    zw.finish()?;
    Ok(count)
}

pub fn migrate_persistent_data_dir(
    current_data_dir: &str,
    new_data_dir: &str,
    title_id: &str,
) -> AppResult<usize> {
    let src_title = Path::new(current_data_dir.trim()).join(title_id);
    let dst_root = Path::new(new_data_dir.trim());
    fs::create_dir_all(dst_root)?;
    if src_title.is_dir() && src_title != dst_root.join(title_id) {
        copy_dir_recursive(&src_title, &dst_root.join(title_id))
    } else {
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_matches_real_larp_containers() {
        assert_eq!(expected_container_folder("SARC0000"), "SARC0000~f3a9b4e1a0576c96");
        assert_eq!(expected_container_folder("SARC0015"), "SARC0015~f3ad35e1a05a7da0");
        assert_eq!(expected_container_folder("Player"), "Player~333dc56ddffd8ea0");
        assert_eq!(
            expected_container_folder("SettingsProfileSettings"),
            "SettingsProfileSettings~0b4e25fca06268d0"
        );
    }

    #[test]
    fn manifest_roundtrip_and_version_validation() {
        let raw = build_manifest("SARC0000", "SARC0000", &["Save Game Data", "Save Game Header"]);
        assert_eq!(raw.len(), 62);
        let (name, disp, blobs) = parse_manifest(&raw).unwrap();
        assert_eq!(name, "SARC0000");
        assert_eq!(disp, "SARC0000");
        assert_eq!(blobs, vec!["Save Game Data", "Save Game Header"]);
        assert_eq!(parse_version_number("v1"), Some(1));
        assert_eq!(parse_version_number("v12"), Some(12));
        assert_eq!(parse_version_number("v01"), None);
        assert_eq!(parse_version_number("v0"), None);
    }

    #[test]
    fn decodes_asav_progress_slot_and_guid() {
        let mut buf = vec![0u8; 384];
        buf[0..4].copy_from_slice(b"ASAV");
        buf[4..8].copy_from_slice(&2u32.to_le_bytes());
        buf[8..12].copy_from_slice(&384u32.to_le_bytes());
        // Exact 2.97% float bytes observed at offset 344..348 in SARC0000 (7b143e40)
        buf[344..348].copy_from_slice(&[0x7b, 0x14, 0x3e, 0x40]);
        buf[348..352].copy_from_slice(&0u32.to_le_bytes());
        let guid = hex::decode("7bae148225e58d9d4b3eb1b2d2f50cad").unwrap();
        buf[368..384].copy_from_slice(&guid);

        let meta = parse_asav_header(&buf);
        assert!(meta.valid_magic);
        assert_eq!(meta.version, Some(2));
        assert_eq!(meta.header_size, Some(384));
        assert_eq!(meta.progress_percent, Some(2.97));
        assert_eq!(meta.slot_index, Some(0));
        assert_eq!(
            meta.schema_guid_hex.as_deref(),
            Some("7bae148225e58d9d4b3eb1b2d2f50cad")
        );
    }

    #[test]
    fn scan_and_backup_roundtrip_on_temp_copy() {
        let base = std::env::temp_dir().join(format!("nexus-saves-test-{}", std::process::id()));
        let data_dir = base.join("data");
        let scid = data_dir
            .join("7952987A")
            .join("saves")
            .join(LARP_DEFAULT_XUID)
            .join("00000000-0000-0000-0000-00007952987a");
        fs::create_dir_all(data_dir.join("7952987A").join("storage").join("settings")).unwrap();
        fs::write(
            data_dir
                .join("7952987A")
                .join("storage")
                .join("settings")
                .join("settings.xml"),
            "<settings/>",
        )
        .unwrap();

        let v1 = scid.join(expected_container_folder("SARC0000")).join("v1");
        fs::create_dir_all(&v1).unwrap();
        let mut asav = vec![0u8; 384];
        asav[0..4].copy_from_slice(b"ASAV");
        asav[4..8].copy_from_slice(&2u32.to_le_bytes());
        asav[344..348].copy_from_slice(&[0x7b, 0x14, 0x3e, 0x40]);
        fs::write(v1.join("0"), asav).unwrap();
        fs::write(v1.join("1"), vec![0u8; 64]).unwrap();
        fs::write(
            v1.join("manifest"),
            build_manifest("SARC0000", "SARC0000", &["Save Game Data", "Save Game Header"]),
        )
        .unwrap();

        let scan = scan_saves(&data_dir.to_string_lossy(), "7952987A");
        assert!(scan.storage_exists);
        assert_eq!(scan.containers.len(), 1);
        assert!(scan.containers[0].valid);
        assert_eq!(scan.containers[0].progress_percent, Some(2.97));
        assert!(!scan.containers[0].verification.gameplay_load_verified);

        let bak = create_save_backup(&data_dir.to_string_lossy(), "7952987A", "v1.2.3", "test").unwrap();
        assert!(bak.file_count >= 4);
        let list = list_save_backups(&data_dir.to_string_lossy());
        assert_eq!(list.len(), 1);

        let _ = fs::remove_dir_all(&base);
    }
}
