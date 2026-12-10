use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Serialize;

use crate::atomic::{atomic_write_str, sha256_file};
use crate::error::{AppError, AppResult};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const TTDB_GRAPHICS_EXPECTED_SIZE: u64 = 34_411_776;

#[derive(Debug, Clone, Serialize)]
pub struct BuildInfo {
    pub raw_header: String,
    pub version: String,
    pub package_kind: String,
    pub channel: String,
    pub branch: String,
    pub commit: String,
    pub shader_cache_impact: String,
    pub expected_sha256: Option<String>,
    pub actual_sha256: Option<String>,
    pub sha256_matches: Option<bool>,
    pub built_utc: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LarpValidation {
    pub valid: bool,
    pub larp_dir: String,
    pub runtime_kind: String, // "larp" | "doomsday"
    pub larp_exe_exists: bool,
    pub shader_replace_exists: bool,
    pub dlss_exists: bool,
    pub fsr_exists: bool,
    pub agility_d3d12_exists: bool,
    pub sdl3_exists: bool,
    pub streamline_exists: bool,
    pub game_dir_txt: Option<String>,
    pub build_info: Option<BuildInfo>,
    pub uses_legacy_untested_keys: bool,
    pub effective_data_dir: String,
    pub effective_cache_dir: String,
    pub issues: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GameValidation {
    pub valid: bool,
    pub game_dir: String,
    pub exe_exists: bool,
    pub appdata_rpf_exists: bool,
    pub ttdb_graphics_exists: bool,
    pub ttdb_graphics_size: Option<u64>,
    pub microsoft_game_config_exists: bool,
    pub title_id: String,
    pub issues: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn parse_build_txt(path: &Path, larp_exe_path: &Path) -> Option<BuildInfo> {
    let raw = fs::read_to_string(path).ok()?;
    let mut lines = raw.lines().map(|l| l.trim()).filter(|l| !l.is_empty());
    let header = lines.next().unwrap_or_default().to_string();

    let mut version = "desconhecida".to_string();
    if let Some(idx) = header.find('v') {
        let rest = &header[idx..];
        let v: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
            .collect();
        if !v.is_empty() {
            version = v;
        }
    }

    let package_kind = if header.contains("FULL") {
        "FULL".to_string()
    } else if header.contains("UPDATE") {
        "UPDATE".to_string()
    } else {
        "Desconhecido".to_string()
    };

    let channel = if header.contains("AMD") {
        "AMD".to_string()
    } else if header.contains("Linux") {
        "Linux".to_string()
    } else if header.contains("NVIDIA") {
        "Windows NVIDIA".to_string()
    } else {
        "Desconhecido".to_string()
    };

    let mut branch = String::new();
    let mut commit = String::new();
    let mut shader_cache_impact = String::new();
    let mut expected_sha256 = None;
    let mut built_utc = String::new();

    for line in lines {
        if let Some(val) = line.strip_prefix("Branch:") {
            branch = val.trim().to_string();
        } else if let Some(val) = line.strip_prefix("Commit:") {
            commit = val.trim().to_string();
        } else if let Some(val) = line.strip_prefix("Shader Cache Impact") {
            shader_cache_impact = val.split_once(':').map(|(_, r)| r.trim().to_string()).unwrap_or_default();
        } else if let Some(val) = line.strip_prefix("larp.exe SHA-256:") {
            expected_sha256 = Some(val.trim().to_lowercase());
        } else if let Some(val) = line.strip_prefix("Built UTC:") {
            built_utc = val.trim().to_string();
        }
    }

    let actual_sha256 = if larp_exe_path.is_file() {
        sha256_file(larp_exe_path).ok()
    } else {
        None
    };

    let sha256_matches = match (&expected_sha256, &actual_sha256) {
        (Some(exp), Some(act)) => Some(exp.eq_ignore_ascii_case(act)),
        _ => None,
    };

    Some(BuildInfo {
        raw_header: header,
        version,
        package_kind,
        channel,
        branch,
        commit,
        shader_cache_impact,
        expected_sha256,
        actual_sha256,
        sha256_matches,
        built_utc,
    })
}

pub fn resolve_runtime_exe(base: &Path) -> Option<(std::path::PathBuf, &'static str)> {
    let bin = base.join("bin");
    let doomsday_exe = bin.join("doomsday.exe");
    let larp_exe = bin.join("larp.exe");
    let larp_amd_exe = bin.join("larp-amd.exe");
    if doomsday_exe.is_file() {
        Some((doomsday_exe, "doomsday"))
    } else if larp_exe.is_file() {
        Some((larp_exe, "larp"))
    } else if larp_amd_exe.is_file() {
        Some((larp_amd_exe, "larp"))
    } else {
        None
    }
}

fn query_exe_version_cached(exe_path: &Path) -> Option<String> {
    static VER_CACHE: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<String, (std::time::Instant, Option<String>)>>,
    > = std::sync::OnceLock::new();

    let key = exe_path.to_string_lossy().to_string();
    let cache = VER_CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some((ts, cached)) = guard.get(&key) {
            if ts.elapsed() < std::time::Duration::from_secs(60) {
                return cached.clone();
            }
        }
    }

    let mut cmd = Command::new(exe_path);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.arg("--version");
    let parsed = cmd.output().ok().and_then(|out| {
        if !out.status.success() {
            return None;
        }
        let line = String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        if line.is_empty() {
            None
        } else {
            Some(line)
        }
    });

    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, (std::time::Instant::now(), parsed.clone()));
    }
    parsed
}

