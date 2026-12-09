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
pub struct DxgiMemorySnapshot {
    pub local_budget_mb: u64,
    pub local_usage_mb: u64,
    pub nonlocal_budget_mb: u64,
    pub nonlocal_usage_mb: u64,
    #[serde(default)]
    pub scope_note: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MonitorDisplayInfo {
    pub id: String,
    pub friendly_name: String,
    pub index: usize,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub work_x: i32,
    pub work_y: i32,
    pub work_width: i32,
    pub work_height: i32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemoryModuleInfo {
    pub slot: String,
    pub manufacturer: String,
    pub part_number: String,
    pub capacity_mb: u64,
    pub speed_mts: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemoryTopologyInfo {
    pub modules: Vec<MemoryModuleInfo>,
    pub total_slots_used: usize,
    pub is_asymmetric_flex_mode: bool,
    pub effective_speed_mts: Option<u32>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PcieLinkInfo {
    pub current_gen: Option<u32>,
    pub current_width: Option<u32>,
    pub max_gen: Option<u32>,
    pub max_width: Option<u32>,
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
    #[serde(default)]
    pub dxgi_memory: Option<DxgiMemorySnapshot>,
    #[serde(default)]
    pub memory_topology: Option<MemoryTopologyInfo>,
    #[serde(default)]
    pub pcie_link: Option<PcieLinkInfo>,
    #[serde(default)]
    pub monitors: Vec<MonitorDisplayInfo>,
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
pub fn query_dxgi_memory_snapshot() -> Option<DxgiMemorySnapshot> {
    use windows::core::Interface;
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIAdapter3, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
        DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL,
        DXGI_QUERY_VIDEO_MEMORY_INFO,
    };

    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.ok()?;
    let mut best_vram = 0u64;
    let mut best_snap: Option<DxgiMemorySnapshot> = None;
    let mut i = 0u32;
    while let Ok(adapter) = unsafe { factory.EnumAdapters1(i) } {
        i += 1;
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            continue;
        };
        if (desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32)) != 0 {
            continue;
        }
        let vram = desc.DedicatedVideoMemory as u64;
        let Ok(adapter3) = adapter.cast::<IDXGIAdapter3>() else {
            continue;
        };
        let mut local = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        let mut nonlocal = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        let ok_local = unsafe {
            adapter3.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut local)
        }
        .is_ok();
        let ok_nonlocal = unsafe {
            adapter3.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, &mut nonlocal)
        }
        .is_ok();
        if ok_local && (best_snap.is_none() || vram > best_vram) {
            best_vram = vram;
            best_snap = Some(DxgiMemorySnapshot {
                local_budget_mb: local.Budget / (1024 * 1024),
                local_usage_mb: local.CurrentUsage / (1024 * 1024),
                nonlocal_budget_mb: if ok_nonlocal {
                    nonlocal.Budget / (1024 * 1024)
                } else {
                    0
                },
                nonlocal_usage_mb: if ok_nonlocal {
                    nonlocal.CurrentUsage / (1024 * 1024)
                } else {
                    0
                },
                scope_note: "Orçamento WDDM para o adaptador + consumo do processo chamador (Launcher); o consumo específico de `larp.exe` é medido via PDH GPU Process Memory / `play.log`."
                    .to_string(),
            });
        }
    }
    best_snap
}

#[cfg(not(windows))]
pub fn query_dxgi_memory_snapshot() -> Option<DxgiMemorySnapshot> {
    None
}

pub fn analyze_memory_topology(modules: Vec<MemoryModuleInfo>) -> MemoryTopologyInfo {
    let total_slots_used = modules.len();
    let effective_speed_mts = modules
        .iter()
        .map(|m| m.speed_mts)
        .filter(|&s| s > 0)
        .min();
    let distinct_caps: std::collections::BTreeSet<u64> =
        modules.iter().map(|m| m.capacity_mb).collect();
    let is_asymmetric_flex_mode =
        total_slots_used == 1 || total_slots_used == 3 || distinct_caps.len() > 1;
    let note = if total_slots_used == 0 {
        "Topologia SMBIOS de memória indisponível.".to_string()
    } else if is_asymmetric_flex_mode {
        format!(
            "{total_slots_used} módulo(s) com capacidades/pares assimétricos (Flex/Single-Channel parcial @ {} MT/s): parte da RAM acima do bloco pareado opera em single-channel.",
            effective_speed_mts.unwrap_or(0)
        )
    } else {
        format!(
            "{total_slots_used} módulo(s) simétricos em Dual-Channel @ {} MT/s.",
            effective_speed_mts.unwrap_or(0)
        )
    };
    MemoryTopologyInfo {
        modules,
        total_slots_used,
        is_asymmetric_flex_mode,
        effective_speed_mts,
        note,
    }
}

