use std::path::Path;
use std::process::Command;

use serde::Serialize;
use sysinfo::{Disks, System};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize)]
pub struct GpuInfo {
    pub name: String,
    pub vendor: String,
    pub vendor_id: u32,
    pub vram_mb: u64,
    pub driver_version: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StorageInfo {
    pub drive: String,
    pub bus_type: String,
    pub media_type: String,
    pub model: String,
    pub is_nvme: bool,
    pub is_ssd: bool,
    pub free_gb: f64,
    pub total_gb: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct HardwareInfo {
    pub cpu_name: String,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub total_ram_mb: u64,
    pub available_ram_mb: u64,
    pub gpu: GpuInfo,
    pub monitor_width: i32,
    pub monitor_height: i32,
    pub larp_storage: Option<StorageInfo>,
    pub game_storage: Option<StorageInfo>,
}

fn vendor_from_id(id: u32) -> String {
    match id {
        0x10DE => "NVIDIA".to_string(),
        0x1002 | 0x1022 => "AMD".to_string(),
        0x8086 => "Intel".to_string(),
        _ => format!("0x{id:04X}"),
    }
}

#[cfg(windows)]
fn detect_gpu_dxgi() -> Option<GpuInfo> {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
    };

    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.ok()?;
    let mut best: Option<GpuInfo> = None;
    let mut i = 0u32;
    while let Ok(adapter) = unsafe { factory.EnumAdapters1(i) } {
        i += 1;
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            continue;
        };
        if (desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32)) != 0 {
            continue;
        }
        let vram_mb = (desc.DedicatedVideoMemory as u64) / (1024 * 1024);
        let name = String::from_utf16_lossy(&desc.Description)
            .trim_end_matches('\0')
            .trim()
            .to_string();
        let vendor = vendor_from_id(desc.VendorId);
        let candidate = GpuInfo {
            name,
            vendor,
            vendor_id: desc.VendorId,
            vram_mb,
            driver_version: None,
        };
        if best.as_ref().is_none_or(|b| candidate.vram_mb > b.vram_mb) {
            best = Some(candidate);
        }
    }
    best
}

#[cfg(not(windows))]
fn detect_gpu_dxgi() -> Option<GpuInfo> {
    None
}

/// Retorna rapidamente a VRAM dedicada (em MiB) da GPU principal sem spawning PowerShell.
pub fn detect_gpu_vram_mb() -> u64 {
    detect_gpu_dxgi().map(|g| g.vram_mb).unwrap_or(0)
}

/// Retorna rapidamente o fabricante da GPU principal ("NVIDIA", "AMD", "Intel") via DXGI sem PowerShell.
pub fn detect_gpu_vendor_fast() -> String {
    detect_gpu_dxgi().map(|g| g.vendor).unwrap_or_default()
}

/// Retorna rapidamente a RAM física total (em MiB) do sistema.
pub fn detect_total_ram_mb() -> u64 {
    let mut sys = System::new();
    sys.refresh_memory();
    sys.total_memory() / (1024 * 1024)
}

