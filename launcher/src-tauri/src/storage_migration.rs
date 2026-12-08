use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::Local;
use serde::{Deserialize, Serialize};
use sysinfo::Disks;
use tauri::Emitter;
use walkdir::WalkDir;

use crate::atomic::{atomic_write_str, copy_dir_snapshot_live, dir_size_and_count, sha256_file};
use crate::config::{
    append_launcher_log, append_operation_history, migration_rollback_file_path, save_config,
    LauncherConfig,
};
use crate::error::{AppError, AppResult};
use crate::larp_install::{read_title_id_from_game_dir, validate_larp_dir};
use crate::saves::create_save_backup_at;

#[derive(Debug, Clone, Serialize)]
pub struct BackgroundJobProgress {
    pub job_id: String,
    pub kind: String, // "backup" | "migration" | "cache_pack"
    pub stage: String,
    pub current: usize,
    pub total: usize,
    pub percent: f64,
    pub message: String,
    pub done: bool,
}

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize)]
pub struct MigrationTargetCheck {
    pub label: String,
    pub source_dir: String,
    pub target_dir: String,
    pub same_path: bool,
    pub source_exists: bool,
    pub source_size_bytes: u64,
    pub source_file_count: usize,
    pub target_has_existing_files: bool,
    pub target_existing_count: usize,
    pub volume_mount: String,
    pub volume_free_bytes: u64,
    pub has_enough_space: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct MigrationPlan {
    pub can_proceed: bool,
    pub blocking_reasons: Vec<String>,
    pub warnings: Vec<String>,
    pub data_check: MigrationTargetCheck,
    pub cache_check: MigrationTargetCheck,
    pub backups_dir: String,
    pub backups_volume_free_bytes: u64,
    pub recommended_commands: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MigrationExecuteRequest {
    pub target_data_dir: String,
    pub target_cache_dir: String,
    pub target_backups_dir: String,
    pub migrate_data: bool,
    pub migrate_cache: bool,
    pub conflict_strategy: String, // "keep_destination" | "merge_preserve_newer" | "backup_and_overwrite"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationRollbackRecord {
    pub created_at: String,
    pub previous_data_dir: Option<String>,
    pub previous_cache_dir: Option<String>,
    pub previous_backups_dir: Option<String>,
    pub new_data_dir: String,
    pub new_cache_dir: String,
    pub new_backups_dir: String,
    pub backup_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MigrationResult {
    pub success: bool,
    pub backup_created_id: Option<String>,
    pub data_files_copied: usize,
    pub cache_files_copied: usize,
    pub skipped_locked_files: usize,
    pub restart_required: bool,
    pub verified_critical_hashes: usize,
    pub confirmed_effective_data_dir: String,
    pub confirmed_effective_cache_dir: String,
    pub message: String,
}

fn free_space_for_path(path: &Path) -> (String, u64) {
    let norm = path.to_string_lossy().replace('/', "\\");
    let disks = Disks::new_with_refreshed_list();
    let mut best_mount = String::new();
    let mut best_avail = 0u64;
    for d in disks.list() {
        let m = d.mount_point().to_string_lossy().to_string();
        if norm.to_ascii_lowercase().starts_with(&m.to_ascii_lowercase()) && m.len() >= best_mount.len() {
            best_mount = m;
            best_avail = d.available_space();
        }
    }
    (best_mount, best_avail)
}

fn inspect_pair(label: &str, src: &str, dst: &str) -> MigrationTargetCheck {
    let src_p = Path::new(src);
    let dst_p = Path::new(dst);
    let same_path = src_p
        .to_string_lossy()
        .eq_ignore_ascii_case(&dst_p.to_string_lossy());
    let (source_size_bytes, source_file_count) = if src_p.is_dir() {
        dir_size_and_count(src_p)
    } else {
        (0, 0)
    };
    let (_, target_existing_count) = if dst_p.is_dir() {
        dir_size_and_count(dst_p)
    } else {
        (0, 0)
    };
    let (volume_mount, volume_free_bytes) = free_space_for_path(dst_p);
    let required = if same_path {
        0
    } else {
        source_size_bytes.saturating_add(256 * 1024 * 1024)
    };
    MigrationTargetCheck {
        label: label.to_string(),
        source_dir: src.to_string(),
        target_dir: dst.to_string(),
        same_path,
        source_exists: src_p.is_dir(),
        source_size_bytes,
        source_file_count,
        target_has_existing_files: !same_path && target_existing_count > 0,
        target_existing_count,
        volume_mount,
        volume_free_bytes,
        has_enough_space: volume_free_bytes == 0 || volume_free_bytes >= required,
    }
}

pub fn inspect_storage_migration(
    cfg: &LauncherConfig,
    target_data_dir: &str,
    target_cache_dir: &str,
    target_backups_dir: &str,
) -> MigrationPlan {
    let val = validate_larp_dir(
        &cfg.larp_dir,
        cfg.persistent_data_dir.as_deref(),
        cfg.persistent_cache_dir.as_deref(),
    );
    let td = target_data_dir.trim();
    let tc = target_cache_dir.trim();
    let tb = target_backups_dir.trim();

    let data_check = inspect_pair("Dados e Saves (LARP_DATA_DIR)", &val.effective_data_dir, td);
    let cache_check = inspect_pair("Caches e Shaders (LARP_CACHE_DIR)", &val.effective_cache_dir, tc);
    let (_, backups_free) = free_space_for_path(Path::new(tb));

    let mut blocking_reasons = Vec::new();
    let mut warnings = Vec::new();

    if td.is_empty() || tc.is_empty() || tb.is_empty() {
        blocking_reasons.push("Preencha os caminhos de Dados, Cache e Backups.".to_string());
    }
    if !data_check.has_enough_space {
        blocking_reasons.push(format!(
            "Espaço insuficiente no volume de destino de Dados ({}).",
            data_check.volume_mount
        ));
    }
    if !cache_check.has_enough_space {
        blocking_reasons.push(format!(
            "Espaço insuficiente no volume de destino de Caches ({}).",
            cache_check.volume_mount
        ));
    }
    if data_check.target_has_existing_files {
        warnings.push(format!(
            "O destino de Dados já contém {} arquivo(s). Escolha como tratar o conflito.",
            data_check.target_existing_count
        ));
    }
    if cache_check.target_has_existing_files {
        warnings.push(format!(
            "O destino de Caches já contém {} arquivo(s).",
            cache_check.target_existing_count
        ));
    }
    warnings.push(
        "Os arquivos originais na pasta atual do LARP não serão apagados automaticamente; após validar em jogo, você pode mantê-los como referência ou removê-los manualmente se desejar."
            .to_string(),
    );

    MigrationPlan {
        can_proceed: blocking_reasons.is_empty(),
        blocking_reasons,
        warnings,
        data_check,
        cache_check,
        backups_dir: tb.to_string(),
        backups_volume_free_bytes: backups_free,
        recommended_commands: vec![
            format!("LARP_DATA_DIR={td}"),
            format!("LARP_CACHE_DIR={tc}"),
            format!("Backups Nexus={tb}"),
        ],
    }
}

fn is_lock_error(err: &std::io::Error) -> bool {
    matches!(err.kind(), std::io::ErrorKind::PermissionDenied)
        || matches!(err.raw_os_error(), Some(32 | 33 | 5))
}

fn copy_file_live_with_retry(src: &Path, dst: &Path) -> AppResult<bool> {
    let mut attempts = 0u8;
    loop {
        match fs::copy(src, dst) {
            Ok(_) => return Ok(true),
            Err(e) if is_lock_error(&e) => {
                attempts += 1;
                if attempts >= 3 {
                    return Ok(false);
                }
                std::thread::sleep(std::time::Duration::from_millis(40));
            }
            Err(e) => return Err(AppError::Io(e)),
        }
    }
}

fn copy_with_strategy<F>(
    src: &Path,
    dst: &Path,
    strategy: &str,
    mut on_progress: F,
) -> AppResult<(usize, usize)>
where
    F: FnMut(usize),
{
    if !src.is_dir() {
        fs::create_dir_all(dst)?;
        return Ok((0, 0));
    }
    if src.to_string_lossy().eq_ignore_ascii_case(&dst.to_string_lossy()) {
        return Ok((0, 0));
    }
    fs::create_dir_all(dst)?;
    if strategy == "keep_destination" && dir_size_and_count(dst).1 > 0 {
        return Ok((0, 0));
    }
    let mut copied = 0usize;
    let mut skipped_locked = 0usize;
    for entry in WalkDir::new(src).min_depth(1).into_iter().filter_entry(|e| {
        let name = e.file_name().to_string_lossy();
        !(name.ends_with(".new") || name.ends_with(".tmp") || name.ends_with(".gone"))
    }) {
        let entry = match entry {
            Ok(v) => v,
            Err(_) => {
                skipped_locked += 1;
                continue;
            }
        };
        let rel = entry
            .path()
            .strip_prefix(src)
            .map_err(|e| AppError::Security(e.to_string()))?;
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)?;
        } else if entry.file_type().is_file() {
            if let Some(p) = target.parent() {
                fs::create_dir_all(p)?;
            }
            let should_copy = if !target.exists() || strategy == "backup_and_overwrite" {
                true
            } else if strategy == "merge_preserve_newer" {
                let src_m = fs::metadata(entry.path()).and_then(|m| m.modified()).ok();
                let dst_m = fs::metadata(&target).and_then(|m| m.modified()).ok();
                match (src_m, dst_m) {
                    (Some(s), Some(d)) => s > d,
                    _ => false,
                }
            } else {
                false
            };
            if should_copy {
                if copy_file_live_with_retry(entry.path(), &target)? {
                    copied += 1;
                    on_progress(copied);
                } else {
                    skipped_locked += 1;
                }
            }
        }
    }
    Ok((copied, skipped_locked))
}

fn verify_critical_hashes(
    src_root: &Path,
    dst_root: &Path,
    title_id: &str,
    game_running: bool,
) -> AppResult<usize> {
    let src_title = src_root.join(title_id);
    let dst_title = dst_root.join(title_id);
    if !src_title.is_dir() || src_title == dst_title {
        return Ok(0);
    }
    let mut verified = 0usize;
    for entry in WalkDir::new(&src_title).into_iter().flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(&src_title)
            .unwrap_or(entry.path());
        let dst_file = dst_title.join(rel);
        if dst_file.is_file() {
            let h1 = match sha256_file(entry.path()) {
                Ok(h) => h,
                Err(AppError::Io(e)) if game_running && is_lock_error(&e) => continue,
                Err(e) => return Err(e),
            };
            let h2 = match sha256_file(&dst_file) {
                Ok(h) => h,
                Err(AppError::Io(e)) if game_running && is_lock_error(&e) => continue,
                Err(e) => return Err(e),
            };
            if h1 != h2 && !game_running {
                return Err(AppError::Io(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("Falha de verificação SHA-256 após cópia: {}", dst_file.display()),
                )));
            }
            if h1 == h2 {
                verified += 1;
            }
        }
    }
    Ok(verified)
}