#[cfg(windows)]
fn detect_memory_topology() -> Option<MemoryTopologyInfo> {
    let mut cmd = Command::new("powershell");
    cmd.creation_flags(CREATE_NO_WINDOW).args([
        "-NoProfile",
        "-Command",
        "Get-CimInstance Win32_PhysicalMemory -ErrorAction SilentlyContinue | ForEach-Object { \"$($_.DeviceLocator)|$($_.Manufacturer)|$($_.PartNumber)|$($_.Capacity)|$($_.ConfiguredClockSpeed)\" }",
    ]);
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut modules = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() >= 5 {
            let cap_bytes = parts[3].trim().parse::<u64>().unwrap_or(0);
            let speed_mts = parts[4].trim().parse::<u32>().unwrap_or(0);
            if cap_bytes > 0 {
                modules.push(MemoryModuleInfo {
                    slot: parts[0].trim().to_string(),
                    manufacturer: parts[1].trim().to_string(),
                    part_number: parts[2].trim().to_string(),
                    capacity_mb: cap_bytes / (1024 * 1024),
                    speed_mts,
                });
            }
        }
    }
    if modules.is_empty() {
        None
    } else {
        Some(analyze_memory_topology(modules))
    }
}

#[cfg(not(windows))]
fn detect_memory_topology() -> Option<MemoryTopologyInfo> {
    None
}

#[cfg(windows)]
fn detect_pcie_link_nvidia() -> Option<PcieLinkInfo> {
    let mut cmd = Command::new("nvidia-smi");
    cmd.creation_flags(CREATE_NO_WINDOW).args([
        "--query-gpu=pcie.link.gen.current,pcie.link.width.current,pcie.link.gen.max,pcie.link.width.max",
        "--format=csv,noheader,nounits",
    ]);
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().next()?.trim();
    let parts: Vec<Option<u32>> = line
        .split(',')
        .map(|p| p.trim().parse::<u32>().ok())
        .collect();
    if parts.len() >= 4 {
        Some(PcieLinkInfo {
            current_gen: parts[0],
            current_width: parts[1],
            max_gen: parts[2],
            max_width: parts[3],
        })
    } else {
        None
    }
}

#[cfg(not(windows))]
fn detect_pcie_link_nvidia() -> Option<PcieLinkInfo> {
    None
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

#[cfg(windows)]
unsafe extern "system" fn enum_monitor_cb(
    hmon: windows::Win32::Graphics::Gdi::HMONITOR,
    _hdc: windows::Win32::Graphics::Gdi::HDC,
    _rect: *mut windows::Win32::Foundation::RECT,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::BOOL {
    use windows::Win32::Foundation::BOOL;
    use windows::Win32::Graphics::Gdi::{
        EnumDisplayDevicesW, GetMonitorInfoW, DISPLAY_DEVICEW, MONITORINFOEXW,
    };

    let list = &mut *(lparam.0 as *mut Vec<MonitorDisplayInfo>);
    let mut mi = MONITORINFOEXW::default();
    mi.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(hmon, &mut mi as *mut _ as *mut _).as_bool() {
        let rc = mi.monitorInfo.rcMonitor;
        let wk = mi.monitorInfo.rcWork;
        let is_primary = (mi.monitorInfo.dwFlags & 1) != 0; // MONITORINFOF_PRIMARY
        let raw_dev = String::from_utf16_lossy(&mi.szDevice)
            .trim_end_matches('\0')
            .trim()
            .to_string();
        let mut friendly = String::new();
        let mut dd = DISPLAY_DEVICEW::default();
        dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
        if EnumDisplayDevicesW(
            windows::core::PCWSTR(mi.szDevice.as_ptr()),
            0,
            &mut dd,
            0,
        )
        .as_bool()
        {
            friendly = String::from_utf16_lossy(&dd.DeviceString)
                .trim_end_matches('\0')
                .trim()
                .to_string();
        }
        let idx = list.len() + 1;
        let w = (rc.right - rc.left).max(640);
        let h = (rc.bottom - rc.top).max(360);
        let display_name = if friendly.is_empty() {
            format!("Monitor {idx} ({w}x{h})")
        } else {
            format!("{friendly} ({w}x{h})")
        };
        list.push(MonitorDisplayInfo {
            id: if raw_dev.is_empty() {
                format!("DISPLAY-{idx}")
            } else {
                raw_dev
            },
            friendly_name: display_name,
            index: idx,
            x: rc.left,
            y: rc.top,
            width: w,
            height: h,
            work_x: wk.left,
            work_y: wk.top,
            work_width: (wk.right - wk.left).max(640),
            work_height: (wk.bottom - wk.top).max(360),
            is_primary,
        });
    }
    BOOL(1)
}

#[cfg(windows)]
pub fn list_monitors() -> Vec<MonitorDisplayInfo> {
    use windows::Win32::Foundation::LPARAM;
    use windows::Win32::Graphics::Gdi::EnumDisplayMonitors;

    let mut list: Vec<MonitorDisplayInfo> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(enum_monitor_cb),
            LPARAM(&mut list as *mut _ as isize),
        );
    }
    list.sort_by_key(|m| (!m.is_primary, m.index));
    list
}