#[cfg(windows)]
fn detect_gpu_driver_version() -> Option<String> {
    let mut cmd = Command::new("powershell");
    cmd.creation_flags(CREATE_NO_WINDOW).args([
        "-NoProfile",
        "-Command",
        "Get-CimInstance Win32_VideoController | Where-Object { $_.PNPDeviceID -notmatch 'ROOT\\\\' } | Sort-Object AdapterRAM -Descending | Select-Object -First 1 -ExpandProperty DriverVersion",
    ]);
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

#[cfg(not(windows))]
fn detect_gpu_driver_version() -> Option<String> {
    None
}

#[cfg(windows)]
fn detect_monitor_resolution() -> (i32, i32) {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

#[cfg(not(windows))]
fn detect_monitor_resolution() -> (i32, i32) {
    (1920, 1080)
}

pub fn detect_storage_for_path(path_str: &str) -> Option<StorageInfo> {
    if path_str.trim().is_empty() {
        return None;
    }
    let p = Path::new(path_str);
    let drive_letter = p.components().find_map(|c| {
        let s = c.as_os_str().to_string_lossy();
        let bytes = s.as_bytes();
        if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            Some((bytes[0] as char).to_ascii_uppercase())
        } else {
            None
        }
    })?;

    let disks = Disks::new_with_refreshed_list();
    let mut free_gb = 0.0;
    let mut total_gb = 0.0;
    let drive_prefix = format!("{drive_letter}:");
    for d in disks.list() {
        let mp = d.mount_point().to_string_lossy().to_uppercase();
        if mp.starts_with(&drive_prefix) {
            total_gb = (d.total_space() as f64) / 1_073_741_824.0;
            free_gb = (d.available_space() as f64) / 1_073_741_824.0;
            break;
        }
    }

    #[cfg(windows)]
    let (bus_type, media_type, model) = {
        let ps = format!(
            "$part = Get-Partition -DriveLetter '{drive_letter}' -ErrorAction SilentlyContinue; \
             if ($part) {{ $d = $part | Get-Disk; $pd = Get-PhysicalDisk | Where-Object {{ $_.DeviceId -eq [string]$d.Number }} | Select-Object -First 1; \
             if ($pd) {{ \"$($pd.BusType)|$($pd.MediaType)|$($pd.FriendlyName)\" }} else {{ \"$($d.BusType)|Unknown|$($d.FriendlyName)\" }} }}"
        );
        let mut cmd = Command::new("powershell");
        cmd.creation_flags(CREATE_NO_WINDOW)
            .args(["-NoProfile", "-Command", &ps]);
        match cmd.output() {
            Ok(out) if out.status.success() => {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let parts: Vec<&str> = s.splitn(3, '|').collect();
                if parts.len() == 3 {
                    (
                        parts[0].trim().to_string(),
                        parts[1].trim().to_string(),
                        parts[2].trim().to_string(),
                    )
                } else {
                    ("Desconhecido".into(), "Desconhecido".into(), "Unidade local".into())
                }
            }
            _ => ("Desconhecido".into(), "Desconhecido".into(), "Unidade local".into()),
        }
    };

    #[cfg(not(windows))]
    let (bus_type, media_type, model) = ("Unknown".into(), "Unknown".into(), "Disk".into());

    let is_nvme = bus_type.eq_ignore_ascii_case("NVMe");
    let is_ssd = is_nvme || media_type.eq_ignore_ascii_case("SSD");

    Some(StorageInfo {
        drive: format!("{drive_letter}:\\"),
        bus_type,
        media_type,
        model,
        is_nvme,
        is_ssd,
        free_gb: (free_gb * 10.0).round() / 10.0,
        total_gb: (total_gb * 10.0).round() / 10.0,
    })
}

pub fn detect_hardware(larp_dir: &str, game_dir: &str) -> HardwareInfo {
    let mut sys = System::new_all();
    sys.refresh_cpu_all();
    sys.refresh_memory();

    let cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "CPU Desconhecida".to_string());
    let physical_cores = sys.physical_core_count().unwrap_or(0);
    let logical_cores = sys.cpus().len();
    let total_ram_mb = sys.total_memory() / (1024 * 1024);
    let available_ram_mb = sys.available_memory() / (1024 * 1024);

    let mut gpu = detect_gpu_dxgi().unwrap_or(GpuInfo {
        name: "GPU não detectada".to_string(),
        vendor: "Desconhecido".to_string(),
        vendor_id: 0,
        vram_mb: 0,
        driver_version: None,
    });
    gpu.driver_version = detect_gpu_driver_version();

    let (monitor_width, monitor_height) = detect_monitor_resolution();

    HardwareInfo {
        cpu_name,
        physical_cores,
        logical_cores,
        total_ram_mb,
        available_ram_mb,
        gpu,
        monitor_width,
        monitor_height,
        larp_storage: detect_storage_for_path(larp_dir),
        game_storage: detect_storage_for_path(game_dir),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct HeavyBackgroundApp {
    pub process_name: String,
    pub display_name: String,
    pub instance_count: usize,
    pub ram_mb: u64,
    pub estimated_vram_note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackgroundVramReport {
    pub gpu_used_mb: Option<u64>,
    pub gpu_total_mb: Option<u64>,
    pub gpu_free_mb: Option<u64>,
    pub heavy_apps: Vec<HeavyBackgroundApp>,
}

const HEAVY_BG_VRAM_APPS: &[(&str, &str, &str)] = &[
    (
        "nvidia broadcast.exe",
        "NVIDIA Broadcast",
        "~700-1500 MB VRAM + Tensor Cores",
    ),
    ("wallpaper64.exe", "Wallpaper Engine", "~250-500 MB VRAM"),
    ("wallpaper32.exe", "Wallpaper Engine", "~250-500 MB VRAM"),
    ("nvidia overlay.exe", "NVIDIA Overlay", "~200-350 MB VRAM"),
    ("obs64.exe", "OBS Studio", "~300-600 MB VRAM"),
    (
        "orca-slicer.exe",
        "OrcaSlicer",
        "~200-400 MB VRAM (viewport 3D)",
    ),
    (
        "bambu-studio.exe",
        "Bambu Studio",
        "~200-400 MB VRAM (viewport 3D)",
    ),
    ("zen.exe", "Zen Browser", "~300-700 MB VRAM (aceleração GPU)"),
    (
        "chrome.exe",
        "Google Chrome",
        "~250-600 MB VRAM (aceleração GPU)",
    ),
    (
        "msedge.exe",
        "Microsoft Edge",
        "~250-500 MB VRAM (aceleração GPU)",
    ),
    ("opera.exe", "Opera", "~250-500 MB VRAM (aceleração GPU)"),
    (
        "brave.exe",
        "Brave Browser",
        "~250-500 MB VRAM (aceleração GPU)",
    ),
    (
        "firefox.exe",
        "Mozilla Firefox",
        "~250-500 MB VRAM (aceleração GPU)",
    ),
];

pub fn allowlisted_vram_app_meta(proc_name: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let lower = proc_name.trim().to_ascii_lowercase();
    HEAVY_BG_VRAM_APPS
        .iter()
        .copied()
        .find(|(exe, _, _)| *exe == lower)
}

#[cfg(windows)]
fn query_nvidia_vram_usage() -> (Option<u64>, Option<u64>, Option<u64>) {
    let mut cmd = Command::new("nvidia-smi");
    cmd.creation_flags(CREATE_NO_WINDOW).args([
        "--query-gpu=memory.used,memory.total,memory.free",
        "--format=csv,noheader,nounits",
    ]);
    let Ok(out) = cmd.output() else {
        return (None, None, None);
    };
    if !out.status.success() {
        return (None, None, None);
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let Some(first_line) = text.lines().next().map(str::trim).filter(|l| !l.is_empty()) else {
        return (None, None, None);
    };
    let parts: Vec<u64> = first_line
        .split(',')
        .filter_map(|p| p.trim().parse::<u64>().ok())
        .collect();
    if parts.len() >= 3 {
        (Some(parts[0]), Some(parts[1]), Some(parts[2]))
    } else {
        (None, None, None)
    }
}

#[cfg(not(windows))]
fn query_nvidia_vram_usage() -> (Option<u64>, Option<u64>, Option<u64>) {
    (None, None, None)
}

pub fn inspect_background_vram() -> BackgroundVramReport {
    let (gpu_used_mb, gpu_total_mb, gpu_free_mb) = query_nvidia_vram_usage();
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let mut grouped: std::collections::BTreeMap<String, HeavyBackgroundApp> =
        std::collections::BTreeMap::new();
    for (_pid, proc_) in sys.processes() {
        let raw_name = proc_.name().to_string_lossy().to_string();
        let Some((canon_key, display, vram_note)) = allowlisted_vram_app_meta(&raw_name) else {
            continue;
        };
        let ram_mb = proc_.memory() / (1024 * 1024);
        let entry = grouped
            .entry(canon_key.to_string())
            .or_insert_with(|| HeavyBackgroundApp {
                process_name: raw_name.clone(),
                display_name: display.to_string(),
                instance_count: 0,
                ram_mb: 0,
                estimated_vram_note: vram_note.to_string(),
            });
        entry.instance_count += 1;
        entry.ram_mb = entry.ram_mb.saturating_add(ram_mb);
    }

    let mut heavy_apps: Vec<HeavyBackgroundApp> = grouped.into_values().collect();
    heavy_apps.sort_by(|a, b| b.ram_mb.cmp(&a.ram_mb));

    BackgroundVramReport {
        gpu_used_mb,
        gpu_total_mb,
        gpu_free_mb,
        heavy_apps,
    }
}

pub fn close_allowlisted_background_apps(process_names: &[String]) -> usize {
    let allowed_targets: std::collections::HashSet<String> = process_names
        .iter()
        .filter_map(|p| allowlisted_vram_app_meta(p).map(|(canon, _, _)| canon.to_string()))
        .collect();
    if allowed_targets.is_empty() {
        return 0;
    }

    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let mut killed = 0usize;
    let mut killed_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (_pid, proc_) in sys.processes() {
        let name = proc_.name().to_string_lossy().to_string();
        let lower = name.to_ascii_lowercase();
        if allowed_targets.contains(&lower) {
            if proc_.kill() {
                killed += 1;
            }
            killed_names.insert(name);
        }
    }

    #[cfg(windows)]
    for image_name in killed_names {
        let mut cmd = Command::new("taskkill");
        cmd.creation_flags(CREATE_NO_WINDOW)
            .args(["/IM", &image_name, "/F", "/T"]);
        let _ = cmd.output();
    }

    killed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_accepts_known_vram_hogs_and_rejects_system_and_game() {
        assert!(allowlisted_vram_app_meta("NVIDIA Broadcast.exe").is_some());
        assert!(allowlisted_vram_app_meta("wallpaper64.exe").is_some());
        assert!(allowlisted_vram_app_meta("zen.exe").is_some());
        assert!(allowlisted_vram_app_meta("explorer.exe").is_none());
        assert!(allowlisted_vram_app_meta("csrss.exe").is_none());
        assert!(allowlisted_vram_app_meta("larp.exe").is_none());
        assert!(allowlisted_vram_app_meta("nexus-larp-launcher.exe").is_none());
        assert_eq!(
            close_allowlisted_background_apps(&[
                "explorer.exe".to_string(),
                "larp.exe".to_string()
            ]),
            0
        );
    }
}
