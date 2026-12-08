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
    let mut cmd = Command::new(larp_exe);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.arg("nv-profile");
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

    let args = match mb {
        Some(1024) => "nv-profile --mb 1024".to_string(),
        Some(2048) => "nv-profile --mb 2048".to_string(),
        None => "nv-profile --remove".to_string(),
        Some(other) => {
            return Err(AppError::Validation(format!(
                "Tamanho de Shader Heap não suportado: {other} MiB (use 1024 ou 2048)"
            )))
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
    fs::remove_dir_all(&target)?;
    Ok(sz)
}
