use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::config::LauncherConfig;

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;

/// Official Discord Detectable Application ID for Grand Theft Auto VI so Rich Presence
/// works out of the box even when the user leaves `discord_app_id` blank.
pub const DEFAULT_DISCORD_APP_ID: &str = "1445160676522856458";

#[derive(Debug, Clone, Serialize)]
pub struct DiscordRpcStatus {
    pub enabled: bool,
    pub connected: bool,
    pub discord_running: bool,
    pub has_app_id: bool,
    pub activity_summary: String,
    pub last_error: Option<String>,
}

#[derive(Default)]
pub struct DiscordRpcManager {
    pipe: Option<File>,
    connected_app_id: String,
    launcher_start_epoch: Option<u64>,
    session_start_epoch: Option<u64>,
    last_signature: String,
    last_error: Option<String>,
}

pub fn encode_ipc_frame(opcode: u32, payload_json: &str) -> Vec<u8> {
    let body = payload_json.as_bytes();
    let mut out = Vec::with_capacity(8 + body.len());
    out.extend_from_slice(&opcode.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
    out
}

pub fn decode_ipc_frame_header(header: &[u8; 8]) -> (u32, u32) {
    let op = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
    let len = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
    (op, len)
}

pub fn build_set_activity_payload_for_app_id(
    pid: u32,
    nonce: &str,
    game_running: bool,
    larp_version: &str,
    console_label: &str,
    res_label: &str,
    fps_label: &str,
    start_epoch: Option<u64>,
    include_assets: bool,
) -> String {
    let app_ver = env!("CARGO_PKG_VERSION");
    let ver_clean = if larp_version.trim().is_empty() || larp_version == "—" {
        "LARP".to_string()
    } else if larp_version.trim().starts_with('v') {
        format!("LARP {}", larp_version.trim())
    } else {
        format!("LARP v{}", larp_version.trim())
    };

    let activity = if game_running {
        let mut obj = serde_json::json!({
            "details": "Jogando Grand Theft Auto VI",
            "state": format!("{console_label} ({res_label} · {fps_label}) · via Nexus LARP Launcher ({ver_clean})"),
            "timestamps": {
                "start": start_epoch.unwrap_or_else(unix_now)
            },
            "instance": false
        });
        if include_assets {
            obj["assets"] = serde_json::json!({
                "large_image": "gta_vi",
                "large_text": "Grand Theft Auto VI (LARP)",
                "small_image": "nexus_logo",
                "small_text": format!("Nexus LARP Launcher v{app_ver}")
            });
        }
        obj
    } else {
        let mut obj = serde_json::json!({
            "details": format!("No Nexus LARP Launcher v{app_ver}"),
            "state": format!("Launcher aberto · {ver_clean} ({console_label})"),
            "instance": false
        });
        if let Some(ts) = start_epoch {
            obj["timestamps"] = serde_json::json!({ "start": ts });
        }
        if include_assets {
            obj["assets"] = serde_json::json!({
                "large_image": "gta_vi",
                "large_text": format!("Nexus LARP Launcher v{app_ver}")
            });
        }
        obj
    };

    serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": pid,
            "activity": activity
        },
        "nonce": nonce
    })
    .to_string()
}

pub fn build_set_activity_payload(
    pid: u32,
    nonce: &str,
    game_running: bool,
    larp_version: &str,
    console_label: &str,
    res_label: &str,
    fps_label: &str,
    start_epoch: Option<u64>,
) -> String {
    build_set_activity_payload_for_app_id(
        pid,
        nonce,
        game_running,
        larp_version,
        console_label,
        res_label,
        fps_label,
        start_epoch,
        true,
    )
}

pub fn build_clear_activity_payload(pid: u32, nonce: &str) -> String {
    serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": pid
        },
        "nonce": nonce
    })
    .to_string()
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(windows)]
pub fn is_discord_pipe_available() -> bool {
    for idx in 0..10 {
        let pipe_path = format!(r"\\.\pipe\discord-ipc-{idx}");
        if Path::new(&pipe_path).exists() {
            return true;
        }
    }
    false
}

#[cfg(not(windows))]
pub fn is_discord_pipe_available() -> bool {
    false
}

#[cfg(windows)]
fn open_discord_ipc_pipe() -> Option<File> {
    for idx in 0..10 {
        let pipe_path = format!(r"\\.\pipe\discord-ipc-{idx}");
        if !Path::new(&pipe_path).exists() {
            continue;
        }
        if let Ok(file) = OpenOptions::new().read(true).write(true).open(&pipe_path) {
            return Some(file);
        }
    }
    None
}

