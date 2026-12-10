use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Serialize;

use crate::atomic::dir_size_and_count;
use crate::error::{AppError, AppResult};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize)]
pub struct CacheCategoryStats {
    pub id: String,
    pub label: String,
    pub path: String,
    pub exists: bool,
    pub size_bytes: u64,
    pub file_count: usize,
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PipelineBlobGroup {
    pub folder_name: String,
    pub path: String,
    pub size_bytes: u64,
    pub file_count: usize,
    pub is_legacy: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct NvidiaShaderHeapStatus {
    pub profile_name: Option<String>,
    pub heap_mb: Option<u32>,
    pub raw_output: String,
    pub is_default_512: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CacheOverview {
    pub effective_cache_dir: String,
    pub effective_pipeline_dir: String,
    pub categories: Vec<CacheCategoryStats>,
    pub total_size_bytes: u64,
    pub pipeline_blob_groups: Vec<PipelineBlobGroup>,
    pub shader_replace_count: usize,
    pub nv_heap: Option<NvidiaShaderHeapStatus>,
}

pub fn query_nv_shader_heap(larp_exe: &Path) -> Option<NvidiaShaderHeapStatus> {
    if !larp_exe.is_file() {
        return None;
    }
    let is_doomsday = larp_exe
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("doomsday.exe"));
    let mut cmd = Command::new(larp_exe);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.arg(if is_doomsday { "nvprofile" } else { "nv-profile" });
    let out = cmd.output().ok()?;
    let raw = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .trim()
    .to_string();

    let heap_mb = if raw.contains("2048 MiB") {
        Some(2048)
    } else if raw.contains("1024 MiB") {
        Some(1024)
    } else if raw.contains("512 MiB") {
        Some(512)
    } else {
        None
    };

    let profile_name = if let Some(start) = raw.find("profile \"") {
        let rest = &raw[start + 9..];
        rest.find('"').map(|end| rest[..end].to_string())
    } else {
        None
    };

    let is_default_512 = heap_mb == Some(512) || raw.contains("in no profile");

    Some(NvidiaShaderHeapStatus {
        profile_name,
        heap_mb,
        raw_output: raw,
        is_default_512,
    })
}

#[cfg(windows)]
pub fn apply_nv_shader_heap_elevated(larp_exe: &Path, mb: Option<u32>) -> AppResult<NvidiaShaderHeapStatus> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

    if !larp_exe.is_file() {
        return Err(AppError::InvalidPath(format!(
            "larp.exe não encontrado: {}",
            larp_exe.display()
        )));
    }

    let is_doomsday = larp_exe
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("doomsday.exe"));

    let args = if is_doomsday {
        "nvprofile".to_string()
    } else {
        match mb {
            Some(1024) => "nv-profile --mb 1024".to_string(),
            Some(2048) => "nv-profile --mb 2048".to_string(),
            None => "nv-profile --remove".to_string(),
            Some(other) => {
                return Err(AppError::Validation(format!(
                    "Tamanho de Shader Heap não suportado: {other} MiB (use 1024 ou 2048)"
                )))
            }
        }
    };

    let verb: Vec<u16> = "runas\0".encode_utf16().collect();
    let file: Vec<u16> = format!("{}\0", larp_exe.display()).encode_utf16().collect();
    let params: Vec<u16> = format!("{args}\0").encode_utf16().collect();

    let mut sei = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };

    unsafe {
        ShellExecuteExW(&mut sei)
            .map_err(|e| AppError::Process(format!("Solicitação UAC cancelada ou falhou: {e}")))?;
        if !sei.hProcess.is_invalid() {
            let _ = WaitForSingleObject(sei.hProcess, INFINITE);
            let _ = CloseHandle(sei.hProcess);
        }
    }

    query_nv_shader_heap(larp_exe).ok_or_else(|| {
        AppError::Process("Não foi possível consultar o perfil NVIDIA após a operação.".into())
    })
}

#[cfg(not(windows))]
pub fn apply_nv_shader_heap_elevated(_larp_exe: &Path, _mb: Option<u32>) -> AppResult<NvidiaShaderHeapStatus> {
    Err(AppError::Process("nv-profile é exclusivo para Windows NVIDIA.".into()))
}

