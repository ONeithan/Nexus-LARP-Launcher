use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ConnectedControllerInfo {
    pub slot: u32,
    pub connected: bool,
    pub display_name: String,
    pub vendor_hint: String, // "8bitdo" | "xbox" | "playstation" | "xinput"
    pub xinput_compatible: bool,
    pub connection_type: String,
    pub battery_type: String,
    pub battery_level: String,
    pub supports_vibration: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ControllersStatusReport {
    pub checked_at: String,
    pub any_connected: bool,
    pub controllers: Vec<ConnectedControllerInfo>,
    pub pnp_device_names: Vec<String>,
    pub sdl3_present: bool,
    pub sdl3_note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ControllerLiveState {
    pub slot: u32,
    pub connected: bool,
    pub packet_number: u32,
    pub a: bool,
    pub b: bool,
    pub x: bool,
    pub y: bool,
    pub lb: bool,
    pub rb: bool,
    pub back: bool,
    pub start: bool,
    pub ls: bool,
    pub rs: bool,
    pub dpad_up: bool,
    pub dpad_down: bool,
    pub dpad_left: bool,
    pub dpad_right: bool,
    pub lt: f32,
    pub rt: f32,
    pub lx: f32,
    pub ly: f32,
    pub rx: f32,
    pub ry: f32,
}

#[derive(Debug, Clone)]
pub struct RawGamepadHint {
    pub vendor_id: u32,
    pub product_id: u32,
    pub device_path: String,
}

static HID_CACHE: Mutex<Option<(Instant, Vec<RawGamepadHint>)>> = Mutex::new(None);

#[cfg(windows)]
fn query_raw_hid_gamepads() -> Vec<RawGamepadHint> {
    if let Ok(guard) = HID_CACHE.lock() {
        if let Some((at, ref cached)) = *guard {
            if at.elapsed() < Duration::from_millis(800) {
                return cached.clone();
            }
        }
    }

    use windows::Win32::UI::Input::{
        GetRawInputDeviceInfoW, GetRawInputDeviceList, RAWINPUTDEVICELIST, RIDI_DEVICEINFO,
        RIDI_DEVICENAME, RID_DEVICE_INFO, RIM_TYPEHID,
    };

    let mut out = Vec::new();
    let mut num_devices: u32 = 0;
    let struct_size = std::mem::size_of::<RAWINPUTDEVICELIST>() as u32;
    let rc0 = unsafe { GetRawInputDeviceList(None, &mut num_devices, struct_size) };
    if rc0 == u32::MAX || num_devices == 0 {
        return out;
    }

    let mut list = vec![RAWINPUTDEVICELIST::default(); num_devices as usize];
    let rc1 = unsafe {
        GetRawInputDeviceList(Some(list.as_mut_ptr()), &mut num_devices, struct_size)
    };
    if rc1 == u32::MAX {
        return out;
    }

    for dev in list.into_iter().take(rc1 as usize) {
        if dev.dwType != RIM_TYPEHID {
            continue;
        }
        let mut info = RID_DEVICE_INFO {
            cbSize: std::mem::size_of::<RID_DEVICE_INFO>() as u32,
            ..Default::default()
        };
        let mut info_size = info.cbSize;
        let rc_info = unsafe {
            GetRawInputDeviceInfoW(
                dev.hDevice,
                RIDI_DEVICEINFO,
                Some(&mut info as *mut RID_DEVICE_INFO as *mut core::ffi::c_void),
                &mut info_size,
            )
        };
        if rc_info == u32::MAX {
            continue;
        }
        let hid = unsafe { info.Anonymous.hid };
        // Generic Desktop Page (0x01): Joystick (0x04), Gamepad (0x05), Multi-axis (0x08)
        if hid.usUsagePage != 0x01 || !matches!(hid.usUsage, 0x04 | 0x05 | 0x08) {
            continue;
        }

        let mut name_len: u32 = 0;
        let _ = unsafe { GetRawInputDeviceInfoW(dev.hDevice, RIDI_DEVICENAME, None, &mut name_len) };
        let mut path_str = String::new();
        if name_len > 0 && name_len < 4096 {
            let mut buf = vec![0u16; name_len as usize];
            let got = unsafe {
                GetRawInputDeviceInfoW(
                    dev.hDevice,
                    RIDI_DEVICENAME,
                    Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
                    &mut name_len,
                )
            };
            if got != u32::MAX {
                let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                path_str = String::from_utf16_lossy(&buf[..end]);
            }
        }

        out.push(RawGamepadHint {
            vendor_id: hid.dwVendorId,
            product_id: hid.dwProductId,
            device_path: path_str,
        });
    }

    if let Ok(mut guard) = HID_CACHE.lock() {
        *guard = Some((Instant::now(), out.clone()));
    }
    out
}

#[cfg(not(windows))]
fn query_raw_hid_gamepads() -> Vec<RawGamepadHint> {
    Vec::new()
}

pub fn classify_raw_gamepad(vendor_id: u32, device_path: &str) -> (&'static str, &'static str) {
    let up = device_path.to_ascii_uppercase();
    if vendor_id == 0x2DC8 || up.contains("VID_2DC8") || up.contains("8BITDO") {
        ("8bitdo", "8BitDo Ultimate / Controller")
    } else if vendor_id == 0x045E || up.contains("VID_045E") {
        ("xbox", "Controle Xbox")
    } else if vendor_id == 0x054C || up.contains("VID_054C") {
        ("playstation", "Controle PlayStation / DualSense")
    } else if vendor_id == 0x057E || up.contains("VID_057E") {
        ("xinput", "Controle Nintendo Switch Pro / HID")
    } else {
        ("xinput", "Controle Gamepad compatível")
    }
}

fn infer_vendor_and_name(slot: u32, hints: &[RawGamepadHint], wireless: bool) -> (String, String) {
    for h in hints {
        let (vendor, label) = classify_raw_gamepad(h.vendor_id, &h.device_path);
        if vendor != "xinput" {
            let mode_suffix = if vendor == "xbox" && wireless {
                " (Wireless)"
            } else {
                " (Modo XInput)"
            };
            return (vendor.to_string(), format!("{label}{mode_suffix} — Slot {}", slot + 1));
        }
    }
    (
        "xinput".to_string(),
        format!("Controle XInput compatível — Slot {}", slot + 1),
    )
}

pub fn decode_stick_axis(raw: i16, deadzone: i16) -> f32 {
    let val = raw as i32;
    let dz = deadzone as i32;
    if val.abs() <= dz {
        return 0.0;
    }
    if val > 0 {
        ((val - dz) as f32 / (32767 - dz) as f32).clamp(0.0, 1.0)
    } else {
        ((val + dz) as f32 / (32768 - dz) as f32).clamp(-1.0, 0.0)
    }
}

pub fn decode_xinput_state_fields(
    slot: u32,
    connected: bool,
    packet_number: u32,
    buttons: u16,
    b_left_trigger: u8,
    b_right_trigger: u8,
    thumb_lx: i16,
    thumb_ly: i16,
    thumb_rx: i16,
    thumb_ry: i16,
) -> ControllerLiveState {
    ControllerLiveState {
        slot,
        connected,
        packet_number,
        dpad_up: (buttons & 0x0001) != 0,
        dpad_down: (buttons & 0x0002) != 0,
        dpad_left: (buttons & 0x0004) != 0,
        dpad_right: (buttons & 0x0008) != 0,
        start: (buttons & 0x0010) != 0,
        back: (buttons & 0x0020) != 0,
        ls: (buttons & 0x0040) != 0,
        rs: (buttons & 0x0080) != 0,
        lb: (buttons & 0x0100) != 0,
        rb: (buttons & 0x0200) != 0,
        a: (buttons & 0x1000) != 0,
        b: (buttons & 0x2000) != 0,
        x: (buttons & 0x4000) != 0,
        y: (buttons & 0x8000) != 0,
        lt: if b_left_trigger < 30 {
            0.0
        } else {
            (b_left_trigger as f32 / 255.0).clamp(0.0, 1.0)
        },
        rt: if b_right_trigger < 30 {
            0.0
        } else {
            (b_right_trigger as f32 / 255.0).clamp(0.0, 1.0)
        },
        lx: decode_stick_axis(thumb_lx, 3200),
        ly: decode_stick_axis(thumb_ly, 3200),
        rx: decode_stick_axis(thumb_rx, 3200),
        ry: decode_stick_axis(thumb_ry, 3200),
    }
}

#[cfg(windows)]
pub fn get_controllers_status(larp_dir: &str) -> ControllersStatusReport {
    use windows::Win32::UI::Input::XboxController::{
        XInputGetBatteryInformation, XInputGetCapabilities, XInputGetState, BATTERY_DEVTYPE_GAMEPAD,
        BATTERY_LEVEL_EMPTY, BATTERY_LEVEL_FULL, BATTERY_LEVEL_LOW, BATTERY_LEVEL_MEDIUM,
        BATTERY_TYPE_ALKALINE, BATTERY_TYPE_DISCONNECTED, BATTERY_TYPE_NIMH, BATTERY_TYPE_WIRED,
        XINPUT_BATTERY_INFORMATION, XINPUT_CAPS_WIRELESS, XINPUT_CAPABILITIES,
        XINPUT_FLAG_GAMEPAD, XINPUT_STATE,
    };

    let sdl3_present = Path::new(larp_dir.trim())
        .join("bin")
        .join("SDL3.dll")
        .is_file();

    let raw_hints = query_raw_hid_gamepads();
    let mut controllers = Vec::new();

    for slot in 0..4u32 {
        let mut state = XINPUT_STATE::default();
        let rc = unsafe { XInputGetState(slot, &mut state) };
        if rc != 0 {
            continue;
        }

        let mut caps = XINPUT_CAPABILITIES::default();
        let caps_rc = unsafe { XInputGetCapabilities(slot, XINPUT_FLAG_GAMEPAD, &mut caps) };
        let wireless = if caps_rc == 0 {
            (caps.Flags.0 & XINPUT_CAPS_WIRELESS.0) != 0
        } else {
            false
        };
        let supports_vibration = true;

        let mut batt = XINPUT_BATTERY_INFORMATION::default();
        let batt_rc = unsafe { XInputGetBatteryInformation(slot, BATTERY_DEVTYPE_GAMEPAD, &mut batt) };

        let (battery_type, battery_level, conn_type) = if batt_rc == 0 {
            let bt = match batt.BatteryType {
                x if x == BATTERY_TYPE_WIRED => "Com fio (USB)".to_string(),
                x if x == BATTERY_TYPE_ALKALINE => "Pilha / Bateria".to_string(),
                x if x == BATTERY_TYPE_NIMH => "Bateria recarregável".to_string(),
                x if x == BATTERY_TYPE_DISCONNECTED => "Não reportado".to_string(),
                _ => "Não informado pelo driver".to_string(),
            };
            let bl = match batt.BatteryLevel {
                x if x == BATTERY_LEVEL_FULL => "Cheia".to_string(),
                x if x == BATTERY_LEVEL_MEDIUM => "Média".to_string(),
                x if x == BATTERY_LEVEL_LOW => "Baixa".to_string(),
                x if x == BATTERY_LEVEL_EMPTY => "Crítica".to_string(),
                _ => "Indisponível".to_string(),
            };
            let ct = if batt.BatteryType == BATTERY_TYPE_WIRED && !wireless {
                "Cabo USB / Receptor".to_string()
            } else if wireless {
                "Sem fio / 2.4GHz / Bluetooth".to_string()
            } else {
                "XInput (USB ou Dongle 2.4G)".to_string()
            };
            (bt, bl, ct)
        } else {
            (
                "Indisponível".to_string(),
                "Indisponível".to_string(),
                if wireless {
                    "Sem fio".to_string()
                } else {
                    "XInput".to_string()
                },
            )
        };

        let (vendor_hint, display_name) = infer_vendor_and_name(slot, &raw_hints, wireless);

        controllers.push(ConnectedControllerInfo {
            slot,
            connected: true,
            display_name,
            vendor_hint,
            xinput_compatible: true,
            connection_type: conn_type,
            battery_type,
            battery_level,
            supports_vibration,
        });
    }

    // Correção do falso-negativo: se XInput ainda não acordou (controle sem fio em standby ou DualSense/HID),
    // reporta o dispositivo HID conectado via RawInput em vez de dizer "Desconectado".
    if controllers.is_empty() && !raw_hints.is_empty() {
        for (idx, h) in raw_hints.iter().take(4).enumerate() {
            let (vendor, label) = classify_raw_gamepad(h.vendor_id, &h.device_path);
            let is_xinput_iface = h.device_path.to_ascii_uppercase().contains("IG_");
            let note = if is_xinput_iface {
                "XInput Standby (USB/2.4G) — pressione qualquer botão".to_string()
            } else {
                "HID nativo (USB / Bluetooth)".to_string()
            };
            controllers.push(ConnectedControllerInfo {
                slot: idx as u32,
                connected: true,
                display_name: format!("{label} — HID"),
                vendor_hint: vendor.to_string(),
                xinput_compatible: is_xinput_iface,
                connection_type: note,
                battery_type: "Driver HID".to_string(),
                battery_level: "Pronto".to_string(),
                supports_vibration: is_xinput_iface,
            });
        }
    }

    let pnp_device_names = raw_hints
        .into_iter()
        .map(|h| format!("VID_{:04X}:PID_{:04X} ({})", h.vendor_id, h.product_id, h.device_path))
        .collect();

    let sdl3_note = if sdl3_present {
        "bin\\SDL3.dll está presente: controles adicionais via SDL3 ativos (observação: quando SDL3.dll está presente, o suporte nativo playstation.rs de gatilhos adaptativos do DualSense é substituído pelo SDL3). Controles Xbox e 8BitDo continuam funcionando via XInput/SDL3.".to_string()
    } else {
        "bin\\SDL3.dll ausente (normal e esperado para Xbox e 8BitDo): o LARP usa XInput nativo para controles Xbox/8BitDo e HID nativo para DualSense/DualShock 4. SDL3.dll só é necessária para controles alternativos que não usam XInput.".to_string()
    };

    ControllersStatusReport {
        checked_at: chrono::Local::now().to_rfc3339(),
        any_connected: !controllers.is_empty(),
        controllers,
        pnp_device_names,
        sdl3_present,
        sdl3_note,
    }
}

#[cfg(not(windows))]
pub fn get_controllers_status(_larp_dir: &str) -> ControllersStatusReport {
    ControllersStatusReport {
        checked_at: chrono::Local::now().to_rfc3339(),
        any_connected: false,
        controllers: Vec::new(),
        pnp_device_names: Vec::new(),
        sdl3_present: false,
        sdl3_note: "XInput disponível apenas no Windows.".to_string(),
    }
}

#[cfg(windows)]
pub fn poll_controller_live(slot: u32) -> ControllerLiveState {
    use windows::Win32::UI::Input::XboxController::{XInputGetState, XINPUT_STATE};
    if slot >= 4 {
        return decode_xinput_state_fields(slot, false, 0, 0, 0, 0, 0, 0, 0, 0);
    }
    let mut state = XINPUT_STATE::default();
    let rc = unsafe { XInputGetState(slot, &mut state) };
    if rc != 0 {
        return decode_xinput_state_fields(slot, false, 0, 0, 0, 0, 0, 0, 0, 0);
    }
    let gp = state.Gamepad;
    decode_xinput_state_fields(
        slot,
        true,
        state.dwPacketNumber,
        gp.wButtons.0,
        gp.bLeftTrigger,
        gp.bRightTrigger,
        gp.sThumbLX,
        gp.sThumbLY,
        gp.sThumbRX,
        gp.sThumbRY,
    )
}

#[cfg(not(windows))]
pub fn poll_controller_live(slot: u32) -> ControllerLiveState {
    decode_xinput_state_fields(slot, false, 0, 0, 0, 0, 0, 0, 0, 0)
}

#[cfg(windows)]
pub fn test_controller_vibration(
    slot: u32,
    left_motor: u16,
    right_motor: u16,
    duration_ms: u64,
) -> Result<(), String> {
    use windows::Win32::UI::Input::XboxController::{XInputSetState, XINPUT_VIBRATION};
    if slot >= 4 {
        return Err("Slot XInput inválido (use 0..3).".to_string());
    }
    let clamped_ms = duration_ms.clamp(80, 1800);
    let vib_on = XINPUT_VIBRATION {
        wLeftMotorSpeed: left_motor,
        wRightMotorSpeed: right_motor,
    };
    let rc = unsafe { XInputSetState(slot, &vib_on) };
    if rc != 0 {
        return Err(format!("Nenhum controle ativo no slot {} (código XInput {rc}).", slot + 1));
    }
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(clamped_ms));
        let vib_off = XINPUT_VIBRATION {
            wLeftMotorSpeed: 0,
            wRightMotorSpeed: 0,
        };
        unsafe {
            let _ = XInputSetState(slot, &vib_off);
        }
    });
    Ok(())
}