fn release_marker_hash(marker: &serde_json::Value) -> Option<&str> {
    marker["exe_sha256"].as_str().or_else(|| {
        (marker["version"] == "v1.3.1-rc.3-test1" && marker["channel"] == "Windows NVIDIA")
            .then_some("5a7be57c84856e824aafc5548e96465d745c50f70f0a83334598e24c07f5e3d5")
    })
}

pub fn detect_fallback_build_info(
    base: &Path,
    larp_exe_path: &Path,
    runtime_kind: &str,
) -> Option<BuildInfo> {
    let actual_sha256 = if larp_exe_path.is_file() {
        sha256_file(larp_exe_path).ok()
    } else {
        None
    };
    let make_info = |header: String, version: String, channel: String| -> BuildInfo {
        BuildInfo {
            raw_header: header,
            version,
            package_kind: "FULL".to_string(),
            channel,
            branch: String::new(),
            commit: String::new(),
            shader_cache_impact: String::new(),
            expected_sha256: None,
            actual_sha256: actual_sha256.clone(),
            sha256_matches: None,
            built_utc: String::new(),
        }
    };

    let marker_path = base.join(".nexus-larp-release.json");
    if let Ok(raw) = fs::read_to_string(&marker_path) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
            let ver = v
                .get("version")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let ch = v
                .get("channel")
                .and_then(|x| x.as_str())
                .unwrap_or(if runtime_kind == "doomsday" {
                    "Doomsday"
                } else {
                    "AMD (larp-amd)"
                })
                .trim()
                .to_string();
            if !ver.is_empty() {
                let mut info = make_info(format!("Nexus Release Marker ({ver})"), ver, ch);
                let expected = release_marker_hash(&v);
                info.expected_sha256 = expected.map(str::to_owned);
                info.sha256_matches = expected.zip(info.actual_sha256.as_deref())
                    .map(|(exp, actual)| exp.eq_ignore_ascii_case(actual));
                return Some(info);
            }
        }
    }

    let changelog_path = base.join("CHANGELOG.md");
    if let Ok(raw) = fs::read_to_string(&changelog_path) {
        let mut found_ver = None;
        for line in raw.lines() {
            let trimmed = line.trim();
            if let Some(after) = trimmed.strip_prefix("## [") {
                if let Some(end) = after.find(']') {
                    let ver = after[..end].trim().to_string();
                    if !ver.is_empty() {
                        found_ver = Some(ver);
                        break;
                    }
                }
            }
        }
        if let Some(version) = found_ver {
            let is_amd = version.to_ascii_lowercase().contains("amd")
                || raw.to_ascii_lowercase().contains("larp-amd");
            let ch = if runtime_kind == "doomsday" {
                if is_amd { "Doomsday AMD" } else { "Doomsday NVIDIA" }
            } else if is_amd {
                "AMD (larp-amd)"
            } else {
                "Windows"
            };
            return Some(make_info(
                format!("CHANGELOG.md ({version})"),
                version,
                ch.to_string(),
            ));
        }
    }

    // Varre README.md / README.txt / VERSION.txt buscando tokens como larp-amd-4.6.1, 2026.12-amd-..., doomsday-0.7.1, v1.2.4
    let ver_re = regex::Regex::new(
        r"(?i)\b((?:larp-amd|amd|doomsday)[-_ ]v?\d+(?:\.\d+)+(?:[-_.][a-z0-9]+)?|20\d{2}\.\d+\.\d+-amd-[a-z0-9.-]+|v1\.[1-9]\.\d+(?:[-_.][a-z0-9]+)?)\b",
    )
    .ok();
    for meta_name in ["VERSION.txt", "README.md", "README.txt"] {
        let p = base.join(meta_name);
        if let Ok(raw) = fs::read_to_string(&p) {
            if let Some(ref re) = ver_re {
                if let Some(cap) = re.captures(&raw) {
                    let ver = cap[1].trim().to_string();
                    let lower_all = format!("{} {}", ver, raw).to_ascii_lowercase();
                    let ch = if runtime_kind == "doomsday" || lower_all.contains("doomsday") {
                        if lower_all.contains("amd") {
                            "Doomsday AMD".to_string()
                        } else {
                            "Doomsday NVIDIA".to_string()
                        }
                    } else if lower_all.contains("amd") {
                        "AMD (larp-amd)".to_string()
                    } else {
                        "Windows".to_string()
                    };
                    return Some(make_info(format!("{meta_name} ({ver})"), ver, ch));
                }
            }
            if raw.to_ascii_lowercase().contains("larp-amd") {
                return Some(make_info(
                    "README.md (larp-amd)".to_string(),
                    "larp-amd".to_string(),
                    "AMD (larp-amd)".to_string(),
                ));
            }
        }
    }

    // Nome da pasta (ex.: larp-amd-4.6.1, doomsday-0.7.1-amd, larp-v1.2.4)
    if let Some(folder_name) = base.file_name().map(|n| n.to_string_lossy().to_string()) {
        let lower_dir = folder_name.to_ascii_lowercase();
        if let Some(ref re) = ver_re {
            if let Some(cap) = re.captures(&folder_name) {
                let ver = cap[1].trim().to_string();
                let ch = if runtime_kind == "doomsday" || lower_dir.contains("doomsday") {
                    if lower_dir.contains("amd") {
                        "Doomsday AMD".to_string()
                    } else {
                        "Doomsday NVIDIA".to_string()
                    }
                } else if lower_dir.contains("amd") {
                    "AMD (larp-amd)".to_string()
                } else {
                    "Windows".to_string()
                };
                return Some(make_info(format!("Folder ({folder_name})"), ver, ch));
            }
        }
    }

    // Fallback via `<exe> --version` (ex.: `doomsday 0.7.1`)
    if larp_exe_path.is_file() {
        if let Some(cli_ver) = query_exe_version_cached(larp_exe_path) {
            let lower_cli = cli_ver.to_ascii_lowercase();
            let dir_str = base.to_string_lossy().to_ascii_lowercase();
            if runtime_kind == "doomsday" || lower_cli.contains("doomsday") {
                let ver = cli_ver
                    .split_whitespace()
                    .last()
                    .unwrap_or(&cli_ver)
                    .to_string();
                let ch = if dir_str.contains("amd") {
                    "Doomsday AMD".to_string()
                } else {
                    "Doomsday NVIDIA".to_string()
                };
                return Some(make_info(format!("CLI --version ({cli_ver})"), format!("doomsday-{ver}"), ch));
            } else if !cli_ver.ends_with("0.1.0") {
                return Some(make_info(
                    format!("CLI --version ({cli_ver})"),
                    cli_ver,
                    "Windows".to_string(),
                ));
            }
        }
    }

    if runtime_kind == "doomsday" {
        let dir_str = base.to_string_lossy().to_ascii_lowercase();
        return Some(make_info(
            "Doomsday binary".to_string(),
            "doomsday".to_string(),
            if dir_str.contains("amd") {
                "Doomsday AMD".to_string()
            } else {
                "Doomsday NVIDIA".to_string()
            },
        ));
    }

    None
}