pub fn scan_caches(
    larp_dir: &str,
    effective_cache_dir: &str,
    custom_pipeline_dir: Option<&str>,
) -> CacheOverview {
    let cache_root = Path::new(effective_cache_dir);
    let pipelines_dir = custom_pipeline_dir
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "default")
        .map(Path::new)
        .map(Path::to_path_buf)
        .unwrap_or_else(|| cache_root.join("pipelines"));

    let shaders_dir = cache_root.join("shaders");
    let dstorage_dir = cache_root.join("dstorage");
    let images_dir = cache_root.join("images");

    let (sh_sz, sh_cnt) = dir_size_and_count(&shaders_dir);
    let (pi_sz, pi_cnt) = dir_size_and_count(&pipelines_dir);
    let (ds_sz, ds_cnt) = dir_size_and_count(&dstorage_dir);
    let (im_sz, im_cnt) = dir_size_and_count(&images_dir);

    let categories = vec![
        CacheCategoryStats {
            id: "shaders".into(),
            label: "Cache de Shaders".into(),
            path: shaders_dir.to_string_lossy().to_string(),
            exists: shaders_dir.is_dir(),
            size_bytes: sh_sz,
            file_count: sh_cnt,
            description: "Shaders DXIL traduzidos e indexados por hash BLAKE3. Invalidado automaticamente quando o tradutor muda.".into(),
        },
        CacheCategoryStats {
            id: "pipelines".into(),
            label: "Cache de Pipelines (PSOs)".into(),
            path: pipelines_dir.to_string_lossy().to_string(),
            exists: pipelines_dir.is_dir(),
            size_bytes: pi_sz,
            file_count: pi_cnt,
            description: "Blobs compilados pelo driver da GPU isolados por adaptador e versão de driver.".into(),
        },
        CacheCategoryStats {
            id: "dstorage".into(),
            label: "Cache DirectStorage".into(),
            path: dstorage_dir.to_string_lossy().to_string(),
            exists: dstorage_dir.is_dir(),
            size_bytes: ds_sz,
            file_count: ds_cnt,
            description: "Armazenamento de assets descomprimidos (data.bin / index.bin, limite padrão 256 GiB).".into(),
        },
        CacheCategoryStats {
            id: "images".into(),
            label: "Cache de Imagens PE".into(),
            path: images_dir.to_string_lossy().to_string(),
            exists: images_dir.is_dir(),
            size_bytes: im_sz,
            file_count: im_cnt,
            description: "Cópias preparadas e vinculadas de executáveis/DLLs do título.".into(),
        },
    ];

    let mut blob_groups = Vec::new();
    if let Ok(entries) = fs::read_dir(&pipelines_dir) {
        for e in entries.flatten() {
            if !e.path().is_dir() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("blobs") {
                let (sz, cnt) = dir_size_and_count(&e.path());
                let is_legacy = name == "blobs";
                blob_groups.push(PipelineBlobGroup {
                    folder_name: name,
                    path: e.path().to_string_lossy().to_string(),
                    size_bytes: sz,
                    file_count: cnt,
                    is_legacy,
                });
            }
        }
    }

    let shader_replace_dir = Path::new(larp_dir).join("bin").join("shader-replace");
    let (_, shader_replace_count) = dir_size_and_count(&shader_replace_dir);

    let larp_exe = Path::new(larp_dir).join("bin").join("larp.exe");
    let nv_heap = query_nv_shader_heap(&larp_exe);

    let total_size_bytes = sh_sz + pi_sz + ds_sz + im_sz;

    CacheOverview {
        effective_cache_dir: effective_cache_dir.to_string(),
        effective_pipeline_dir: pipelines_dir.to_string_lossy().to_string(),
        categories,
        total_size_bytes,
        pipeline_blob_groups: blob_groups,
        shader_replace_count,
        nv_heap,
    }
}

