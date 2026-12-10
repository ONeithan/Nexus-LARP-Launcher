#![windows_subsystem = "windows"]

use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest, Sha256};
use zip::ZipArchive;

static PAYLOAD_ZIP: &[u8] = include_bytes!("../payload.zip");

const REG_SUBKEY: &str = "Software\\NexusLARPLauncher";
const REG_VALUE_ROOT: &str = "WorkspaceRoot";

fn show_error_box(title: &str, message: &str) {
    #[cfg(windows)]
    {
        use windows::core::HSTRING;
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let title_w = HSTRING::from(title);
        let msg_w = HSTRING::from(message);
        unsafe {
            MessageBoxW(HWND(std::ptr::null_mut()), &msg_w, &title_w, MB_OK | MB_ICONERROR);
        }
    }
    #[cfg(not(windows))]
    {
        eprintln!("{title}: {message}");
    }
}

fn normalize_nexus_root(chosen: &Path) -> PathBuf {
    let trimmed = chosen.to_string_lossy().trim_end_matches(['\\', '/']).to_string();
    let p = PathBuf::from(&trimmed);
    let already_named = p
        .file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.eq_ignore_ascii_case("Nexus-LARP"))
        .unwrap_or(false);
    if already_named {
        p
    } else if trimmed.len() == 2 && trimmed.ends_with(':') {
        PathBuf::from(format!("{trimmed}\\Nexus-LARP"))
    } else {
        p.join("Nexus-LARP")
    }
}

#[cfg(windows)]
fn read_registry_workspace() -> Option<PathBuf> {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};

    let subkey = HSTRING::from(REG_SUBKEY);
    let value_name = HSTRING::from(REG_VALUE_ROOT);
    let mut buf: Vec<u16> = vec![0u16; 2048];
    let mut size_bytes: u32 = (buf.len() * std::mem::size_of::<u16>()) as u32;

    let res = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &subkey,
            &value_name,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
            Some(&mut size_bytes),
        )
    };
    if res != ERROR_SUCCESS || size_bytes < 2 {
        return None;
    }
    let wchar_len = (size_bytes as usize) / 2;
    let slice = &buf[..wchar_len.min(buf.len())];
    let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
    let path_str = String::from_utf16_lossy(&slice[..end]).trim().to_string();
    if path_str.is_empty() {
        return None;
    }
    let p = PathBuf::from(path_str);
    if p.is_dir() {
        Some(p)
    } else {
        None
    }
}

#[cfg(windows)]
fn write_registry_workspace(root: &Path) {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_WRITE,
        REG_OPTION_NON_VOLATILE, REG_SZ,
    };

    let subkey = HSTRING::from(REG_SUBKEY);
    let value_name = HSTRING::from(REG_VALUE_ROOT);
    let mut hkey = HKEY::default();
    let create_res = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            &subkey,
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
    };
    if create_res != ERROR_SUCCESS {
        return;
    }

    let wide: Vec<u16> = root
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let bytes = unsafe {
        std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * std::mem::size_of::<u16>())
    };
    unsafe {
        let _ = RegSetValueExW(hkey, &value_name, 0, REG_SZ, Some(bytes));
        let _ = RegCloseKey(hkey);
    }
}

#[cfg(windows)]
fn pick_workspace_folder_dialog() -> Result<Option<PathBuf>, String> {
    use windows::core::{HRESULT, HSTRING, PWSTR};
    use windows::Win32::Foundation::{ERROR_CANCELLED, HWND};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{
        FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS,
        SIGDN_FILESYSPATH,
    };

    struct ComGuard;
    impl Drop for ComGuard {
        fn drop(&mut self) {
            unsafe {
                CoUninitialize();
            }
        }
    }

    unsafe {
        let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if hr.is_err() {
            return Err(format!("Falha ao inicializar seletor de pasta (COM {hr:?})"));
        }
        let _guard = ComGuard;

        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("Falha ao abrir seletor de pasta do Windows: {e}"))?;

        let opts = dialog
            .GetOptions()
            .map_err(|e| format!("Falha ao ler opções do seletor: {e}"))?;
        dialog
            .SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
            .map_err(|e| format!("Falha ao configurar seletor de pasta: {e}"))?;

        let title = HSTRING::from("Escolha onde criar a pasta Nexus-LARP (mesmo HD/SSD do jogo)");
        let ok_label = HSTRING::from("Criar Nexus-LARP aqui");
        let _ = dialog.SetTitle(&title);
        let _ = dialog.SetOkButtonLabel(&ok_label);

        match dialog.Show(HWND(std::ptr::null_mut())) {
            Ok(()) => {}
            Err(e) if e.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => return Ok(None),
            Err(e) => return Err(format!("Erro ao selecionar pasta: {e}")),
        }

        let item = dialog
            .GetResult()
            .map_err(|e| format!("Falha ao obter pasta selecionada: {e}"))?;
        let pwstr: PWSTR = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|e| format!("Falha ao ler caminho selecionado: {e}"))?;
        let path_str = pwstr
            .to_string()
            .map_err(|e| format!("Caminho inválido retornado pelo Windows: {e}"));
        CoTaskMemFree(Some(pwstr.0 as *const core::ffi::c_void));
        let path_str = path_str?;
        if path_str.trim().is_empty() {
            Ok(None)
        } else {
            Ok(Some(PathBuf::from(path_str)))
        }
    }
}