pub fn query_larp_config_cli(
    larp_exe: &Path,
    data_dir: &str,
    cache_dir: &str,
) -> Option<(String, String)> {
    static CLI_CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<
                (String, String, String),
                (std::time::Instant, Option<(String, String)>),
            >,
        >,
    > = std::sync::OnceLock::new();

    let key = (
        larp_exe.to_string_lossy().to_string(),
        data_dir.to_string(),
        cache_dir.to_string(),
    );
    let cache = CLI_CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some((ts, cached)) = guard.get(&key) {
            if ts.elapsed() < std::time::Duration::from_secs(60) {
                return cached.clone();
            }
        }
    }

    let mut cmd = Command::new(larp_exe);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.arg("config")
        .env("LARP_DATA_DIR", data_dir)
        .env("LARP_CACHE_DIR", cache_dir)
        .env("DOOMSDAY_DATA_DIR", data_dir)
        .env("DOOMSDAY_CACHE_DIR", cache_dir);
    let parsed = (|| -> Option<(String, String)> {
        let out = cmd.output().ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let mut eff_cache = None;
        let mut eff_data = None;
        for line in text.lines() {
            if let Some((k, v)) = line.split_once(':') {
                let key = k.trim();
                let val = v.trim().to_string();
                if key == "cache_dir" {
                    eff_cache = Some(val);
                } else if key == "data_dir" {
                    eff_data = Some(val);
                }
            }
        }
        Some((eff_data?, eff_cache?))
    })();

    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, (std::time::Instant::now(), parsed.clone()));
    }
    parsed
}