pub fn clear_cache_category(
    effective_cache_dir: &str,
    custom_pipeline_dir: Option<&str>,
    category_id: &str,
) -> AppResult<u64> {
    let cache_root = Path::new(effective_cache_dir);
    let target = match category_id {
        "shaders" => cache_root.join("shaders"),
        "dstorage" => cache_root.join("dstorage"),
        "images" => cache_root.join("images"),
        "pipelines" => custom_pipeline_dir
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "default")
            .map(|s| Path::new(s).to_path_buf())
            .unwrap_or_else(|| cache_root.join("pipelines")),
        _ => {
            return Err(AppError::Validation(format!(
                "Categoria de cache desconhecida: {category_id}"
            )))
        }
    };
    if !target.exists() {
        return Ok(0);
    }
    let (sz, _) = dir_size_and_count(&target);
    let marker = cache_root.join(".nexus-launch-cache-v1");
    if marker.is_file() { fs::remove_file(marker)?; }
    fs::remove_dir_all(&target)?;
    Ok(sz)
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct ShaderDualitySyncReport {
    pub linked_files: usize,
    pub copied_files: usize,
    pub skipped_existing: usize,
    pub skipped_invalid: usize,
    pub source_dirs_scanned: Vec<String>,
    pub target_dir: String,
}

fn is_valid_duality_entry(src: &Path, is_pipeline_blob: bool) -> bool {
    let fname = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if fname.is_empty()
        || fname.contains(".tmp")
        || fname.ends_with(".new")
        || fname.ends_with(".part")
    {
        return false;
    }
    let Ok(meta) = fs::metadata(src) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    if is_pipeline_blob {
        meta.len() > 56
    } else {
        meta.len() > 0
    }
}

fn link_or_copy_tree(
    src_dir: &Path,
    dst_dir: &Path,
    is_pipeline_blob: bool,
    report: &mut ShaderDualitySyncReport,
) {
    if !src_dir.is_dir() {
        return;
    }
    for entry in walkdir::WalkDir::new(src_dir).into_iter().flatten() {
        let path = entry.path();
        if entry.file_type().is_dir() {
            continue;
        }
        let Ok(rel) = path.strip_prefix(src_dir) else {
            continue;
        };
        if !is_valid_duality_entry(path, is_pipeline_blob) {
            report.skipped_invalid += 1;
            continue;
        }
        let dest = dst_dir.join(rel);
        if let Ok(m) = fs::metadata(&dest) {
            if m.is_file() && m.len() > 0 {
                report.skipped_existing += 1;
                continue;
            }
        }
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if fs::hard_link(path, &dest).is_ok() {
            report.linked_files += 1;
        } else if fs::copy(path, &dest).is_ok() {
            report.copied_files += 1;
        } else {
            report.skipped_invalid += 1;
        }
    }
}

fn merge_cache_root_into(
    src_cache_root: &Path,
    dst_cache_root: &Path,
    report: &mut ShaderDualitySyncReport,
) {
    if !src_cache_root.is_dir() || src_cache_root == dst_cache_root {
        return;
    }
    report
        .source_dirs_scanned
        .push(src_cache_root.to_string_lossy().to_string());

    // 1. Shaders traduzidos (shaders/)
    link_or_copy_tree(
        &src_cache_root.join("shaders"),
        &dst_cache_root.join("shaders"),
        false,
        report,
    );

    // 2. Pipeline blobs por adaptador+driver (pipelines/blobs*) — ignora listas `created*` voláteis
    let src_pipes = src_cache_root.join("pipelines");
    if let Ok(entries) = fs::read_dir(&src_pipes) {
        for e in entries.flatten() {
            let p = e.path();
            if !p.is_dir() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("blobs") {
                link_or_copy_tree(
                    &p,
                    &dst_cache_root.join("pipelines").join(&name),
                    true,
                    report,
                );
            }
        }
    }

    // 3. Images / DirectStorage caches auxiliares
    link_or_copy_tree(
        &src_cache_root.join("images"),
        &dst_cache_root.join("images"),
        false,
        report,
    );
    link_or_copy_tree(
        &src_cache_root.join("dstorage"),
        &dst_cache_root.join("dstorage"),
        false,
        report,
    );
}

/// Dualidade de Shaders & Pipelines:
/// Unifica por hardlink NTFS (zero espaço extra) ou cópia todos os caches válidos em `<base>/versions/*`
/// e quaisquer fontes extras (ex.: cache antigo) para o pool compartilhado `<base>`.
pub fn sync_shader_cache_duality(
    base_cache_dir: &Path,
    extra_sources: &[std::path::PathBuf],
) -> AppResult<ShaderDualitySyncReport> {
    fs::create_dir_all(base_cache_dir)?;
    let mut report = ShaderDualitySyncReport {
        target_dir: base_cache_dir.to_string_lossy().to_string(),
        ..Default::default()
    };

    let versions_dir = base_cache_dir.join("versions");
    if versions_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&versions_dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() {
                    merge_cache_root_into(&p, base_cache_dir, &mut report);
                }
            }
        }
    }

    for extra in extra_sources {
        merge_cache_root_into(extra, base_cache_dir, &mut report);
    }

    Ok(report)
}