#[cfg(not(windows))]
pub fn test_controller_vibration(
    _slot: u32,
    _left_motor: u16,
    _right_motor: u16,
    _duration_ms: u64,
) -> Result<(), String> {
    Err("Vibração XInput disponível apenas no Windows.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_xinput_buttons_triggers_and_sticks() {
        let state = decode_xinput_state_fields(
            0,
            true,
            42,
            0x1000 | 0x0100 | 0x0001, // A + LB + DPadUp
            255,
            128,
            32767,
            0,
            -32768,
            1000, // dentro da deadzone
        );
        assert!(state.connected);
        assert!(state.a);
        assert!(state.lb);
        assert!(state.dpad_up);
        assert!(!state.b);
        assert!((state.lt - 1.0).abs() < 0.001);
        assert!((state.rt - (128.0 / 255.0)).abs() < 0.01);
        assert!((state.lx - 1.0).abs() < 0.001);
        assert_eq!(state.ly, 0.0);
        assert!((state.rx + 1.0).abs() < 0.001);
        assert_eq!(state.ry, 0.0);
    }

    #[test]
    fn classifies_raw_hid_gamepads_by_vid_and_path() {
        assert_eq!(
            classify_raw_gamepad(0x2DC8, r"\\?\HID#VID_2DC8&PID_3106&IG_00#7"),
            ("8bitdo", "8BitDo Ultimate / Controller")
        );
        assert_eq!(
            classify_raw_gamepad(0x045E, r"\\?\HID#VID_045E&PID_0B12#"),
            ("xbox", "Controle Xbox")
        );
        assert_eq!(
            classify_raw_gamepad(0x054C, r"\\?\HID#VID_054C&PID_0CE6#"),
            ("playstation", "Controle PlayStation / DualSense")
        );
    }
}