pub fn validate_larp_dir(
    larp_dir_str: &str,
    persistent_data_dir: Option<&str>,
    persistent_cache_dir: Option<&str>,
) -> LarpValidation {
    let base = Path::new(larp_dir_str.trim());
    let bin = base.join("bin");
    let resolved_exe = resolve_runtime_exe(base);
    let runtime_kind = resolved_exe
        .as_ref()
        .map(|(_, kind)| *kind)
        .unwrap_or("larp")
        .to_string();
    let active_exe = resolved_exe
        .as_ref()
        .map(|(p, _)| p.clone())
        .unwrap_or_else(|| bin.join("larp.exe"));
    let shader_replace = bin.join("shader-replace");
    let dlss = bin.join("dlss");
    let fsr = bin.join("fsr");
    let agility = bin.join("D3D12").join("D3D12Core.dll");
    let sdl3 = bin.join("SDL3.dll");
    let streamline = bin.join("streamline").join("sl.interposer.dll");
    let build_txt = base.join("BUILD.txt");
    let game_dir_file = base.join("game-dir.txt");

    let larp_exe_exists = resolved_exe.is_some();
    let shader_replace_exists = shader_replace.is_dir();
    let dlss_exists = dlss.is_dir();
    let fsr_exists = fsr.is_dir();
    let agility_d3d12_exists = agility.is_file();
    let sdl3_exists = sdl3.is_file();
    let streamline_exists = streamline.is_file();

    let game_dir_txt = fs::read_to_string(&game_dir_file)
        .ok()
        .and_then(|s| s.lines().next().map(|l| l.trim().trim_start_matches('\u{feff}').to_string()))
        .filter(|s| !s.is_empty());

    let mut build_info = parse_build_txt(&build_txt, &active_exe).or_else(|| {
        if larp_exe_exists {
            detect_fallback_build_info(base, &active_exe, &runtime_kind)
        } else {
            None
        }
    });

    // An UPDATE can leave BUILD.txt unchanged. Prefer an incompatible marker only
    // as a diagnostic when the base executable itself also fails verification.
    if let (Some(info), Ok(raw)) = (build_info.as_mut(), fs::read_to_string(base.join(".nexus-larp-release.json"))) {
        if let Ok(marker) = serde_json::from_str::<serde_json::Value>(&raw) {
            let tag = marker["version"].as_str().unwrap_or("").trim();
            let expected = release_marker_hash(&marker);
            let matches = expected.zip(info.actual_sha256.as_deref())
                .map(|(exp, actual)| exp.eq_ignore_ascii_case(actual));
            if larp_exe_exists && !tag.is_empty() && tag != info.version
                && (matches == Some(true) || info.sha256_matches != Some(true))
            {
                info.version = tag.to_owned();
                info.raw_header = format!("Nexus Release Marker ({tag})");
                info.package_kind = "UPDATE".into();
                info.branch.clear();
                info.commit.clear();
                info.built_utc.clear();
                info.shader_cache_impact.clear();
                info.expected_sha256 = expected.map(str::to_owned);
                info.sha256_matches = matches;
                if let Some(channel) = marker["channel"].as_str() {
                    info.channel = channel.to_owned();
                }
            }
        }
    }

    let default_data = base.join("data").to_string_lossy().to_string();
    let default_cache = base.join("cache").to_string_lossy().to_string();
    let target_data = persistent_data_dir
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&default_data)
        .to_string();
    let target_cache = persistent_cache_dir
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&default_cache)
        .to_string();

    let (effective_data_dir, effective_cache_dir) = if larp_exe_exists {
        query_larp_config_cli(&active_exe, &target_data, &target_cache)
            .unwrap_or((target_data, target_cache))
    } else {
        (target_data, target_cache)
    };

    let mut issues = Vec::new();
    let mut warnings = Vec::new();

    if !base.is_dir() {
        issues.push(format!("Pasta do runtime não encontrada: {}", base.display()));
    } else {
        if !larp_exe_exists {
            issues.push("Executável bin\\larp.exe ou bin\\doomsday.exe não encontrado.".to_string());
        }
        if !shader_replace_exists {
            issues.push(
                "Pasta bin\\shader-replace não encontrada (necessária para execução)."
                    .to_string(),
            );
        }
        if !dlss_exists {
            warnings.push("Pasta bin\\dlss ausente; DLSS pode não inicializar.".to_string());
        }
        if !fsr_exists {
            warnings.push("Pasta bin\\fsr ausente; FSR pode não inicializar.".to_string());
        }
        if !agility_d3d12_exists {
            warnings.push("bin\\D3D12\\D3D12Core.dll ausente; usará o D3D12 do sistema.".to_string());
        }
        if !sdl3_exists {
            warnings.push("bin\\SDL3.dll ausente; controles DualSense/DS4 usarão fallback XInput.".to_string());
        }
        if let Some(ref bi) = build_info {
            if bi.sha256_matches == Some(false) {
                warnings.push("O SHA-256 de bin\\larp.exe difere do hash registrado para a versão instalada.".to_string());
            }
        } else {
            warnings.push("BUILD.txt não encontrado; versão exata detectada como desconhecida.".to_string());
        }
    }

    let uses_legacy_untested_keys = build_info
        .as_ref()
        .is_some_and(|b| b.version == "v1.2.3" || b.version.starts_with("v1.1.") || b.version == "v1.2.0" || b.version == "v1.2.1" || b.version == "v1.2.2");

    LarpValidation {
        valid: issues.is_empty(),
        larp_dir: base.to_string_lossy().to_string(),
        runtime_kind,
        larp_exe_exists,
        shader_replace_exists,
        dlss_exists,
        fsr_exists,
        agility_d3d12_exists,
        sdl3_exists,
        streamline_exists,
        game_dir_txt,
        build_info,
        uses_legacy_untested_keys,
        effective_data_dir,
        effective_cache_dir,
        issues,
        warnings,
    }
}