struct ParsedArgs {
    root_override: Option<PathBuf>,
    forward_args: Vec<OsString>,
}

fn parse_cli_args() -> ParsedArgs {
    let mut root_override = None;
    let mut forward_args = Vec::new();
    let mut it = std::env::args_os().skip(1);
    while let Some(arg) = it.next() {
        if arg == "--root" {
            if let Some(val) = it.next() {
                root_override = Some(PathBuf::from(val));
            }
        } else {
            forward_args.push(arg);
        }
    }
    ParsedArgs {
        root_override,
        forward_args,
    }
}

enum WorkspaceChoice {
    Selected { root: PathBuf, save_registry: bool },
    Cancelled,
}

fn resolve_nexus_root(root_override: Option<&Path>) -> Result<WorkspaceChoice, String> {
    if let Some(ov) = root_override {
        return Ok(WorkspaceChoice::Selected {
            root: normalize_nexus_root(ov),
            save_registry: false,
        });
    }

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            if exe_dir.join("launcher").is_dir() && exe_dir.join("larp").is_dir() {
                return Ok(WorkspaceChoice::Selected {
                    root: exe_dir.to_path_buf(),
                    save_registry: false,
                });
            }
            let sibling = exe_dir.join("Nexus-LARP");
            if sibling.join("launcher").is_dir() {
                return Ok(WorkspaceChoice::Selected {
                    root: sibling,
                    save_registry: false,
                });
            }
        }
    }

    #[cfg(windows)]
    if let Some(existing) = read_registry_workspace() {
        return Ok(WorkspaceChoice::Selected {
            root: existing,
            save_registry: false,
        });
    }

    #[cfg(windows)]
    {
        match pick_workspace_folder_dialog()? {
            Some(chosen) => Ok(WorkspaceChoice::Selected {
                root: normalize_nexus_root(&chosen),
                save_registry: true,
            }),
            None => Ok(WorkspaceChoice::Cancelled),
        }
    }

    #[cfg(not(windows))]
    {
        Err("Uso em plataforma não suportada sem --root.".to_string())
    }
}

fn append_bootstrap_log(launcher_dir: &Path, message: &str) {
    let logs_dir = launcher_dir.join("logs");
    if fs::create_dir_all(&logs_dir).is_ok() {
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(logs_dir.join("bootstrap.log"))
        {
            let _ = writeln!(f, "{message}");
        }
    }
}

fn payload_hash12() -> String {
    let mut hasher = Sha256::new();
    hasher.update(PAYLOAD_ZIP);
    let digest = hasher.finalize();
    let full = hex::encode(digest);
    full[..12].to_string()
}

fn ensure_workspace_dirs(nexus_root: &Path) -> Result<PathBuf, String> {
    for sub in ["larp", "data", "cache", "backups", "launcher"] {
        let dir = nexus_root.join(sub);
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Falha ao criar pasta {}: {e}", dir.display()))?;
    }
    let launcher_dir = nexus_root.join("launcher");
    for sub in ["runtime", "logs"] {
        let dir = launcher_dir.join(sub);
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Falha ao criar pasta {}: {e}", dir.display()))?;
    }
    Ok(launcher_dir)
}