#[cfg(not(windows))]
fn open_discord_ipc_pipe() -> Option<File> {
    None
}

fn send_and_drain(file: &mut File, opcode: u32, json: &str) -> Result<(), String> {
    let frame = encode_ipc_frame(opcode, json);
    file.write_all(&frame).map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;

    let mut hdr = [0u8; 8];
    file.read_exact(&mut hdr).map_err(|e| e.to_string())?;
    let (_resp_op, resp_len) = decode_ipc_frame_header(&hdr);
    if resp_len > 0 && resp_len < 1_048_576 {
        let mut buf = vec![0u8; resp_len as usize];
        file.read_exact(&mut buf).map_err(|e| e.to_string())?;
        if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&buf) {
            if val.get("evt").and_then(|v| v.as_str()) == Some("ERROR") {
                let msg = val
                    .get("data")
                    .and_then(|d| d.get("message"))
                    .and_then(|m| m.as_str())
                    .unwrap_or("Discord IPC rejeitou a atividade");
                return Err(msg.to_string());
            }
        }
    }
    Ok(())
}

impl DiscordRpcManager {
    pub fn disconnect(&mut self) {
        if let Some(mut f) = self.pipe.take() {
            let pid = std::process::id();
            let clear = build_clear_activity_payload(pid, "clear");
            let _ = send_and_drain(&mut f, OP_FRAME, &clear);
            let close_frame = encode_ipc_frame(OP_CLOSE, "{}");
            let _ = f.write_all(&close_frame);
            let _ = f.flush();
        }
        self.connected_app_id.clear();
        self.last_signature.clear();
        self.launcher_start_epoch = None;
        self.session_start_epoch = None;
    }