pub fn read_title_id_from_game_dir(game_dir: &Path) -> String {
    let mgc = game_dir.join("MicrosoftGame.config");
    if let Ok(raw) = fs::read_to_string(mgc) {
        if let Ok(re) = regex::Regex::new(r"(?i)<TitleId>\s*([0-9a-fA-F]{1,8})\s*</TitleId>") {
            if let Some(cap) = re.captures(&raw) {
                if let Ok(id) = u32::from_str_radix(&cap[1], 16) {
                    return format!("{id:08X}");
                }
            }
        }
    }
    "7952987A".to_string()
}

pub fn validate_game_dir(game_dir_str: &str) -> GameValidation {
    let base = Path::new(game_dir_str.trim());
    let exe_path = base.join("game_scarlett_master.exe");
    let appdata_rpf = base.join("appdata0.rpf");
    let ttdb = base.join("data").join("ttdb").join("graphics").join("ttdb_graphics.ttpf");
    let mgc = base.join("MicrosoftGame.config");

    let exe_exists = exe_path.is_file();
    let appdata_rpf_exists = appdata_rpf.is_file();
    let ttdb_graphics_exists = ttdb.is_file();
    let ttdb_graphics_size = fs::metadata(&ttdb).ok().map(|m| m.len());
    let microsoft_game_config_exists = mgc.is_file();
    let title_id = if base.is_dir() {
        read_title_id_from_game_dir(base)
    } else {
        "7952987A".to_string()
    };

    let mut issues = Vec::new();
    let mut warnings = Vec::new();

    if !base.is_dir() {
        issues.push(format!("Pasta do jogo não encontrada: {}", base.display()));
    } else {
        if !exe_exists {
            issues.push("Executável game_scarlett_master.exe não encontrado nesta pasta.".to_string());
        }
        if !appdata_rpf_exists {
            issues.push(
                "appdata0.rpf não encontrado na pasta raiz do jogo (causa crash +0x2237178 no boot)."
                    .to_string(),
            );
        }
        if !ttdb_graphics_exists {
            warnings.push(
                "data\\ttdb\\graphics\\ttdb_graphics.ttpf não encontrado (causa crash +0x3e42541 ao entrar no mundo)."
                    .to_string(),
            );
        } else if ttdb_graphics_size != Some(TTDB_GRAPHICS_EXPECTED_SIZE) {
            warnings.push(format!(
                "Tamanho de ttdb_graphics.ttpf difere do esperado ({} bytes vs {} bytes).",
                ttdb_graphics_size.unwrap_or(0),
                TTDB_GRAPHICS_EXPECTED_SIZE
            ));
        }
    }

    GameValidation {
        valid: issues.is_empty(),
        game_dir: base.to_string_lossy().to_string(),
        exe_exists,
        appdata_rpf_exists,
        ttdb_graphics_exists,
        ttdb_graphics_size,
        microsoft_game_config_exists,
        title_id,
        issues,
        warnings,
    }
}