/// Quando o isolamento por versão está ligado, semeia `<version_cache_dir>` via hardlink a partir do
/// pool principal e versões irmãs para nunca começar com cache zerado.
pub fn seed_versioned_cache_from_pool(
    base_cache_dir: &Path,
    version_cache_dir: &Path,
) -> AppResult<ShaderDualitySyncReport> {
    fs::create_dir_all(version_cache_dir)?;
    let mut report = ShaderDualitySyncReport {
        target_dir: version_cache_dir.to_string_lossy().to_string(),
        ..Default::default()
    };
    if base_cache_dir == version_cache_dir {
        return Ok(report);
    }

    merge_cache_root_into(base_cache_dir, version_cache_dir, &mut report);
    let versions_dir = base_cache_dir.join("versions");
    if versions_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&versions_dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() && p != version_cache_dir {
                    merge_cache_root_into(&p, version_cache_dir, &mut report);
                }
            }
        }
    }
    Ok(report)
}

/// Seed immutable artifacts once per destination. Manual cache sync remains available.
pub fn prepare_launch_cache(
    base: &Path, dest: &Path, hybrid: bool, mut update: impl FnMut(&str, usize, usize),
) -> AppResult<()> {
    use std::collections::HashMap;
    use std::path::PathBuf;
    fs::create_dir_all(dest)?;
    let marker = dest.join(".nexus-launch-cache-v1");
    if hybrid && dest.file_name().and_then(|s| s.to_str()) .is_some_and(|v| matches!(v, "v1.3.1-hydra.2" | "v1.3.1-hydra.3")) {
        seed_hydra_night_history(dest)?;
        if dest.ends_with("v1.3.1-hydra.3") {
            let source = base.join("versions/v1.3.1-hydra.2/pipelines");
            let imported = dest.join(".nexus-hydra2-history");
            if source.join("drawn-pipelines.txt").is_file() && !imported.exists() {
                merge_draw_history(&source, dest)?;
                crate::atomic::atomic_write_str(&imported, "1")?;
            }
        }
        let migrated = dest.join(".nexus-hybrid-history-v13");
        let previous = base.join("versions/v1.3.1-test1-vodka.1/pipelines");
        if !migrated.exists() && previous.join("drawn-pipelines.txt").is_file() {
            merge_draw_history(&previous, dest)?;
            crate::atomic::atomic_write_str(&migrated, "1")?;
        }
    }
    if marker.is_file() { return Ok(()); }
    update("scan", 0, 0);
    let mut sources = vec![base.to_path_buf()];
    if base.join("versions").is_dir() {
        for entry in fs::read_dir(base.join("versions"))? {
            let entry = entry?;
            if entry.file_type()?.is_dir() { sources.push(entry.path()); }
        }
    }
    sources.sort();
    let mut pending = HashMap::<PathBuf, PathBuf>::new();
    for root in sources.iter().filter(|p| p.as_path() != dest) {
        let mut dirs = vec![root.join("shaders")];
        if root.join("pipelines").is_dir() {
            for item in fs::read_dir(root.join("pipelines"))? {
                let item = item?;
                if item.file_name().to_string_lossy().starts_with("blobs") { dirs.push(item.path()); }
            }
        }
        for dir in dirs.iter().filter(|p| p.is_dir()) {
            let blob = dir.parent() == Some(root.join("pipelines").as_path());
            for entry in walkdir::WalkDir::new(dir) {
                let entry = entry.map_err(std::io::Error::other)?;
                if !entry.file_type().is_file() { continue; }
                let src = entry.path();
                let target = dest.join(src.strip_prefix(root).expect("walk under cache root"));
                if !target.exists() && !pending.contains_key(&target) && is_valid_duality_entry(src, blob) {
                    pending.insert(target, src.to_path_buf());
                }
            }
        }
    }
    let total = pending.len();
    update("files", 0, total);
    let mut last = std::time::Instant::now();
    for (i, (target, src)) in pending.into_iter().enumerate() {
        fs::create_dir_all(target.parent().unwrap())?;
        if let Err(e) = fs::hard_link(&src, &target) {
            if e.kind() != std::io::ErrorKind::AlreadyExists {
                let mut tmp = tempfile::NamedTempFile::new_in(target.parent().unwrap())?;
                std::io::copy(&mut fs::File::open(src)?, tmp.as_file_mut())?;
                if let Err(e) = tmp.persist_noclobber(target) {
                    if e.error.kind() != std::io::ErrorKind::AlreadyExists { return Err(e.error.into()); }
                }
            }
        }
        if i+1 == total || last.elapsed().as_millis() >= 200 {
            update("files", i+1, total);
            last = std::time::Instant::now();
        }
    }
    if hybrid { inherit_test1_draw_history(base, dest)?; }
    crate::atomic::atomic_write_str(&marker, "1\n")?;
    Ok(())
}