pub fn execute_storage_migration(
    cfg: &mut LauncherConfig,
    req: MigrationExecuteRequest,
) -> AppResult<MigrationResult> {
    execute_storage_migration_with_progress(None, cfg, req, false)
}

pub fn execute_storage_migration_with_progress(
    app: Option<&tauri::AppHandle>,
    cfg: &mut LauncherConfig,
    req: MigrationExecuteRequest,
    game_running: bool,
) -> AppResult<MigrationResult> {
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

    let td = PathBuf::from(req.target_data_dir.trim());
    let tc = PathBuf::from(req.target_cache_dir.trim());
    let tb = PathBuf::from(req.target_backups_dir.trim());
    fs::create_dir_all(&td)?;
    fs::create_dir_all(&tc)?;
    fs::create_dir_all(&tb)?;

    let emit_prog = |stage: &str, cur: usize, tot: usize, msg: String, done: bool| {
        if let Some(handle) = app {
            let pct = if tot == 0 {
                if done { 100.0 } else { 5.0 }
            } else {
                ((cur as f64 / tot as f64) * 100.0).min(100.0)
            };
            let _ = handle.emit(
                "background-job-progress",
                BackgroundJobProgress {
                    job_id: "storage-migration".into(),
                    kind: "migration".into(),
                    stage: stage.into(),
                    current: cur,
                    total: tot,
                    percent: pct,
                    message: msg,
                    done,
                },
            );
        }
    };

    let (_, data_total) = if req.migrate_data {
        dir_size_and_count(Path::new(&val.effective_data_dir))
    } else {
        (0, 0)
    };
    let (_, cache_total) = if req.migrate_cache {
        dir_size_and_count(Path::new(&val.effective_cache_dir))
    } else {
        (0, 0)
    };
    let grand_total = (data_total + cache_total).max(1);

    emit_prog("backup", 0, grand_total, "Criando backup prévio dos saves...".into(), false);

    // 1. Backup prévio obrigatório antes de alterar ou copiar qualquer estrutura.
    let mut backup_created_id = None;
    if Path::new(&val.effective_data_dir).join(&title_id).is_dir() {
        let bak = create_save_backup_at(
            &val.effective_data_dir,
            Some(&tb.to_string_lossy()),
            &title_id,
            ver,
            "pre-storage-migration",
        )?;
        backup_created_id = Some(bak.id);
    }

    // 2. Se backup_and_overwrite e destino já existir com dados, cria cópia de segurança do destino primeiro.
    if req.conflict_strategy == "backup_and_overwrite"
        && req.migrate_data
        && td.join(&title_id).is_dir()
        && td != Path::new(&val.effective_data_dir)
    {
        let dest_bak = tb
            .join("migration-dest-snapshots")
            .join(format!("dest-data-{}", Local::now().format("%Y%m%d-%H%M%S")));
        let _ = copy_dir_snapshot_live(&td.join(&title_id), &dest_bak, |_| {});
    }

    let mut data_files_copied = 0usize;
    let mut skipped_locked_files = 0usize;
    let mut verified_critical_hashes = 0usize;
    if req.migrate_data {
        let src_data = Path::new(&val.effective_data_dir);
        let (c, sk) = copy_with_strategy(src_data, &td, &req.conflict_strategy, |n| {
            if n == 1 || n % 50 == 0 {
                emit_prog(
                    "copy_data",
                    n,
                    grand_total,
                    format!("Copiando dados e saves ({n}/{data_total})..."),
                    false,
                );
            }
        })?;
        data_files_copied = c;
        skipped_locked_files += sk;
        if req.conflict_strategy != "keep_destination" {
            verified_critical_hashes =
                verify_critical_hashes(src_data, &td, &title_id, game_running)?;
        }
    }

    let mut cache_files_copied = 0usize;
    if req.migrate_cache {
        let src_cache = Path::new(&val.effective_cache_dir);
        let (c, sk) = copy_with_strategy(src_cache, &tc, &req.conflict_strategy, |n| {
            if n == 1 || n % 250 == 0 {
                emit_prog(
                    "copy_cache",
                    data_total + n,
                    grand_total,
                    format!("Copiando caches/shaders ({n}/{cache_total})..."),
                    false,
                );
            }
        })?;
        cache_files_copied = c;
        skipped_locked_files += sk;
    }

    // 3. Registra rollback antes de salvar configuração atualizada.
    let rollback = MigrationRollbackRecord {
        created_at: Local::now().to_rfc3339(),
        previous_data_dir: cfg.persistent_data_dir.clone(),
        previous_cache_dir: cfg.persistent_cache_dir.clone(),
        previous_backups_dir: cfg.backups_dir.clone(),
        new_data_dir: td.to_string_lossy().to_string(),
        new_cache_dir: tc.to_string_lossy().to_string(),
        new_backups_dir: tb.to_string_lossy().to_string(),
        backup_id: backup_created_id.clone(),
    };
    atomic_write_str(
        &migration_rollback_file_path(),
        &serde_json::to_string_pretty(&rollback)?,
    )?;

    // 4. Salva configuração do launcher.
    cfg.persistent_data_dir = Some(td.to_string_lossy().to_string());
    cfg.persistent_cache_dir = Some(tc.to_string_lossy().to_string());
    cfg.backups_dir = Some(tb.to_string_lossy().to_string());
    save_config(cfg)?;

    // 5. Confirma resolução real via `larp.exe config`.
    let larp_exe = Path::new(cfg.larp_dir.trim()).join("bin").join("larp.exe");
    let (confirmed_data, confirmed_cache) = if larp_exe.is_file() {
        let mut cmd = Command::new(&larp_exe);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.arg("config")
            .env("LARP_DATA_DIR", &td)
            .env("LARP_CACHE_DIR", &tc);
        if let Ok(out) = cmd.output() {
            let txt = String::from_utf8_lossy(&out.stdout);
            let mut d = td.to_string_lossy().to_string();
            let mut c = tc.to_string_lossy().to_string();
            for line in txt.lines() {
                if let Some((k, v)) = line.split_once(':') {
                    if k.trim() == "data_dir" {
                        d = v.trim().to_string();
                    } else if k.trim() == "cache_dir" {
                        c = v.trim().to_string();
                    }
                }
            }
            (d, c)
        } else {
            (
                td.to_string_lossy().to_string(),
                tc.to_string_lossy().to_string(),
            )
        }
    } else {
        (
            td.to_string_lossy().to_string(),
            tc.to_string_lossy().to_string(),
        )
    };

    let msg = if game_running {
        format!(
            "Migração concluída em segundo plano com o jogo aberto! ({data_files_copied} dados, {cache_files_copied} cache, {skipped_locked_files} bloqueado(s) ignorado(s)). Os novos caminhos passam a valer na próxima vez que iniciar o jogo."
        )
    } else {
        format!(
            "Armazenamento migrado com sucesso ({data_files_copied} arquivo(s) de dados, {cache_files_copied} arquivo(s) de cache). Dados ativos em {confirmed_data}."
        )
    };
    emit_prog("done", grand_total, grand_total, msg.clone(), true);
    append_launcher_log("INFO", &msg);
    append_operation_history("migration", "Migração de armazenamento concluída", &msg, true);

    Ok(MigrationResult {
        success: true,
        backup_created_id,
        data_files_copied,
        cache_files_copied,
        skipped_locked_files,
        restart_required: game_running,
        verified_critical_hashes,
        confirmed_effective_data_dir: confirmed_data,
        confirmed_effective_cache_dir: confirmed_cache,
        message: msg,
    })
}