#[cfg(not(windows))]
pub fn list_monitors() -> Vec<MonitorDisplayInfo> {
    vec![MonitorDisplayInfo {
        id: "primary".to_string(),
        friendly_name: "Primary Display (1920x1080)".to_string(),
        index: 1,
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
        work_x: 0,
        work_y: 0,
        work_width: 1920,
        work_height: 1040,
        is_primary: true,
    }]
}

/// Resolve o monitor alvo garantindo fallback automático para o monitor padrão (primário) do Windows
/// caso o monitor salvo esteja desconectado ou indisponível.
pub fn resolve_target_monitor(
    saved_id: &str,
    monitors: &[MonitorDisplayInfo],
) -> (Option<MonitorDisplayInfo>, bool) {
    if monitors.is_empty() {
        return (None, false);
    }
    let trimmed = saved_id.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("primary") {
        let primary = monitors
            .iter()
            .find(|m| m.is_primary)
            .cloned()
            .or_else(|| monitors.first().cloned());
        return (primary, false);
    }
    if let Some(exact) = monitors
        .iter()
        .find(|m| m.id.eq_ignore_ascii_case(trimmed))
        .cloned()
    {
        return (Some(exact), false);
    }
    let fallback = monitors
        .iter()
        .find(|m| m.is_primary)
        .cloned()
        .or_else(|| monitors.first().cloned());
    (fallback, true)
}

