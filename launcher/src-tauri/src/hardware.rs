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