fn ensure_extracted(runtime_root: &Path, hash12: &str) -> Result<PathBuf, String> {
    let target_dir = runtime_root.join(hash12);
    fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Falha ao criar pasta de runtime {}: {e}", target_dir.display()))?;

    let mut archive = ZipArchive::new(Cursor::new(PAYLOAD_ZIP))
        .map_err(|e| format!("Falha ao abrir payload interno do launcher: {e}"))?;

    let pid = std::process::id();
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Falha ao ler entrada #{i} do payload: {e}"))?;
        let Some(rel_path) = entry.enclosed_name() else {
            continue;
        };
        if entry.is_dir() {
            let _ = fs::create_dir_all(target_dir.join(rel_path));
            continue;
        }

        let dest = target_dir.join(rel_path);
        let expected_len = entry.size();
        let already_ok = fs::metadata(&dest)
            .map(|m| m.is_file() && m.len() == expected_len)
            .unwrap_or(false);
        if already_ok {
            continue;
        }

        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Falha ao criar subpasta {}: {e}", parent.display()))?;
        }

        let tmp_name = format!(
            "{}.tmp.{pid}",
            dest.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("payload")
        );
        let tmp_path = dest.with_file_name(tmp_name);
        {
            let mut out = File::create(&tmp_path)
                .map_err(|e| format!("Falha ao criar arquivo temporário {}: {e}", tmp_path.display()))?;
            io::copy(&mut entry, &mut out)
                .map_err(|e| format!("Falha ao extrair {}: {e}", dest.display()))?;
            out.flush()
                .map_err(|e| format!("Falha ao gravar {}: {e}", dest.display()))?;
        }

        if let Err(rename_err) = fs::rename(&tmp_path, &dest) {
            let raced_ok = fs::metadata(&dest)
                .map(|m| m.is_file() && m.len() == expected_len)
                .unwrap_or(false);
            let _ = fs::remove_file(&tmp_path);
            if !raced_ok {
                return Err(format!(
                    "Falha ao mover {} para {}: {rename_err}",
                    tmp_path.display(),
                    dest.display()
                ));
            }
        }
    }

    if let Ok(entries) = fs::read_dir(runtime_root) {
        let keep = OsStr::new(hash12);
        for item in entries.flatten() {
            if item.file_name() != keep {
                let p = item.path();
                if p.is_dir() {
                    let _ = fs::remove_dir_all(p);
                }
            }
        }
    }

    Ok(target_dir)
}

// Version directories are immutable from the bootstrapper's point of view.
// Install alongside older engines; selecting one belongs to the launcher UI.
fn ensure_bundled_hydra(root: &Path) -> Result<(), String> {
    let bytes = include_bytes!("../hydra.zip");
    let parent = root.join("engines").join("nexus-hybrid-test1-vodka");
    let target = parent.join("v1.3.1-hydra.3");
    if target.join("bin/larp.exe").is_file() { return Ok(()); }
    if target.exists() { return Err(format!("Pasta Hydra incompleta: {}", target.display())); }
    fs::create_dir_all(&parent).map_err(|e| e.to_string())?;
    let stage = parent.join(format!(".stage-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
    fs::create_dir(&stage).map_err(|e| e.to_string())?;
    let result = (|| -> Result<(), String> {
        let mut zip = ZipArchive::new(Cursor::new(bytes.as_slice())).map_err(|e| e.to_string())?;
        zip.extract(&stage).map_err(|e| e.to_string())?;
        if !stage.join("bin/larp.exe").is_file() { return Err("Pacote Hydra incompleto".into()); }
        match fs::rename(&stage, &target) {
            Ok(()) => Ok(()),
            Err(_) if target.join("bin/larp.exe").is_file() => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    })();
    if stage.is_dir() { let _ = fs::remove_dir_all(stage); }
    result
}

fn run() -> Result<(), (Option<PathBuf>, String)> {
    let parsed = parse_cli_args();
    let (nexus_root, save_registry) = match resolve_nexus_root(parsed.root_override.as_deref())
        .map_err(|e| (None, e))?
    {
        WorkspaceChoice::Cancelled => return Ok(()),
        WorkspaceChoice::Selected {
            root,
            save_registry,
        } => (root, save_registry),
    };

    let launcher_dir = ensure_workspace_dirs(&nexus_root).map_err(|e| (None, e))?;

    #[cfg(windows)]
    if save_registry {
        write_registry_workspace(&nexus_root);
    }

    if let Err(err) = ensure_bundled_hydra(&nexus_root) {
        append_bootstrap_log(&launcher_dir, &format!("Hydra: {err}"));
    }

    let runtime_root = launcher_dir.join("runtime");
    let hash12 = payload_hash12();
    let runtime_dir =
        ensure_extracted(&runtime_root, &hash12).map_err(|e| (Some(launcher_dir.clone()), e))?;

    let core_exe = runtime_dir.join("nexus-larp-launcher.exe");
    if !core_exe.is_file() {
        return Err((
            Some(launcher_dir),
            format!("Executável interno não encontrado em {}", core_exe.display()),
        ));
    }

    let mut cmd = Command::new(&core_exe);
    cmd.env("NEXUS_LARP_ROOT", &nexus_root);
    cmd.env("NEXUS_LAUNCHER_DATA_DIR", &launcher_dir);
    if let Ok(self_exe) = std::env::current_exe() {
        cmd.env("NEXUS_LAUNCHER_EXE", self_exe);
    }
    cmd.args(parsed.forward_args);
    cmd.spawn()
        .map_err(|e| (Some(launcher_dir), format!("Falha ao iniciar {}: {e}", core_exe.display())))?;

    Ok(())
}

fn main() {
    if let Err((launcher_dir, err)) = run() {
        if let Some(dir) = launcher_dir {
            append_bootstrap_log(&dir, &err);
        }
        show_error_box("Nexus LARP Launcher", &err);
        std::process::exit(1);
    }
}