pub fn detect_storage_free_gb_fast(path_str: &str) -> Option<f64> {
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
    let drive_prefix = format!("{drive_letter}:");
    for d in disks.list() {
        let mp = d.mount_point().to_string_lossy().to_uppercase();
        if mp.starts_with(&drive_prefix) {
            let free_gb = (d.available_space() as f64) / 1_073_741_824.0;
            return Some((free_gb * 10.0).round() / 10.0);
        }
    }
    None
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
    let monitors = list_monitors();
    let dxgi_memory = query_dxgi_memory_snapshot();
    let memory_topology = detect_memory_topology();
    let pcie_link = if gpu.vendor == "NVIDIA" {
        detect_pcie_link_nvidia()
    } else {
        None
    };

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
        dxgi_memory,
        memory_topology,
        pcie_link,
        monitors,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct HeavyBackgroundApp {
    pub process_name: String,
    pub display_name: String,
    pub instance_count: usize,
    pub ram_mb: u64,
    pub estimated_vram_note: String,
    #[serde(default)]
    pub auto_respawns_note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackgroundVramReport {
    pub gpu_used_mb: Option<u64>,
    pub gpu_total_mb: Option<u64>,
    pub gpu_free_mb: Option<u64>,
    #[serde(default)]
    pub game_running: bool,
    #[serde(default)]
    pub game_process_vram_mb: Option<u64>,
    #[serde(default)]
    pub non_game_vram_mb: Option<u64>,
    #[serde(default)]
    pub vram_measurement_source: String,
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

pub fn compute_non_game_vram_mb(
    adapter_used_mb: Option<u64>,
    game_pid_vram_mb: Option<u64>,
    game_running: bool,
) -> Option<u64> {
    match (game_running, adapter_used_mb, game_pid_vram_mb) {
        (true, Some(total_used), Some(game_used)) => Some(total_used.saturating_sub(game_used)),
        (true, Some(_), None) => None,
        (true, None, _) => None,
        (false, Some(total_used), _) => Some(total_used),
        (false, None, _) => None,
    }
}

#[cfg(windows)]
fn query_pdh_game_process_vram_mb(game_pids: &[u32]) -> (Option<u64>, Option<u64>) {
    if game_pids.is_empty() {
        return (None, None);
    }
    let pid_regex = game_pids
        .iter()
        .map(|p| format!("pid_{p}_"))
        .collect::<Vec<_>>()
        .join("|");
    let script = format!(
        "$game=0; (Get-Counter '\\GPU Process Memory(*)\\Local Usage' -ErrorAction SilentlyContinue).CounterSamples | Where-Object {{ $_.InstanceName -match '{pid_regex}' }} | ForEach-Object {{ $game += [math]::Round($_.CookedValue / 1MB) }}; \
         $adp=(Get-Counter '\\GPU Adapter Memory(*)\\Dedicated Usage' -ErrorAction SilentlyContinue).CounterSamples | Measure-Object -Property CookedValue -Sum; \
         $adpMb = if ($adp -and $adp.Sum -gt 0) {{ [math]::Round($adp.Sum / 1MB) }} else {{ -1 }}; \
         Write-Output \"$game|$adpMb\""
    );
    let mut cmd = Command::new("powershell");
    cmd.creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-Command", &script]);
    let Ok(out) = cmd.output() else {
        return (None, None);
    };
    if !out.status.success() {
        return (None, None);
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let parts: Vec<&str> = text.split('|').collect();
    if parts.len() == 2 {
        let game_mb = parts[0].trim().parse::<u64>().ok();
        let adp_mb = parts[1]
            .trim()
            .parse::<i64>()
            .ok()
            .filter(|&v| v >= 0)
            .map(|v| v as u64);
        (game_mb, adp_mb)
    } else {
        (None, None)
    }
}

#[cfg(not(windows))]
fn query_pdh_game_process_vram_mb(_game_pids: &[u32]) -> (Option<u64>, Option<u64>) {
    (None, None)
}

pub fn inspect_background_vram() -> BackgroundVramReport {
    let (gpu_used_mb, gpu_total_mb, gpu_free_mb) = query_nvidia_vram_usage();
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let mut game_pids: Vec<u32> = Vec::new();
    let mut grouped: std::collections::BTreeMap<String, HeavyBackgroundApp> =
        std::collections::BTreeMap::new();
    for (pid, proc_) in sys.processes() {
        let raw_name = proc_.name().to_string_lossy().to_string();
        let cmd_args: Vec<String> = proc_
            .cmd()
            .iter()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        if crate::process::is_larp_game_process(&raw_name, &cmd_args) {
            game_pids.push(pid.as_u32());
        }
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
                auto_respawns_note: if canon_key == "nvidia overlay.exe" {
                    Some(
                        "Reaberto automaticamente pelo nvcontainer.exe — desligue em NVIDIA App → Configurações → Recursos → Sobreposição."
                            .to_string(),
                    )
                } else {
                    None
                },
            });
        entry.instance_count += 1;
        entry.ram_mb = entry.ram_mb.saturating_add(ram_mb);
    }

    let game_running = !game_pids.is_empty();
    let (game_process_vram_mb, pdh_adapter_used_mb) = if game_running {
        query_pdh_game_process_vram_mb(&game_pids)
    } else {
        (None, None)
    };
    let effective_adapter_used = gpu_used_mb.or(pdh_adapter_used_mb);
    let non_game_vram_mb =
        compute_non_game_vram_mb(effective_adapter_used, game_process_vram_mb, game_running);
    let vram_measurement_source = if game_running {
        "nvidia-smi global menos PDH GPU Process Memory (larp.exe)".to_string()
    } else if gpu_used_mb.is_some() {
        "nvidia-smi (uso dedicado global da GPU sem jogo aberto)".to_string()
    } else {
        "indisponível".to_string()
    };

    let mut heavy_apps: Vec<HeavyBackgroundApp> = grouped.into_values().collect();
    heavy_apps.sort_by(|a, b| b.ram_mb.cmp(&a.ram_mb));

    BackgroundVramReport {
        gpu_used_mb: effective_adapter_used,
        gpu_total_mb,
        gpu_free_mb,
        game_running,
        game_process_vram_mb,
        non_game_vram_mb,
        vram_measurement_source,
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

    let mut before_count = 0usize;
    let mut killed = 0usize;
    let mut killed_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (_pid, proc_) in sys.processes() {
        let name = proc_.name().to_string_lossy().to_string();
        let lower = name.to_ascii_lowercase();
        if allowed_targets.contains(&lower) {
            before_count += 1;
            if proc_.kill() {
                killed += 1;
            }
            killed_names.insert(name);
        }
    }

    #[cfg(windows)]
    if !killed_names.is_empty() {
        for image_name in killed_names {
            let mut cmd = Command::new("taskkill");
            cmd.creation_flags(CREATE_NO_WINDOW)
                .args(["/IM", &image_name, "/F", "/T"]);
            let _ = cmd.output();
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let after_count = sys
            .processes()
            .values()
            .filter(|p| {
                let lower = p.name().to_string_lossy().to_ascii_lowercase();
                allowed_targets.contains(&lower)
            })
            .count();
        return before_count.saturating_sub(after_count).max(killed);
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

    #[test]
    fn memory_topology_detects_asymmetric_flex_mode() {
        let asym = analyze_memory_topology(vec![
            MemoryModuleInfo {
                slot: "DIMM0".into(),
                manufacturer: "Kingston".into(),
                part_number: "8G-A".into(),
                capacity_mb: 8192,
                speed_mts: 2667,
            },
            MemoryModuleInfo {
                slot: "DIMM1".into(),
                manufacturer: "Kingston".into(),
                part_number: "32G-B".into(),
                capacity_mb: 32768,
                speed_mts: 2667,
            },
            MemoryModuleInfo {
                slot: "DIMM2".into(),
                manufacturer: "Kingston".into(),
                part_number: "8G-C".into(),
                capacity_mb: 8192,
                speed_mts: 2667,
            },
        ]);
        assert!(asym.is_asymmetric_flex_mode);
        assert_eq!(asym.total_slots_used, 3);
        assert_eq!(asym.effective_speed_mts, Some(2667));

        let sym = analyze_memory_topology(vec![
            MemoryModuleInfo {
                slot: "DIMM0".into(),
                manufacturer: "Kingston".into(),
                part_number: "16G-A".into(),
                capacity_mb: 16384,
                speed_mts: 3200,
            },
            MemoryModuleInfo {
                slot: "DIMM1".into(),
                manufacturer: "Kingston".into(),
                part_number: "16G-B".into(),
                capacity_mb: 16384,
                speed_mts: 3200,
            },
        ]);
        assert!(!sym.is_asymmetric_flex_mode);
        assert_eq!(sym.effective_speed_mts, Some(3200));
    }

    #[test]
    fn non_game_vram_subtracts_game_and_respects_4gb_threshold() {
        assert_eq!(compute_non_game_vram_mb(Some(7200), Some(6000), true), Some(1200));
        assert_eq!(compute_non_game_vram_mb(Some(7200), None, true), None);
        assert_eq!(compute_non_game_vram_mb(Some(4500), None, false), Some(4500));
        assert!(compute_non_game_vram_mb(Some(1800), None, false).unwrap() <= 4096);
    }

    #[test]
    fn monitor_resolver_falls_back_to_primary_when_saved_disconnected() {
        let monitors = vec![
            MonitorDisplayInfo {
                id: "\\\\.\\DISPLAY1".into(),
                friendly_name: "Primary".into(),
                index: 1,
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                work_x: 0,
                work_y: 0,
                work_width: 1920,
                work_height: 1040,
                is_primary: true,
            },
            MonitorDisplayInfo {
                id: "\\\\.\\DISPLAY2".into(),
                friendly_name: "Secondary 4K".into(),
                index: 2,
                x: 1920,
                y: 0,
                width: 3840,
                height: 2160,
                work_x: 1920,
                work_y: 0,
                work_width: 3840,
                work_height: 2120,
                is_primary: false,
            },
        ];
        let (sel, fell_back) = resolve_target_monitor("\\\\.\\DISPLAY2", &monitors);
        assert!(!fell_back);
        assert_eq!(sel.unwrap().id, "\\\\.\\DISPLAY2");

        let (fb, fell_back2) = resolve_target_monitor("\\\\.\\DISPLAY99", &monitors);
        assert!(fell_back2);
        assert!(fb.unwrap().is_primary);
    }
}