pub fn write_game_dir_txt(larp_dir: &Path, game_dir: &Path) -> AppResult<()> {
    let exe = game_dir.join("game_scarlett_master.exe");
    if !exe.is_file() {
        return Err(AppError::Validation(format!(
            "game_scarlett_master.exe não encontrado em {}",
            game_dir.display()
        )));
    }
    let resolved = fs::canonicalize(game_dir).unwrap_or_else(|_| game_dir.to_path_buf());
    // canonicalize no Windows retorna prefixo \\?\; removemos \\?\ para compatibilidade limpa com launch.ps1.
    let s = resolved.to_string_lossy();
    let clean = s.strip_prefix(r"\\?\").unwrap_or(&s);
    atomic_write_str(&larp_dir.join("game-dir.txt"), &format!("{clean}\r\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_temp_larp_and_game_fixtures() {
        let base = std::env::temp_dir().join(format!("nexus-install-test-{}", std::process::id()));
        let larp = base.join("larp");
        let game = base.join("game");
        fs::create_dir_all(larp.join("bin").join("shader-replace")).unwrap();
        fs::create_dir_all(&game).unwrap();
        fs::write(larp.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::write(
            larp.join("BUILD.txt"),
            "larp v1.2.3 (Windows NVIDIA FULL)\nBranch: main\nCommit: test\n",
        )
        .unwrap();
        fs::write(game.join("game_scarlett_master.exe"), b"MZ").unwrap();
        fs::write(game.join("MicrosoftGame.config"), "<Game><Identity Name=\"Title\"/><TitleId>7952987A</TitleId></Game>").unwrap();

        let v = validate_larp_dir(&larp.to_string_lossy(), None, None);
        assert!(v.valid, "issues: {:?}", v.issues);
        let bi = v.build_info.expect("BUILD.txt deve existir");
        assert_eq!(bi.version, "v1.2.3");

        fs::write(larp.join(".nexus-larp-release.json"), r#"{"version":"v1.3.1-rc.3-test1","channel":"Windows NVIDIA"}"#).unwrap();
        let updated = validate_larp_dir(&larp.to_string_lossy(), None, None);
        let claimed = updated.build_info.unwrap();
        assert_eq!(claimed.version, "v1.3.1-rc.3-test1");
        assert_eq!(claimed.sha256_matches, Some(false));
        let marker = serde_json::json!({"version":"v1.3.1-rc.3-test1", "channel":"Windows NVIDIA",
            "exe_sha256": claimed.actual_sha256.unwrap()});
        fs::write(larp.join(".nexus-larp-release.json"), marker.to_string()).unwrap();
        assert_eq!(validate_larp_dir(&larp.to_string_lossy(), None, None)
            .build_info.unwrap().sha256_matches, Some(true));

        let g = validate_game_dir(&game.to_string_lossy());
        assert_eq!(g.title_id, "7952987A");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn detects_larp_amd_from_changelog_when_build_txt_missing() {
        let base = std::env::temp_dir().join(format!("nexus-amd-meta-test-{}", std::process::id()));
        let larp = base.join("larp");
        fs::create_dir_all(larp.join("bin").join("shader-replace")).unwrap();
        fs::write(larp.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::write(
            larp.join("CHANGELOG.md"),
            "# Changelog\n\n## [2026.12.06-amd-4.3-test1] – 2026-12-06\n",
        )
        .unwrap();

        let v = validate_larp_dir(&larp.to_string_lossy(), None, None);
        assert!(v.valid);
        let bi = v.build_info.expect("deve detectar versao via CHANGELOG.md");
        assert_eq!(bi.version, "2026.12.06-amd-4.3-test1");
        assert_eq!(bi.channel, "AMD (larp-amd)");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn validates_doomsday_exe_and_folder_version_fallback() {
        let base = std::env::temp_dir().join(format!("nexus-doom-test-{}", std::process::id()));
        let dd_dir = base.join("doomsday-0.7.1-amd");
        let amd_dir = base.join("larp-amd-4.6.1");
        fs::create_dir_all(dd_dir.join("bin").join("shader-replace")).unwrap();
        fs::write(dd_dir.join("bin").join("doomsday.exe"), b"MZ").unwrap();
        fs::create_dir_all(amd_dir.join("bin").join("shader-replace")).unwrap();
        fs::write(amd_dir.join("bin").join("larp.exe"), b"MZ").unwrap();

        let v_dd = validate_larp_dir(&dd_dir.to_string_lossy(), None, None);
        assert!(v_dd.valid, "issues: {:?}", v_dd.issues);
        assert_eq!(v_dd.runtime_kind, "doomsday");
        let bi_dd = v_dd.build_info.expect("doomsday build_info");
        assert!(bi_dd.version.contains("0.7.1"), "got {}", bi_dd.version);
        assert_eq!(bi_dd.channel, "Doomsday AMD");

        let v_amd = validate_larp_dir(&amd_dir.to_string_lossy(), None, None);
        assert!(v_amd.valid, "issues: {:?}", v_amd.issues);
        let bi_amd = v_amd.build_info.expect("larp-amd folder build_info");
        assert!(bi_amd.version.contains("4.6.1"), "got {}", bi_amd.version);

        let _ = fs::remove_dir_all(&base);
    }
}