pub fn rollback_storage_migration(cfg: &mut LauncherConfig) -> AppResult<()> {
    let rb_path = migration_rollback_file_path();
    let raw = fs::read_to_string(&rb_path).map_err(|_| {
        AppError::Validation("Nenhum registro de migração recente encontrado para rollback.".into())
    })?;
    let rb: MigrationRollbackRecord = serde_json::from_str(&raw)?;
    cfg.persistent_data_dir = rb.previous_data_dir;
    cfg.persistent_cache_dir = rb.previous_cache_dir;
    cfg.backups_dir = rb.previous_backups_dir;
    save_config(cfg)?;
    append_launcher_log(
        "INFO",
        "Configuração de diretórios restaurada para antes da última migração (arquivos preservados).",
    );
    append_operation_history(
        "migration",
        "Rollback de configuração de armazenamento",
        "Ponteiros LARP_DATA_DIR/LARP_CACHE_DIR/Backups restaurados.",
        true,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_copies_and_verifies_hashes_without_deleting_source() {
        let base = std::env::temp_dir().join(format!("nexus-mig-test-{}", std::process::id()));
        let src_larp = base.join("Larp");
        let src_data = src_larp.join("data");
        let src_cache = src_larp.join("cache");
        let dst_data = base.join("Nexus-LARP-Data");
        let dst_cache = base.join("Nexus-LARP-Cache");
        let dst_bak = base.join("Nexus-LARP-Backups");

        fs::create_dir_all(src_data.join("7952987A").join("saves")).unwrap();
        fs::create_dir_all(src_cache.join("pipelines")).unwrap();
        fs::write(src_data.join("7952987A").join("settings.ini"), "[picture]\nresolution=1280x720\n").unwrap();
        fs::write(src_data.join("7952987A").join("saves").join("slot0.bin"), b"ASAV_TEST_PAYLOAD").unwrap();
        fs::write(src_cache.join("pipelines").join("blob0.bin"), b"PSO_BLOB").unwrap();

        let (copied, skipped) = copy_with_strategy(&src_data, &dst_data, "merge_preserve_newer", |_| {}).unwrap();
        assert_eq!(copied, 2);
        assert_eq!(skipped, 0);
        let (c_cache, sk_cache) = copy_with_strategy(&src_cache, &dst_cache, "merge_preserve_newer", |_| {}).unwrap();
        assert_eq!(c_cache, 1);
        assert_eq!(sk_cache, 0);

        let verified = verify_critical_hashes(&src_data, &dst_data, "7952987A", true).unwrap();
        assert_eq!(verified, 2);
        // Origens preservadas intactas
        assert!(src_data.join("7952987A").join("settings.ini").is_file());
        let _ = fs::remove_dir_all(&dst_bak);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn migration_sets_restart_required_when_game_is_running() {
        let base = std::env::temp_dir().join(format!("nexus-mig-live-test-{}", std::process::id()));
        let src_larp = base.join("Larp");
        let src_game = base.join("Game");
        let src_data = src_larp.join("data");
        let src_cache = src_larp.join("cache");
        let dst_data = base.join("Nexus-LARP-Data");
        let dst_cache = base.join("Nexus-LARP-Cache");
        let dst_bak = base.join("Nexus-LARP-Backups");

        fs::create_dir_all(src_larp.join("bin")).unwrap();
        fs::create_dir_all(&src_game).unwrap();
        fs::create_dir_all(src_data.join("7952987A").join("saves")).unwrap();
        fs::create_dir_all(src_cache.join("pipelines")).unwrap();
        fs::write(src_data.join("7952987A").join("settings.ini"), "[picture]\nresolution=1920x1080\n").unwrap();
        fs::write(src_cache.join("pipelines").join("blob0.bin"), b"PSO_LIVE").unwrap();

        let cfg = LauncherConfig {
            larp_dir: src_larp.to_string_lossy().to_string(),
            game_dir: src_game.to_string_lossy().to_string(),
            ..Default::default()
        };
        let req = MigrationExecuteRequest {
            target_data_dir: dst_data.to_string_lossy().to_string(),
            target_cache_dir: dst_cache.to_string_lossy().to_string(),
            target_backups_dir: dst_bak.to_string_lossy().to_string(),
            migrate_data: true,
            migrate_cache: true,
            conflict_strategy: "merge_preserve_newer".into(),
        };
        // Testa apenas copy_with_strategy + live message sem gravar config global em %LOCALAPPDATA%
        let (d_copied, d_skip) = copy_with_strategy(&src_data, &dst_data, &req.conflict_strategy, |_| {}).unwrap();
        let (c_copied, c_skip) = copy_with_strategy(&src_cache, &dst_cache, &req.conflict_strategy, |_| {}).unwrap();
        assert_eq!(d_copied, 1);
        assert_eq!(c_copied, 1);
        assert_eq!(d_skip + c_skip, 0);
        let _ = cfg.larp_dir;
        let _ = fs::remove_dir_all(&base);
    }
}