    pub fn sync_presence(
        &mut self,
        cfg: &LauncherConfig,
        game_running: bool,
        larp_version: &str,
        console_label: &str,
        res_label: &str,
        fps_label: &str,
    ) -> DiscordRpcStatus {
        let custom_app_id = cfg.discord_app_id.trim().to_string();
        let include_assets = !custom_app_id.is_empty();
        let app_id = if custom_app_id.is_empty() {
            DEFAULT_DISCORD_APP_ID.to_string()
        } else {
            custom_app_id
        };
        let discord_running = is_discord_pipe_available();

        if !cfg.discord_rpc_enabled {
            self.disconnect();
            self.last_error = None;
            return DiscordRpcStatus {
                enabled: false,
                connected: false,
                discord_running,
                has_app_id: true,
                activity_summary: "Desativado".into(),
                last_error: None,
            };
        }

        if !discord_running {
            self.disconnect();
            self.last_error = None;
            return DiscordRpcStatus {
                enabled: true,
                connected: false,
                discord_running: false,
                has_app_id: true,
                activity_summary: "Discord fechado — aguardando abrir o Discord".into(),
                last_error: None,
            };
        }

        if game_running {
            if self.session_start_epoch.is_none() {
                self.session_start_epoch = Some(unix_now());
            }
        } else {
            self.session_start_epoch = None;
            if self.launcher_start_epoch.is_none() {
                self.launcher_start_epoch = Some(unix_now());
            }
        }

        let summary = if game_running {
            format!("Jogando Grand Theft Auto VI · {console_label} ({res_label} · {fps_label})")
        } else {
            format!("No Nexus LARP Launcher · LARP {larp_version} ({console_label})")
        };

        if self.pipe.is_none() || self.connected_app_id != app_id {
            self.disconnect();
            if let Some(mut f) = open_discord_ipc_pipe() {
                let hs = serde_json::json!({ "v": 1, "client_id": app_id }).to_string();
                match send_and_drain(&mut f, OP_HANDSHAKE, &hs) {
                    Ok(()) => {
                        self.pipe = Some(f);
                        self.connected_app_id = app_id.clone();
                        self.last_error = None;
                    }
                    Err(e) => {
                        self.last_error = Some(format!("Handshake Discord RPC falhou: {e}"));
                        return DiscordRpcStatus {
                            enabled: true,
                            connected: false,
                            discord_running: true,
                            has_app_id: true,
                            activity_summary: summary,
                            last_error: self.last_error.clone(),
                        };
                    }
                }
            }
        }

        let sig = format!(
            "{app_id}|{include_assets}|{game_running}|{larp_version}|{console_label}|{res_label}|{fps_label}"
        );
        if let Some(ref mut f) = self.pipe {
            if sig != self.last_signature {
                let effective_start = if game_running {
                    self.session_start_epoch
                } else {
                    self.launcher_start_epoch
                };
                let payload = build_set_activity_payload_for_app_id(
                    std::process::id(),
                    "nexus-activity",
                    game_running,
                    larp_version,
                    console_label,
                    res_label,
                    fps_label,
                    effective_start,
                    include_assets,
                );
                if let Err(e) = send_and_drain(f, OP_FRAME, &payload) {
                    self.pipe = None;
                    self.connected_app_id.clear();
                    self.last_signature.clear();
                    self.last_error = Some(format!("Conexão Discord IPC encerrada: {e}"));
                } else {
                    self.last_signature = sig;
                    self.last_error = None;
                }
            }
        }

        DiscordRpcStatus {
            enabled: true,
            connected: self.pipe.is_some(),
            discord_running: true,
            has_app_id: true,
            activity_summary: summary,
            last_error: self.last_error.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_decodes_discord_ipc_frames() {
        let json = r#"{"v":1,"client_id":"12345"}"#;
        let frame = encode_ipc_frame(OP_HANDSHAKE, json);
        assert_eq!(frame.len(), 8 + json.len());
        let hdr: [u8; 8] = frame[..8].try_into().unwrap();
        let (op, len) = decode_ipc_frame_header(&hdr);
        assert_eq!(op, OP_HANDSHAKE);
        assert_eq!(len as usize, json.len());
        assert_eq!(std::str::from_utf8(&frame[8..]).unwrap(), json);
    }

    #[test]
    fn builds_valid_playing_and_idle_activity_payloads() {
        let playing = build_set_activity_payload(
            4242,
            "n1",
            true,
            "v1.2.4",
            "Xbox Series S",
            "1080p",
            "60 FPS",
            Some(1700000000),
        );
        let parsed: serde_json::Value = serde_json::from_str(&playing).unwrap();
        assert_eq!(parsed["cmd"], "SET_ACTIVITY");
        assert_eq!(parsed["args"]["pid"], 4242);
        assert_eq!(
            parsed["args"]["activity"]["details"].as_str().unwrap(),
            "Jogando Grand Theft Auto VI"
        );
        assert!(parsed["args"]["activity"]["state"]
            .as_str()
            .unwrap()
            .contains("Xbox Series S"));
        assert!(parsed["args"]["activity"]["state"]
            .as_str()
            .unwrap()
            .contains("Nexus LARP Launcher"));
        assert_eq!(parsed["args"]["activity"]["timestamps"]["start"], 1700000000);

        let idle = build_set_activity_payload(
            4242,
            "n2",
            false,
            "v1.3.0",
            "Xbox Series S",
            "936p",
            "60 FPS",
            Some(1699999000),
        );
        let parsed_idle: serde_json::Value = serde_json::from_str(&idle).unwrap();
        assert!(parsed_idle["args"]["activity"]["details"]
            .as_str()
            .unwrap()
            .contains("No Nexus LARP Launcher"));
        assert_eq!(
            parsed_idle["args"]["activity"]["timestamps"]["start"],
            1699999000
        );
        assert!(parsed_idle["args"]["activity"]["state"]
            .as_str()
            .unwrap()
            .contains("Launcher aberto"));
        assert!(parsed_idle["args"]["activity"]["state"]
            .as_str()
            .unwrap()
            .contains("LARP v1.3.0"));
    }

    #[test]
    fn default_discord_app_id_works_without_custom_assets() {
        assert_eq!(DEFAULT_DISCORD_APP_ID, "1445160676522856458");
        let payload = build_set_activity_payload_for_app_id(
            9999,
            "n3",
            true,
            "1.2.4",
            "Xbox Series S",
            "720p",
            "60 FPS",
            Some(1700000100),
            false,
        );
        let parsed: serde_json::Value = serde_json::from_str(&payload).unwrap();
        assert!(parsed["args"]["activity"]["assets"].is_null());
        assert_eq!(parsed["args"]["activity"]["instance"], false);
    }

    #[test]
    #[ignore]
    fn live_discord_ipc_handshake_and_set_activity() {
        let mut mgr = DiscordRpcManager::default();
        let mut cfg = LauncherConfig::default();
        cfg.discord_rpc_enabled = true;
        cfg.discord_app_id.clear();
        let status = mgr.sync_presence(
            &cfg,
            false,
            "v1.2.4",
            "Xbox Series S",
            "720p",
            "60 FPS",
        );
        assert!(status.discord_running, "Discord IPC pipe not available");
        assert!(
            status.connected,
            "Expected live Discord RPC connection, got error: {:?}",
            status.last_error
        );
        assert!(status.last_error.is_none());
        mgr.disconnect();
    }
}