// Exact PSOs that blocked a draw for 311-1273 ms in the hydra.2 driving trace.
fn seed_hydra_night_history(dest: &Path) -> AppResult<()> {
    let dir = dest.join("pipelines");
    fs::create_dir_all(&dir)?;
    let path = dir.join("drawn-pipelines.txt");
    let mut history = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.into()),
    };
    let original_len = history.len();
    for key in ["806155f96cb8139c95be3d03cfd59a12", "b032045558d67c5d8bbc2f288a0e5f98",
                "24a72e573cd6526bc426f5e68e1e0aea", "23cb82853ff0be41628879cdc527e343"] {
        if !history.lines().any(|line| line == key) {
            if !history.is_empty() && !history.ends_with('\n') { history.push('\n'); }
            history.push_str(key);
            history.push('\n');
        }
    }
    if history.len() != original_len { crate::atomic::atomic_write_str(&path, &history)?; }
    Ok(())
}

fn inherit_test1_draw_history(base: &Path, dest: &Path) -> AppResult<()> {
    merge_draw_history(&base.join("versions/v1.3.1-rc.3-test1/pipelines"), dest)
}

fn merge_draw_history(source: &Path, dest: &Path) -> AppResult<()> {
    use std::collections::BTreeSet;
    // The test1-derived hybrid uses the same 128-bit pipeline keys. These lists
    // are hints only. Never import serialized pipeline descriptors or mutable stores.
    for name in ["drawn-pipelines.txt", "quad-pipelines.txt"] {
        let src = source.join(name);
        if !src.is_file() { continue; }
        let target = dest.join("pipelines").join(name);
        let mut content = if target.exists() { fs::read_to_string(&target)? } else { String::new() };
        let mut keys: BTreeSet<String> = content.lines().map(str::to_owned).collect();
        let mut changed = false;
        for key in fs::read_to_string(src)?.lines() {
            if key.len() == 32 && key.bytes().all(|v| v.is_ascii_hexdigit()) && keys.insert(key.to_owned()) {
                if !content.is_empty() && !content.ends_with('\n') { content.push('\n'); }
                content.push_str(key);
                content.push('\n');
                changed = true;
            }
        }
        if changed { crate::atomic::atomic_write_str(&target, &content)?; }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previous_hybrid_history_survives_upgrade_without_rescan() {
        let tmp = tempfile::tempdir().unwrap();
        let old = tmp.path().join("versions/v1.3.1-test1-vodka.1/pipelines");
        fs::create_dir_all(&old).unwrap();
        let key = "12345678123456781234567812345678";
        fs::write(old.join("drawn-pipelines.txt"), format!("{key}\ninvalid\n")).unwrap();
        let dest = tmp.path().join("versions/v1.3.1-hydra.2");
        fs::create_dir_all(&dest).unwrap();
        fs::write(dest.join(".nexus-launch-cache-v1"), "1").unwrap();
        for _ in 0..2 {
            prepare_launch_cache(tmp.path(), &dest, true, |_,_,_| panic!("rescan")).unwrap();
        }
        let result = fs::read_to_string(dest.join("pipelines/drawn-pipelines.txt")).unwrap();
        assert_eq!(result.lines().filter(|k| *k == key).count(), 1);
        assert!(!result.contains("invalid"));
    }

    #[test]
    fn night_history_augments_completed_cache_once() {
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("versions/v1.3.1-hydra.2");
        fs::create_dir_all(dest.join("pipelines")).unwrap();
        fs::write(dest.join(".nexus-launch-cache-v1"), "1").unwrap();
        let path = dest.join("pipelines/drawn-pipelines.txt");
        fs::write(&path, "existing").unwrap();
        for _ in 0..2 {
            prepare_launch_cache(tmp.path(), &dest, true, |_,_,_| panic!("unexpected scan")).unwrap();
        }
        let history = fs::read_to_string(path).unwrap();
        assert_eq!(history.lines().count(), 5);
        assert_eq!(history.lines().next(), Some("existing"));
        assert!(history.lines().any(|key| key == "23cb82853ff0be41628879cdc527e343"));
    }

    #[test]
    fn launch_seed_reports_remaining_and_reuses_completed_cache() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path();
        let dest = base.join("versions/hybrid");
        fs::create_dir_all(base.join("shaders")).unwrap();
        fs::write(base.join("shaders/a"), b"abc").unwrap();
        let old = base.join("versions/v1.3.1-rc.3-test1/pipelines");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("drawn-pipelines.txt"), "0123456789abcdef0123456789abcdef\nbad\n").unwrap();
        let mut events = vec![];
        prepare_launch_cache(base, &dest, true, |s,n,t| events.push((s.to_owned(),n,t))).unwrap();
        assert_eq!(events.last(), Some(&("files".into(),1,1)));
        assert_eq!(fs::read_to_string(dest.join("pipelines/drawn-pipelines.txt")).unwrap(),"0123456789abcdef0123456789abcdef\n");
        prepare_launch_cache(base, &dest, true, |_,_,_| panic!("repeated scan")).unwrap();
    }

    #[test]
    fn shader_cache_duality_hardlinks_valid_blobs_and_rejects_corrupt() {
        let tmp = std::env::temp_dir().join(format!("nexus_duality_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let base_cache = tmp.join("cache");
        let v126 = base_cache.join("versions").join("v1.2.6-rc.1");

        fs::create_dir_all(base_cache.join("shaders/aa")).unwrap();
        fs::write(base_cache.join("shaders/aa/existing_shader"), b"EXISTING_VALID").unwrap();

        fs::create_dir_all(v126.join("shaders/aa")).unwrap();
        fs::create_dir_all(v126.join("shaders/bb")).unwrap();
        fs::write(v126.join("shaders/aa/existing_shader"), b"SHOULD_NOT_OVERWRITE").unwrap();
        fs::write(v126.join("shaders/bb/new_shader"), b"TRANSLATED_SHADER_DATA").unwrap();
        fs::write(v126.join("shaders/bb/partial.tmp"), b"TEMP_FILE").unwrap();

        let blob_rel = "pipelines/blobs-windows-v1-test/01";
        fs::create_dir_all(v126.join(blob_rel)).unwrap();
        fs::write(v126.join(blob_rel).join("valid_blob"), vec![0x42u8; 128]).unwrap();
        fs::write(v126.join(blob_rel).join("short_corrupt"), vec![0x11u8; 24]).unwrap();

        let rep = sync_shader_cache_duality(&base_cache, &[]).unwrap();
        assert_eq!(rep.linked_files + rep.copied_files, 2);
        assert_eq!(rep.skipped_existing, 1);
        assert_eq!(rep.skipped_invalid, 2);

        // Existente preservado e novos presentes no pool compartilhado
        assert_eq!(
            fs::read(base_cache.join("shaders/aa/existing_shader")).unwrap(),
            b"EXISTING_VALID"
        );
        assert_eq!(
            fs::read(base_cache.join("shaders/bb/new_shader")).unwrap(),
            b"TRANSLATED_SHADER_DATA"
        );
        assert!(base_cache.join(blob_rel).join("valid_blob").is_file());
        assert!(!base_cache.join(blob_rel).join("short_corrupt").exists());
        assert!(!base_cache.join("shaders/bb/partial.tmp").exists());

        // Testa seed_versioned_cache_from_pool em nova versão
        let v127 = base_cache.join("versions").join("v1.2.7");
        let seed_rep = seed_versioned_cache_from_pool(&base_cache, &v127).unwrap();
        assert!(seed_rep.linked_files + seed_rep.copied_files >= 3);
        assert!(v127.join("shaders/bb/new_shader").is_file());
        assert!(v127.join(blob_rel).join("valid_blob").is_file());

        let _ = fs::remove_dir_all(&tmp);
    }
}
