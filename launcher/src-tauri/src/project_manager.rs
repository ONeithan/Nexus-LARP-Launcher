use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::Local;
use futures_util::StreamExt;
use reqwest::header::USER_AGENT;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::Emitter;
use walkdir::WalkDir;

use crate::atomic::{atomic_write_str, dir_size_and_count, safe_extract_zip};
use crate::config::{app_data_dir, append_launcher_log, append_operation_history, launcher_log_file};
use crate::error::{AppError, AppResult};
use crate::updater::{parse_sha256_table, UpdateProgressEvent};

const RELEASES_CACHE_TTL_SECS: u64 = 900;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(default)]
pub struct EngineCapabilities {
    pub pipeline_list: bool,
    pub pipeline_compile: bool,
    pub external_cache: bool,
    pub graphics_settings_ini: bool,
    pub stream_budget_cli: bool,
    pub card_budget_cli: bool,
    pub card_times: bool,
    pub dred: bool,
    pub f10_menu: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UniversalAdapterManifest {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub icon_url: Option<String>,
    pub source_kind: String, // "github" | "gitlab" | "codeberg" | "release_url" | "local_dir"
    pub source_url: String,
    pub compatibility: String, // "native_larp" | "adapted" | "independent" | "unknown"
    pub compatibility_reasons: Vec<String>,
    pub executable_rel_path: String,
    pub launch_args_template: Vec<String>,
    pub env_prefix: String,
    pub extra_env: BTreeMap<String, String>,
    pub working_dir_mode: String, // "runtime_root" | "exe_dir"
    pub shares_larp_game_dir: bool,
    pub isolated_cache_subdir: String,
    pub capabilities: EngineCapabilities,
    pub pipeline_contract: Option<String>, // "larp-auto" | "script-20-21-22" | "none"
}

impl Default for UniversalAdapterManifest {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            description: String::new(),
            author: String::new(),
            icon_url: None,
            source_kind: "github".to_string(),
            source_url: String::new(),
            compatibility: "unknown".to_string(),
            compatibility_reasons: Vec::new(),
            executable_rel_path: String::new(),
            launch_args_template: Vec::new(),
            env_prefix: String::new(),
            extra_env: BTreeMap::new(),
            working_dir_mode: "runtime_root".to_string(),
            shares_larp_game_dir: false,
            isolated_cache_subdir: String::new(),
            capabilities: EngineCapabilities::default(),
            pipeline_contract: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledProjectVersion {
    pub tag: String,
    pub install_dir: String,
    pub installed_at: String,
    pub executable_path: String,
    pub sha256: Option<String>,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ManagedProject {
    pub manifest: UniversalAdapterManifest,
    pub installed_versions: Vec<InstalledProjectVersion>,
    pub active_version: Option<String>,
    pub latest_remote_tag: Option<String>,
    pub latest_remote_published_at: Option<String>,
    pub readme_excerpt: Option<String>,
    pub last_checked_at: Option<String>,
    pub is_builtin: bool,
}

impl Default for ManagedProject {
    fn default() -> Self {
        Self {
            manifest: UniversalAdapterManifest::default(),
            installed_versions: Vec::new(),
            active_version: None,
            latest_remote_tag: None,
            latest_remote_published_at: None,
            readme_excerpt: None,
            last_checked_at: None,
            is_builtin: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectReleaseAsset {
    pub name: String,
    pub size: u64,
    pub download_url: String,
    pub expected_sha256: Option<String>,
    pub os_hint: String,
    pub compatible_with_host: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub published_at: String,
    pub prerelease: bool,
    pub html_url: String,
    pub body: String,
    pub assets: Vec<ProjectReleaseAsset>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedProjectSource {
    pub kind: String,
    pub normalized_url: String,
    pub host: Option<String>,
    pub owner_repo: Option<String>,
    pub direct_tag: Option<String>,
    pub suggested_id: String,
}

pub fn sanitize_slug(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.trim().to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

pub fn parse_project_source(input: &str) -> AppResult<ParsedProjectSource> {
    let trimmed = input.trim().trim_matches('"');
    if trimmed.is_empty() {
        return Err(AppError::Validation(
            "Informe uma URL GitHub/GitLab/Codeberg/Release ou um diretório local.".into(),
        ));
    }

    let local_p = Path::new(trimmed);
    if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
        let leaf = local_p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("local-engine");
        return Ok(ParsedProjectSource {
            kind: "local_dir".to_string(),
            normalized_url: trimmed.to_string(),
            host: None,
            owner_repo: None,
            direct_tag: None,
            suggested_id: format!("local-{}", sanitize_slug(leaf)),
        });
    }

    let url = reqwest::Url::parse(trimmed)
        .map_err(|e| AppError::Validation(format!("URL inválida: {e}")))?;
    let host = url.host_str().unwrap_or("").to_ascii_lowercase();
    let segments: Vec<&str> = url
        .path_segments()
        .map(|s| s.filter(|p| !p.is_empty()).collect())
        .unwrap_or_default();

    let lower_path = url.path().to_ascii_lowercase();
    if lower_path.ends_with(".zip")
        || lower_path.ends_with(".exe")
        || lower_path.ends_with(".7z")
    {
        let fname = segments.last().copied().unwrap_or("release");
        return Ok(ParsedProjectSource {
            kind: "release_url".to_string(),
            normalized_url: trimmed.to_string(),
            host: Some(host),
            owner_repo: if segments.len() >= 2 {
                Some(format!("{}/{}", segments[0], segments[1]))
            } else {
                None
            },
            direct_tag: None,
            suggested_id: sanitize_slug(fname),
        });
    }

    if host.contains("github.com") && segments.len() >= 2 {
        let owner = segments[0];
        let repo = segments[1].trim_end_matches(".git");
        let direct_tag = if segments.len() >= 5 && segments[2] == "releases" && segments[3] == "tag"
        {
            Some(segments[4].to_string())
        } else {
            None
        };
        return Ok(ParsedProjectSource {
            kind: if direct_tag.is_some() {
                "release_url".to_string()
            } else {
                "github".to_string()
            },
            normalized_url: format!("https://github.com/{owner}/{repo}"),
            host: Some(host),
            owner_repo: Some(format!("{owner}/{repo}")),
            direct_tag,
            suggested_id: sanitize_slug(&format!("{owner}-{repo}")),
        });
    }

    if host.contains("gitlab.") && segments.len() >= 2 {
        let end_idx = segments
            .iter()
            .position(|&s| s == "-")
            .unwrap_or(segments.len());
        let repo_parts: Vec<String> = segments[..end_idx]
            .iter()
            .map(|s| s.trim_end_matches(".git").to_string())
            .collect();
        let owner_repo = repo_parts.join("/");
        return Ok(ParsedProjectSource {
            kind: "gitlab".to_string(),
            normalized_url: format!("https://{host}/{owner_repo}"),
            host: Some(host),
            owner_repo: Some(owner_repo.clone()),
            direct_tag: None,
            suggested_id: sanitize_slug(&owner_repo),
        });
    }

    if (host.contains("codeberg.org") || host.contains("gtahub.st")) && segments.len() >= 2 {
        let owner = segments[0];
        let repo = segments[1].trim_end_matches(".git");
        return Ok(ParsedProjectSource {
            kind: "codeberg".to_string(),
            normalized_url: format!("https://{host}/{owner}/{repo}"),
            host: Some(host),
            owner_repo: Some(format!("{owner}/{repo}")),
            direct_tag: None,
            suggested_id: sanitize_slug(&format!("{owner}-{repo}")),
        });
    }

    Err(AppError::Validation(
        "Origem não reconhecida. Use URL GitHub, GitLab, Codeberg, URL direta de arquivo (.zip/.exe) ou diretório local.".into(),
    ))
}

#[derive(Debug, Clone)]
pub struct LocalStructureInspection {
    pub compatibility: String,
    pub reasons: Vec<String>,
    pub executable_rel_path: String,
    pub env_prefix: String,
    pub shares_larp_game_dir: bool,
    pub capabilities: EngineCapabilities,
    pub pipeline_contract: Option<String>,
}

pub fn inspect_local_runtime_structure(dir: &Path) -> LocalStructureInspection {
    let mut reasons = Vec::new();
    let vodka = dir.join("vodka.exe");
    let bin_larp = dir.join("bin").join("larp.exe");
    let bin_amd = dir.join("bin/larp-amd.exe");
    let bin_doomsday = dir.join("bin").join("doomsday.exe");

    let has_launch_ps1 = dir.join("scripts").join("launch.ps1").is_file()
        || dir.join("bin").join("launch.ps1").is_file();

    if vodka.is_file() {
        reasons.push("Runtime independente VODKA validado em `vodka.exe`; mantenha configuração e cache próprios.".to_string());
        return LocalStructureInspection {
            compatibility: "independent".to_string(),
            reasons,
            executable_rel_path: "vodka.exe".to_string(),
            env_prefix: "LARP_".to_string(),
            shares_larp_game_dir: false,
            capabilities: EngineCapabilities::default(),
            pipeline_contract: Some("vodka-cli".to_string()),
        };
    } else if bin_larp.is_file() || bin_amd.is_file() {
        let rel = if bin_larp.is_file() {
            "bin\\larp.exe".to_string()
        } else {
            "bin\\larp-amd.exe".to_string()
        };
        reasons.push(format!("Executável compatível LARP validado em disco: `{rel}`."));
        if dir.join("bin").join("dlss").is_dir() {
            reasons.push("Subsistema DLSS encontrado em `bin\\dlss`.".to_string());
        }
        if dir.join("bin").join("fsr").is_dir() {
            reasons.push("Subsistema FSR encontrado em `bin\\fsr`.".to_string());
        }
        if dir.join("bin").join("shader-replace").is_dir() {
            reasons.push("Substituições DXIL encontradas em `bin\\shader-replace`.".to_string());
        }
        return LocalStructureInspection {
            compatibility: "native_larp".to_string(),
            reasons,
            executable_rel_path: rel,
            env_prefix: "LARP_".to_string(),
            shares_larp_game_dir: true,
            capabilities: EngineCapabilities {
                pipeline_list: false,
                pipeline_compile: false,
                external_cache: true,
                graphics_settings_ini: true,
                stream_budget_cli: true,
                card_budget_cli: true,
                card_times: true,
                dred: true,
                f10_menu: true,
            },
            pipeline_contract: Some("larp-auto".to_string()),
        };
    }

    if bin_doomsday.is_file()  {
        let rel = "bin\\doomsday.exe".to_string();
        reasons.push(format!(
            "Binário Doomsday validado (`{rel}`): requer adaptador específico (`DOOMSDAY_*`)."
        ));
        if has_launch_ps1 {
            reasons.push("Contrato `scripts\\launch.ps1` detectado (códigos 20/21/22 e 0/10/11).".to_string());
        }
        return LocalStructureInspection {
            compatibility: "adapted".to_string(),
            reasons,
            executable_rel_path: rel,
            env_prefix: "DOOMSDAY_".to_string(),
            shares_larp_game_dir: true,
            capabilities: EngineCapabilities {
                pipeline_list: has_launch_ps1,
                pipeline_compile: has_launch_ps1,
                external_cache: true,
                graphics_settings_ini: true,
                stream_budget_cli: false,
                card_budget_cli: false,
                card_times: false,
                dred: true,
                f10_menu: true,
            },
            pipeline_contract: Some(if has_launch_ps1 {
                "script-20-21-22".to_string()
            } else {
                "none".to_string()
            }),
        };
    }

    // Procura outro executável válido (nunca consideramos apenas nome de pasta sem executável real)
    let mut candidate_exe: Option<String> = None;
    for entry in WalkDir::new(dir).max_depth(2).into_iter().flatten() {
        if entry.file_type().is_file() {
            let name = entry.file_name().to_string_lossy();
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".exe")
                && !lower.contains("unins")
                && !lower.contains("setup")
                && !lower.contains("crash")
            {
                if let Ok(rel) = entry.path().strip_prefix(dir) {
                    candidate_exe = Some(rel.to_string_lossy().to_string());
                    break;
                }
            }
        }
    }

    if let Some(rel) = candidate_exe {
        reasons.push(format!(
            "Executável independente detectado (`{rel}`), porém sem estrutura padrão LARP/Doomsday — mantido isolado."
        ));
        LocalStructureInspection {
            compatibility: "independent".to_string(),
            reasons,
            executable_rel_path: rel,
            env_prefix: String::new(),
            shares_larp_game_dir: false,
            capabilities: EngineCapabilities::default(),
            pipeline_contract: Some("none".to_string()),
        }
    } else {
        reasons.push(
            "Nenhum executável compatível validado ainda neste diretório; configure manualmente ou baixe uma release."
                .to_string(),
        );
        LocalStructureInspection {
            compatibility: "unknown".to_string(),
            reasons,
            executable_rel_path: String::new(),
            env_prefix: String::new(),
            shares_larp_game_dir: false,
            capabilities: EngineCapabilities::default(),
            pipeline_contract: Some("none".to_string()),
        }
    }
}

pub fn builtin_managed_projects() -> Vec<ManagedProject> {
    vec![
        ManagedProject {
            manifest: UniversalAdapterManifest {
                id: "larpcity-larp".to_string(),
                name: "LarpCity (LARP Oficial NVIDIA / AMD / Linux)".to_string(),
                description: "Camada de compatibilidade D3D12 Xbox Series para Windows com cache scoped de shaders, DLSS/FSR/MVFG, streaming pager e telemetria real."
                    .to_string(),
                author: "larpcity".to_string(),
                icon_url: Some("https://avatars.githubusercontent.com/u/271936347?v=4".to_string()),
                source_kind: "github".to_string(),
                source_url: "https://github.com/larpcity/larp".to_string(),
                compatibility: "native_larp".to_string(),
                compatibility_reasons: vec![
                    "Adaptador oficial nativo do Nexus Launcher (bin\\larp.exe).".to_string(),
                    "Suporta --stream-budget, --card-budget, LARP_CARD_TIMES e cache persistente.".to_string(),
                ],
                executable_rel_path: "bin\\larp.exe".to_string(),
                launch_args_template: vec!["run".into(), "{game_exe}".into(), "--execute".into()],
                env_prefix: "LARP_".to_string(),
                extra_env: BTreeMap::new(),
                working_dir_mode: "runtime_root".to_string(),
                shares_larp_game_dir: true,
                isolated_cache_subdir: "larpcity-larp".to_string(),
                capabilities: EngineCapabilities {
                    pipeline_list: false,
                    pipeline_compile: false,
                    external_cache: true,
                    graphics_settings_ini: true,
                    stream_budget_cli: true,
                    card_budget_cli: true,
                    card_times: true,
                    dred: true,
                    f10_menu: true,
                },
                pipeline_contract: Some("larp-auto".to_string()),
            },
            installed_versions: Vec::new(),
            active_version: None,
            latest_remote_tag: None,
            latest_remote_published_at: None,
            readme_excerpt: Some(
                "Repositório oficial upstream do LARP (GPL-3.0-or-later). Não contém arquivos proprietários de jogos."
                    .to_string(),
            ),
            last_checked_at: None,
            is_builtin: true,
        },
        ManagedProject {
            manifest: UniversalAdapterManifest {
                id: "iceboerg-larp-amd".to_string(),
                name: "LARP AMD Fork (iceboerg00/larp-amd)".to_string(),
                description: "Edição dedicada para placas AMD Radeon com Compiler Guard, Intel XeSS FG, FSR 3.1 e Anti-Lag 2."
                    .to_string(),
                author: "iceboerg00".to_string(),
                icon_url: Some("https://avatars.githubusercontent.com/u/1700000?v=4".to_string()),
                source_kind: "github".to_string(),
                source_url: "https://github.com/iceboerg00/larp-amd".to_string(),
                compatibility: "native_larp".to_string(),
                compatibility_reasons: vec![
                    "Compatível nativamente com estrutura LARP e saves compartilhados.".to_string(),
                ],
                executable_rel_path: "bin\\larp.exe".to_string(),
                launch_args_template: vec!["run".into(), "{game_exe}".into(), "--execute".into()],
                env_prefix: "LARP_".to_string(),
                extra_env: BTreeMap::new(),
                working_dir_mode: "runtime_root".to_string(),
                shares_larp_game_dir: true,
                isolated_cache_subdir: "iceboerg-larp-amd".to_string(),
                capabilities: EngineCapabilities {
                    pipeline_list: false,
                    pipeline_compile: false,
                    external_cache: true,
                    graphics_settings_ini: true,
                    stream_budget_cli: true,
                    card_budget_cli: true,
                    card_times: false,
                    dred: true,
                    f10_menu: true,
                },
                pipeline_contract: Some("larp-auto".to_string()),
            },
            installed_versions: Vec::new(),
            active_version: None,
            latest_remote_tag: None,
            latest_remote_published_at: None,
            readme_excerpt: Some(
                "Fork focado em AMD Radeon (Compiler Guard, XeSS FG, Anti-Lag 2).".to_string(),
            ),
            last_checked_at: None,
            is_builtin: true,
        },
        ManagedProject {
            manifest: UniversalAdapterManifest {
                id: "nexus-larp-exp".to_string(),
                name: "Nexus LARP Experimental (Upstream main + PR #2811)".to_string(),
                description: "Build experimental isolada compilada localmente via LLVM/DXC/xwin com PR #2811 (correção objetos pretos/flickering NVIDIA), #432 (tiled shadows), #3758 (CFG shader opt), #3986 (descriptor sweep) e #3951 (DirectStorage 4x)."
                    .to_string(),
                author: "Nexus + LarpCity upstream".to_string(),
                icon_url: None,
                source_kind: "local_dir".to_string(),
                source_url: "https://github.com/larpcity/larp".to_string(),
                compatibility: "native_larp".to_string(),
                compatibility_reasons: vec![
                    "Canal experimental isolado preservando a instalação original intacta.".to_string(),
                    "Inclui PR #2811 (USER_ZERO em mesh-shader pixel stages NVIDIA) + shaders DXIL recompilados.".to_string(),
                ],
                executable_rel_path: "bin\\larp.exe".to_string(),
                launch_args_template: vec!["run".into(), "{game_exe}".into(), "--execute".into()],
                env_prefix: "LARP_".to_string(),
                extra_env: BTreeMap::new(),
                working_dir_mode: "runtime_root".to_string(),
                shares_larp_game_dir: true,
                isolated_cache_subdir: "nexus-larp-exp".to_string(),
                capabilities: EngineCapabilities {
                    pipeline_list: false,
                    pipeline_compile: false,
                    external_cache: true,
                    graphics_settings_ini: true,
                    stream_budget_cli: true,
                    card_budget_cli: true,
                    card_times: true,
                    dred: true,
                    f10_menu: true,
                },
                pipeline_contract: Some("larp-auto".to_string()),
            },
            installed_versions: Vec::new(),
            active_version: None,
            latest_remote_tag: None,
            latest_remote_published_at: None,
            readme_excerpt: Some(
                "Compilação experimental local isolada em engines\\nexus-larp-exp\\ (requer teste A/B antes de promover para estável)."
                    .to_string(),
            ),
            last_checked_at: None,
            is_builtin: true,
        },
        ManagedProject {
            manifest: UniversalAdapterManifest {
                id: "nexus-vodka".to_string(),
                name: "VODKA".to_string(),
                description: "Distribuição independente do projeto VODKA para Windows.".to_string(),
                author: "skuza-oss".to_string(),
                icon_url: None,
                source_kind: "github".to_string(),
                source_url: "https://github.com/skuza-oss/vodka".to_string(),
                compatibility: "independent".to_string(),
                compatibility_reasons: vec![
                    "Um único processo híbrido: não inicia dois executáveis simultaneamente.".to_string(),
                    "Base LARP incorporada no fork VODKA, com melhorias de heap, streaming, decompression e shaders.".to_string(),
                    "Requer NVIDIA RTX, Windows x64, AVX2/x86-64-v3 e recursos D3D12 listados pelo projeto.".to_string(),
                ],
                executable_rel_path: "vodka.exe".to_string(),
                launch_args_template: Vec::new(),
                env_prefix: "LARP_".to_string(),
                extra_env: BTreeMap::new(),
                working_dir_mode: "exe_dir".to_string(),
                shares_larp_game_dir: false,
                isolated_cache_subdir: "nexus-vodka".to_string(),
                capabilities: EngineCapabilities::default(),
                pipeline_contract: Some("none".to_string()),
            },
            installed_versions: Vec::new(),
            active_version: None,
            latest_remote_tag: None,
            latest_remote_published_at: None,
            readme_excerpt: Some("Projeto independente GPL-3.0-or-later. O repositório e os pacotes não incluem arquivos do jogo. Requisito oficial informado: NVIDIA RTX.".to_string()),
            last_checked_at: None,
            is_builtin: true,
        },
    ]
}

fn projects_registry_path() -> PathBuf {
    app_data_dir().join("projects.json")
}

fn adapters_dir_path() -> PathBuf {
    app_data_dir().join("adapters")
}

pub fn engines_install_root() -> PathBuf {
    crate::config::nexus_workspace_root_from_env()
        .unwrap_or_else(|| app_data_dir().parent().unwrap_or(&app_data_dir()).to_path_buf())
        .join("engines")
}

pub fn load_projects_at(registry_path: &Path) -> Vec<ManagedProject> {
    let mut projects: Vec<ManagedProject> = if let Ok(raw) = fs::read_to_string(registry_path) {
        serde_json::from_str(&raw).unwrap_or_default()
    } else {
        Vec::new()
    };

    for project in &mut projects {
        match project.manifest.id.as_str() {
            "nexus-hybrid-test1-vodka" if matches!(project.manifest.name.as_str(), "Nexus Hybrid — test1 + VODKA" | "Nexus Fusão — Motor Híbrido" | "LARP × VODKA") => {
                project.manifest.name = "Nexus Hydra".into();
                project.manifest.description = "Motor híbrido do Nexus LARP Launcher v1.0.13. Esta fusão combina o LARP test1 da LarpCity com a conversão paralela de texturas e três shaders do VODKA v0.4.14 em um só motor.".into();
                project.readme_excerpt = Some(project.manifest.description.clone());
            }
            "nexus-vodka" if project.manifest.name == "Nexus Hybrid (LARP + VODKA)" => {
                project.manifest.name = "VODKA".into();
                project.manifest.description = "Distribuição independente do projeto VODKA para Windows.".into();
            }
            _ => {}
        }
    }
    for builtin in builtin_managed_projects() {
        if !projects
            .iter()
            .any(|p| p.manifest.id == builtin.manifest.id)
        {
            projects.push(builtin);
        }
    }

    // Descobre automaticamente builds locais em engines\nexus-larp-exp\<tag>\ e a instalação padrão do LARP
    let mut candidate_roots: Vec<PathBuf> = vec![app_data_dir().join("engines")];
    if let Some(ws_parent) = registry_path.parent().and_then(Path::parent) {
        candidate_roots.push(ws_parent.join("engines"));
        let orig_larp = ws_parent.join("larp");
        let orig_exe = orig_larp.join("bin").join("larp.exe");
        if orig_exe.is_file() {
            let marker = fs::read_to_string(orig_larp.join(".nexus-larp-release.json"))
                .ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
            let build = crate::larp_install::parse_build_txt(&orig_larp.join("BUILD.txt"), &orig_exe);
            let marker_valid = build.as_ref().and_then(|b| b.sha256_matches) != Some(true);
            let tag = marker.as_ref().filter(|_| marker_valid).and_then(|m| m["version"].as_str())
                .filter(|v| !v.trim().is_empty()).map(str::to_owned)
                .or_else(|| build.as_ref().map(|b| b.version.clone())).unwrap_or_else(|| "local".into());
            let channel = marker.as_ref().and_then(|m| m["channel"].as_str()).unwrap_or("");
            let id = if channel.contains("larp-amd") { "iceboerg-larp-amd" } else { "larpcity-larp" };
            let dir = orig_larp.to_string_lossy().to_string();
            for proj in &mut projects {
                if !proj.is_builtin { continue; }
                let old = proj.installed_versions.iter().position(|v| v.install_dir.eq_ignore_ascii_case(&dir));
                if let Some(index) = old {
                    let old_tag = proj.installed_versions[index].tag.clone();
                    if proj.manifest.id != id {
                        proj.installed_versions.remove(index);
                        if proj.active_version.as_ref() == Some(&old_tag) { proj.active_version = None; }
                        continue;
                    }
                    proj.installed_versions[index].tag = tag.clone();
                    if proj.active_version.as_ref() == Some(&old_tag) { proj.active_version = Some(tag.clone()); }
                } else if proj.manifest.id == id {
                    proj.installed_versions.push(InstalledProjectVersion {
                        tag: tag.clone(), install_dir: dir.clone(), installed_at: Local::now().to_rfc3339(),
                        executable_path: orig_exe.to_string_lossy().to_string(),
                        sha256: None, size_bytes: fs::metadata(&orig_exe).map(|m| m.len()).unwrap_or(0),
                    });
                    if proj.active_version.is_none() { proj.active_version = Some(tag.clone()); }
                }
            }
        }
    }
    if let Some(root) = registry_path.parent().and_then(Path::parent) {
        let id = "nexus-hybrid-test1-vodka";
        for tag in ["v1.3.1-hydra.2", "v1.3.1-hydra.3"] {
        let dir = root.join("engines").join(id).join(tag);
        let exe = dir.join("bin/larp.exe");
        if let Some(meta) = fs::metadata(&exe).ok().filter(|m| m.is_file()) {
            let index = projects.iter().position(|p| p.manifest.id == id);
            let project = if let Some(i) = index { &mut projects[i] } else {
                let manifest = serde_json::from_str(include_str!("hydra-manifest.json"))
                    .expect("built-in Hydra manifest");
                projects.push(ManagedProject { manifest, is_builtin: true, ..Default::default() });
                projects.last_mut().unwrap()
            };
            if !project.installed_versions.iter().any(|v| v.tag == tag) {
                project.installed_versions.insert(0, InstalledProjectVersion {
                    tag: tag.into(), install_dir: dir.to_string_lossy().into_owned(),
                    installed_at: meta.modified().map(chrono::DateTime::<Local>::from)
                        .map(|t| t.to_rfc3339()).unwrap_or_default(),
                    executable_path: exe.to_string_lossy().into_owned(), sha256: None,
                    size_bytes: meta.len(),
                });
            }
        }
    }
    }
    if let Some(exp_proj) = projects.iter_mut().find(|p| p.manifest.id == "nexus-larp-exp") {
        for eng_root in candidate_roots {
            let exp_base = eng_root.join("nexus-larp-exp");
            if let Ok(entries) = fs::read_dir(&exp_base) {
                for entry in entries.flatten() {
                    let vdir = entry.path();
                    if !vdir.is_dir() {
                        continue;
                    }
                    let exe = vdir.join("bin").join("larp.exe");
                    if !exe.is_file() {
                        continue;
                    }
                    let tag = entry.file_name().to_string_lossy().to_string();
                    let dir_str = vdir.to_string_lossy().to_string();
                    if !exp_proj
                        .installed_versions
                        .iter()
                        .any(|v| v.tag == tag || v.install_dir.eq_ignore_ascii_case(&dir_str))
                    {
                        let size_bytes = fs::metadata(&exe).map(|m| m.len()).unwrap_or(0);
                        exp_proj.installed_versions.push(InstalledProjectVersion {
                            tag,
                            install_dir: dir_str,
                            installed_at: Local::now().to_rfc3339(),
                            executable_path: exe.to_string_lossy().to_string(),
                            sha256: None,
                            size_bytes,
                        });
                    }
                }
            }
        }
    }

    projects
}

pub fn save_projects_at(
    registry_path: &Path,
    adapters_dir: &Path,
    projects: &[ManagedProject],
) -> AppResult<()> {
    let json = serde_json::to_string_pretty(projects)?;
    atomic_write_str(registry_path, &json)?;
    fs::create_dir_all(adapters_dir)?;
    for p in projects {
        let safe_id = sanitize_slug(&p.manifest.id);
        if !safe_id.is_empty() {
            let manifest_json = serde_json::to_string_pretty(&p.manifest)?;
            let _ = atomic_write_str(&adapters_dir.join(format!("{safe_id}.json")), &manifest_json);
        }
    }
    Ok(())
}

pub fn list_managed_projects() -> Vec<ManagedProject> {
    let reg = projects_registry_path();
    let list = load_projects_at(&reg);
    if !reg.is_file() {
        let _ = save_projects_at(&reg, &adapters_dir_path(), &list);
    }
    list
}

fn decode_base64_utf8(raw: &str) -> Option<String> {
    // Decodificação simples de base64 (respostas README do GitHub vêm com quebras de linha)
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bytes = Vec::new();
    let mut val = 0u32;
    let mut valb: i32 = -8;
    for b in raw.bytes() {
        if b == b'=' {
            break;
        }
        if b.is_ascii_whitespace() {
            continue;
        }
        let pos = TABLE.iter().position(|&c| c == b)? as u32;
        val = (val << 6) + pos;
        valb += 6;
        if valb >= 0 {
            bytes.push(((val >> valb) & 0xFF) as u8);
            valb -= 8;
        }
    }
    String::from_utf8(bytes).ok()
}

pub async fn discover_project_from_source(
    source_input: &str,
    custom_name: Option<&str>,
) -> AppResult<ManagedProject> {
    let parsed = parse_project_source(source_input)?;
    let custom_clean = custom_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    if parsed.kind == "local_dir" {
        let dir = PathBuf::from(&parsed.normalized_url);
        if !dir.is_dir() {
            return Err(AppError::InvalidPath(format!(
                "Diretório local não encontrado: {}",
                dir.display()
            )));
        }
        let insp = inspect_local_runtime_structure(&dir);
        let folder_name = dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Projeto Local")
            .to_string();
        let display_name = custom_clean.unwrap_or_else(|| folder_name.clone());
        let (size_bytes, _) = dir_size_and_count(&dir);
        let installed_ver = if !insp.executable_rel_path.is_empty() {
            let exe_full = dir.join(&insp.executable_rel_path);
            vec![InstalledProjectVersion {
                tag: "local".to_string(),
                install_dir: dir.to_string_lossy().to_string(),
                installed_at: Local::now().to_rfc3339(),
                executable_path: exe_full.to_string_lossy().to_string(),
                sha256: crate::atomic::sha256_file(&exe_full).ok(),
                size_bytes,
            }]
        } else {
            Vec::new()
        };

        let args = if insp.compatibility == "independent" {
            Vec::new()
        } else {
            vec!["run".into(), "{game_exe}".into(), "--execute".into()]
        };
        return Ok(ManagedProject {
            manifest: UniversalAdapterManifest {
                id: parsed.suggested_id,
                name: display_name,
                description: format!("Instalação local analisada em `{}`.", dir.display()),
                author: "Local".to_string(),
                icon_url: None,
                source_kind: "local_dir".to_string(),
                source_url: dir.to_string_lossy().to_string(),
                compatibility: insp.compatibility,
                compatibility_reasons: insp.reasons,
                executable_rel_path: insp.executable_rel_path,
                launch_args_template: args,
                env_prefix: insp.env_prefix,
                extra_env: BTreeMap::new(),
                working_dir_mode: "runtime_root".to_string(),
                shares_larp_game_dir: insp.shares_larp_game_dir,
                isolated_cache_subdir: folder_name.to_ascii_lowercase(),
                capabilities: insp.capabilities,
                pipeline_contract: insp.pipeline_contract,
            },
            installed_versions: installed_ver,
            active_version: Some("local".to_string()),
            latest_remote_tag: None,
            latest_remote_published_at: None,
            readme_excerpt: fs::read_to_string(dir.join("README.md"))
                .ok()
                .map(|r| r.chars().take(600).collect()),
            last_checked_at: Some(Local::now().to_rfc3339()),
            is_builtin: false,
        });
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| AppError::Network(e.to_string()))?;

    let mut manifest = UniversalAdapterManifest {
        id: parsed.suggested_id.clone(),
        name: custom_clean.clone().unwrap_or_else(|| {
            parsed
                .owner_repo
                .clone()
                .unwrap_or_else(|| "Projeto Remoto".to_string())
        }),
        source_kind: parsed.kind.clone(),
        source_url: parsed.normalized_url.clone(),
        isolated_cache_subdir: parsed.suggested_id.clone(),
        ..Default::default()
    };
    let mut latest_remote_tag = parsed.direct_tag.clone();
    let mut latest_remote_published_at = None;
    let mut readme_excerpt = None;

    if (parsed.kind == "github" || parsed.kind == "release_url") && parsed.owner_repo.is_some() {
        let owner_repo = parsed.owner_repo.as_deref().unwrap_or("");
        let repo_api = format!("https://api.github.com/repos/{owner_repo}");
        if let Ok(resp) = client
            .get(&repo_api)
            .header(USER_AGENT, "NexusLARPLauncher-ProjectManager")
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    if custom_clean.is_none() {
                        if let Some(full) = json.get("full_name").and_then(|v| v.as_str()) {
                            manifest.name = full.to_string();
                        }
                    }
                    if let Some(desc) = json.get("description").and_then(|v| v.as_str()) {
                        manifest.description = desc.to_string();
                    }
                    if let Some(owner) = json
                        .get("owner")
                        .and_then(|o| o.get("login"))
                        .and_then(|v| v.as_str())
                    {
                        manifest.author = owner.to_string();
                    }
                    if let Some(avatar) = json
                        .get("owner")
                        .and_then(|o| o.get("avatar_url"))
                        .and_then(|v| v.as_str())
                    {
                        manifest.icon_url = Some(avatar.to_string());
                    }
                }
            }
        }

        if let Ok(rm_resp) = client
            .get(format!("https://api.github.com/repos/{owner_repo}/readme"))
            .header(USER_AGENT, "NexusLARPLauncher-ProjectManager")
            .send()
            .await
        {
            if rm_resp.status().is_success() {
                if let Ok(rm_json) = rm_resp.json::<serde_json::Value>().await {
                    if let Some(b64) = rm_json.get("content").and_then(|v| v.as_str()) {
                        if let Some(txt) = decode_base64_utf8(b64) {
                            readme_excerpt = Some(txt.chars().take(700).collect());
                        }
                    }
                }
            }
        }
    } else if parsed.kind == "gitlab" && parsed.owner_repo.is_some() {
        let encoded = urlencoding_path(parsed.owner_repo.as_deref().unwrap_or(""));
        let api_url = format!("https://gitlab.com/api/v4/projects/{encoded}");
        if let Ok(resp) = client
            .get(&api_url)
            .header(USER_AGENT, "NexusLARPLauncher-ProjectManager")
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    if custom_clean.is_none() {
                        if let Some(n) = json.get("name_with_namespace").and_then(|v| v.as_str()) {
                            manifest.name = n.to_string();
                        }
                    }
                    if let Some(d) = json.get("description").and_then(|v| v.as_str()) {
                        manifest.description = d.to_string();
                    }
                    if let Some(av) = json.get("avatar_url").and_then(|v| v.as_str()) {
                        manifest.icon_url = Some(av.to_string());
                    }
                    if let Some(ns) = json
                        .get("namespace")
                        .and_then(|n| n.get("name"))
                        .and_then(|v| v.as_str())
                    {
                        manifest.author = ns.to_string();
                    }
                }
            }
        }
    } else if parsed.kind == "codeberg" && parsed.owner_repo.is_some() {
        let host = parsed.host.as_deref().unwrap_or("codeberg.org");
        let owner_repo = parsed.owner_repo.as_deref().unwrap_or("");
        let api_url = format!("https://{host}/api/v1/repos/{owner_repo}");
        if let Ok(resp) = client
            .get(&api_url)
            .header(USER_AGENT, "NexusLARPLauncher-ProjectManager")
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    if custom_clean.is_none() {
                        if let Some(n) = json.get("full_name").and_then(|v| v.as_str()) {
                            manifest.name = n.to_string();
                        }
                    }
                    if let Some(d) = json.get("description").and_then(|v| v.as_str()) {
                        manifest.description = d.to_string();
                    }
                    if let Some(owner) = json
                        .get("owner")
                        .and_then(|o| o.get("username"))
                        .and_then(|v| v.as_str())
                    {
                        manifest.author = owner.to_string();
                    }
                    if let Some(av) = json
                        .get("owner")
                        .and_then(|o| o.get("avatar_url"))
                        .and_then(|v| v.as_str())
                    {
                        manifest.icon_url = Some(av.to_string());
                    }
                }
            }
        }
    }

    // Classifica honestamente a partir de releases/descrição — sem presumir compatibilidade antes de validar binários
    let mut temp_project = ManagedProject {
        manifest: manifest.clone(),
        installed_versions: Vec::new(),
        active_version: None,
        latest_remote_tag: latest_remote_tag.clone(),
        latest_remote_published_at: None,
        readme_excerpt: readme_excerpt.clone(),
        last_checked_at: Some(Local::now().to_rfc3339()),
        is_builtin: false,
    };

    if let Ok(rels) = fetch_project_releases(&temp_project, true).await {
        if let Some(top) = rels.first() {
            latest_remote_tag = Some(top.tag_name.clone());
            latest_remote_published_at = Some(top.published_at.clone());
            let has_larp_zip = top
                .assets
                .iter()
                .any(|a| a.name.to_ascii_lowercase().contains("larp"));
            if has_larp_zip
                && (readme_excerpt
                    .as_deref()
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .contains("larp.exe")
                    || manifest.description.to_ascii_lowercase().contains("larp"))
            {
                manifest.compatibility = "adapted".to_string();
                manifest.env_prefix = "LARP_".to_string();
                manifest.executable_rel_path = "bin\\larp.exe".to_string();
                manifest.shares_larp_game_dir = true;
                manifest.compatibility_reasons.push(
                    "Releases possuem pacote LARP e README referencia `larp.exe` (validação completa após download/extração)."
                        .to_string(),
                );
                manifest.capabilities.external_cache = true;
                manifest.capabilities.graphics_settings_ini = true;
            } else {
                manifest.compatibility = "unknown".to_string();
                manifest.compatibility_reasons.push(
                    "Repositório remoto indexado; compatibilidade definitiva será validada ao baixar/inspecionar o binário da release."
                        .to_string(),
                );
            }
        }
    }

    temp_project.manifest = manifest;
    temp_project.latest_remote_tag = latest_remote_tag;
    temp_project.latest_remote_published_at = latest_remote_published_at;
    Ok(temp_project)
}

fn urlencoding_path(raw: &str) -> String {
    raw.replace('/', "%2F")
}

fn cache_file_for_project(project_id: &str) -> PathBuf {
    app_data_dir()
        .join("cache")
        .join(format!("releases-{}.json", sanitize_slug(project_id)))
}

fn is_cache_fresh(path: &Path, ttl_secs: u64) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    let Ok(mod_t) = meta.modified() else {
        return false;
    };
    SystemTime::now()
        .duration_since(mod_t)
        .map(|d| d.as_secs() < ttl_secs)
        .unwrap_or(false)
}

pub async fn fetch_project_releases(
    project: &ManagedProject,
    force_refresh: bool,
) -> AppResult<Vec<ProjectReleaseInfo>> {
    let cache_path = cache_file_for_project(&project.manifest.id);
    if !force_refresh && is_cache_fresh(&cache_path, RELEASES_CACHE_TTL_SECS) {
        if let Ok(raw) = fs::read_to_string(&cache_path) {
            if let Ok(cached) = serde_json::from_str::<Vec<ProjectReleaseInfo>>(&raw) {
                return Ok(cached);
            }
        }
    }

    let parsed = parse_project_source(&project.manifest.source_url)?;
    if parsed.kind == "local_dir" {
        return Ok(Vec::new());
    }
    if parsed.kind == "release_url" && parsed.direct_tag.is_none() {
        let name = project
            .manifest
            .source_url
            .rsplit('/')
            .next()
            .unwrap_or("package.zip")
            .to_string();
        return Ok(vec![ProjectReleaseInfo {
            tag_name: "direct".to_string(),
            name: name.clone(),
            published_at: String::new(),
            prerelease: false,
            html_url: project.manifest.source_url.clone(),
            body: "URL direta de pacote informada manualmente.".to_string(),
            assets: vec![ProjectReleaseAsset {
                name: name.clone(),
                size: 0,
                download_url: project.manifest.source_url.clone(),
                expected_sha256: None,
                os_hint: if name.to_ascii_lowercase().contains("linux") {
                    "Linux".into()
                } else {
                    "Windows".into()
                },
                compatible_with_host: !name.to_ascii_lowercase().contains("linux"),
            }],
        }]);
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| AppError::Network(e.to_string()))?;

    let owner_repo = parsed.owner_repo.unwrap_or_default();
    let api_url = match parsed.kind.as_str() {
        "gitlab" => format!(
            "https://gitlab.com/api/v4/projects/{}/releases?per_page=15",
            urlencoding_path(&owner_repo)
        ),
        "codeberg" => format!(
            "https://{}/api/v1/repos/{owner_repo}/releases?limit=15",
            parsed.host.as_deref().unwrap_or("codeberg.org")
        ),
        _ => format!("https://api.github.com/repos/{owner_repo}/releases?per_page=15"),
    };

    let resp = client
        .get(&api_url)
        .header(USER_AGENT, "NexusLARPLauncher-ProjectManager")
        .send()
        .await;

    let resp = match resp {
        Ok(r) => r,
        Err(e) => {
            if let Ok(raw) = fs::read_to_string(&cache_path) {
                if let Ok(cached) = serde_json::from_str::<Vec<ProjectReleaseInfo>>(&raw) {
                    return Ok(cached);
                }
            }
            return Err(AppError::Network(format!(
                "Falha ao consultar releases ({}): {e}",
                project.manifest.name
            )));
        }
    };

    let status = resp.status();
    if status.as_u16() == 403 || status.as_u16() == 429 {
        if let Ok(raw) = fs::read_to_string(&cache_path) {
            if let Ok(cached) = serde_json::from_str::<Vec<ProjectReleaseInfo>>(&raw) {
                return Ok(cached);
            }
        }
        return Err(AppError::Network(
            "Limite temporário da API atingido (HTTP 403/429). Aguarde alguns minutos ou use o cache existente."
                .into(),
        ));
    }
    if !status.is_success() {
        return Err(AppError::Network(format!(
            "API retornou status {status} para {}",
            project.manifest.name
        )));
    }

    let items: Vec<serde_json::Value> = resp
        .json()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;

    let mut out = Vec::new();
    for item in items {
        let tag_name = item
            .get("tag_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if tag_name.is_empty() {
            continue;
        }
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(&tag_name)
            .to_string();
        let published_at = item
            .get("published_at")
            .or_else(|| item.get("released_at"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let prerelease = item
            .get("prerelease")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let html_url = item
            .get("html_url")
            .or_else(|| item.get("_links").and_then(|l| l.get("self")))
            .and_then(|v| v.as_str())
            .unwrap_or(&project.manifest.source_url)
            .to_string();
        let body = item
            .get("body")
            .or_else(|| item.get("description"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let sha_map = parse_sha256_table(&body);

        let mut assets = Vec::new();
        if let Some(arr) = item.get("assets").and_then(|v| v.as_array()) {
            for a in arr {
                let a_name = a.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let a_url = a
                    .get("browser_download_url")
                    .or_else(|| a.get("url"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let a_size = a.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
                if a_name.is_empty() || a_url.is_empty() {
                    continue;
                }
                let lower = a_name.to_ascii_lowercase();
                let is_linux = lower.contains("linux") || lower.ends_with(".tar.gz");
                assets.push(ProjectReleaseAsset {
                    name: a_name.clone(),
                    size: a_size,
                    download_url: a_url,
                    expected_sha256: sha_map.get(&a_name).cloned(),
                    os_hint: if is_linux { "Linux".into() } else { "Windows".into() },
                    compatible_with_host: !is_linux && (lower.ends_with(".zip") || lower.ends_with(".exe")),
                });
            }
        }
        // GitLab asset links ficam em assets.links
        if assets.is_empty() {
            if let Some(arr) = item
                .get("assets")
                .and_then(|a| a.get("links"))
                .and_then(|v| v.as_array())
            {
                for a in arr {
                    let a_name = a.get("name").and_then(|v| v.as_str()).unwrap_or("asset").to_string();
                    let a_url = a
                        .get("direct_asset_url")
                        .or_else(|| a.get("url"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    if a_url.is_empty() {
                        continue;
                    }
                    let lower = a_name.to_ascii_lowercase();
                    assets.push(ProjectReleaseAsset {
                        name: a_name,
                        size: 0,
                        download_url: a_url,
                        expected_sha256: None,
                        os_hint: if lower.contains("linux") { "Linux".into() } else { "Windows".into() },
                        compatible_with_host: !lower.contains("linux"),
                    });
                }
            }
        }

        out.push(ProjectReleaseInfo {
            tag_name,
            name,
            published_at,
            prerelease,
            html_url,
            body,
            assets,
        });
    }

    if let Ok(json) = serde_json::to_string(&out) {
        let _ = atomic_write_str(&cache_path, &json);
    }

    Ok(out)
}

pub async fn install_project_release(
    app: Option<&tauri::AppHandle>,
    project_id: &str,
    tag: &str,
    asset_url: &str,
    asset_name: &str,
    expected_sha256: Option<&str>,
) -> AppResult<ManagedProject> {
    let reg_path = projects_registry_path();
    let mut projects = load_projects_at(&reg_path);
    let idx = projects
        .iter()
        .position(|p| p.manifest.id == project_id)
        .ok_or_else(|| AppError::Validation(format!("Projeto não encontrado: {project_id}")))?;

    let safe_id = sanitize_slug(project_id);
    let safe_tag = sanitize_slug(tag);
    if safe_id.is_empty() || safe_tag.is_empty() {
        return Err(AppError::Validation("ID ou tag inválidos para instalação.".into()));
    }

    let engines_root = engines_install_root();
    let dest_dir = engines_root.join(&safe_id).join(&safe_tag);
    if dest_dir.exists() {
        return Err(AppError::Validation("Uma instalação já ocupa esta pasta. Selecione a versão existente.".into()));
    }
    if projects[idx].is_builtin && asset_name.to_ascii_lowercase().contains("update") {
        return Err(AppError::Validation("Para uma versão isolada, selecione o pacote FULL. A Central de Atualizações aplica pacotes UPDATE sobre a base instalada.".into()));
    }
    fs::create_dir_all(dest_dir.parent().unwrap())?;

    let downloads_dir = app_data_dir().join("downloads").join(&safe_id);
    fs::create_dir_all(&downloads_dir)?;
    let safe_file_name = asset_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect::<String>();
    let dl_path = downloads_dir.join(&safe_file_name);

    let emit = |stage: &str, downloaded: u64, total: Option<u64>, msg: String| {
        if let Some(a) = app {
            let pct = total
                .filter(|&t| t > 0)
                .map_or(0.0, |t| ((downloaded as f64) / (t as f64)) * 100.0);
            let _ = a.emit(
                "bg-job-progress",
                UpdateProgressEvent {
                    stage: stage.to_string(),
                    downloaded_bytes: downloaded,
                    total_bytes: total,
                    percent: pct,
                    message: msg,
                },
            );
        }
    };

    emit("downloading", 0, None, format!("Baixando {asset_name}..."));
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| AppError::Network(e.to_string()))?;
    let resp = client
        .get(asset_url)
        .header(USER_AGENT, "NexusLARPLauncher-ProjectManager")
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    if !resp.status().is_success() {
        return Err(AppError::Network(format!(
            "Falha ao baixar {asset_name}: HTTP {}",
            resp.status()
        )));
    }
    let total_bytes = resp.content_length();
    let mut file = fs::File::create(&dl_path)?;
    let mut hasher = Sha256::new();
    let mut downloaded = 0u64;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk.map_err(|e| AppError::Network(e.to_string()))?;
        std::io::Write::write_all(&mut file, &bytes)?;
        hasher.update(&bytes);
        downloaded += bytes.len() as u64;
        if downloaded % (2 * 1024 * 1024) < bytes.len() as u64 {
            emit(
                "downloading",
                downloaded,
                total_bytes,
                format!("Baixando {asset_name} ({:.1} MB)...", downloaded as f64 / 1_048_576.0),
            );
        }
    }
    std::io::Write::flush(&mut file)?;
    drop(file);

    let computed_sha = hex::encode(hasher.finalize());
    let pinned_vodka = project_id == "nexus-vodka" && tag == crate::vodka::TAG;
    if pinned_vodka && !computed_sha.eq_ignore_ascii_case(crate::vodka::ZIP_SHA256) {
        return Err(AppError::Security("O pacote difere do ZIP oficial do VODKA v0.4.14.".into()));
    }
    if let Some(exp) = expected_sha256.map(str::trim).filter(|s| !s.is_empty()) {
        if !computed_sha.eq_ignore_ascii_case(exp) {
            let _ = fs::remove_file(&dl_path);
            return Err(AppError::Security(format!(
                "SHA-256 inválido em {asset_name}: esperado {exp}, obtido {computed_sha}."
            )));
        }
    }

    emit("extracting", downloaded, total_bytes, format!("Extraindo {asset_name} com segurança..."));
    if safe_file_name.to_ascii_lowercase().ends_with(".zip") {
        let staging = tempfile::Builder::new().prefix(".install-").tempdir_in(engines_root.join(&safe_id))?;
        let stage_tmp = staging.path().join("package");
        safe_extract_zip(&dl_path, &stage_tmp)?;
        // Desaninha se o ZIP tiver apenas uma pasta raiz (ex.: Larp\bin\larp.exe)
        let mut src_root = stage_tmp.clone();
        if !src_root.join("bin").is_dir() {
            let subdirs: Vec<PathBuf> = fs::read_dir(&src_root)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            if subdirs.len() == 1 {
                src_root = subdirs[0].clone();
            }
        }
        if pinned_vodka {
            emit("runtimes", downloaded, None, "Instalando DLLs verificadas do VODKA…".into());
            let dir = src_root.clone();
            tokio::task::spawn_blocking(move || crate::vodka::install_dependencies(&dir))
                .await.map_err(|e| AppError::Process(e.to_string()))??;
        }
        fs::rename(&src_root, &dest_dir)?;
    } else if safe_file_name.to_ascii_lowercase().ends_with(".exe") {
        fs::create_dir(&dest_dir)?;
        fs::copy(&dl_path, dest_dir.join(&safe_file_name))?;
    } else {
        return Err(AppError::Validation(
            "Formato de pacote não suportado automaticamente (esperado .zip ou .exe).".into(),
        ));
    }

    // Re-inspeciona a estrutura REAL extraída para atualizar compatibilidade sem nunca auto-executar nada!
    let insp = inspect_local_runtime_structure(&dest_dir);
    let exe_full = if insp.executable_rel_path.is_empty() {
        dest_dir.join(&safe_file_name)
    } else {
        dest_dir.join(&insp.executable_rel_path)
    };
    let (size_bytes, _) = dir_size_and_count(&dest_dir);

    let proj = &mut projects[idx];
    if !proj.is_builtin {
        if insp.compatibility == "independent" && proj.manifest.launch_args_template == ["run", "{game_exe}", "--execute"] {
            proj.manifest.launch_args_template.clear();
        }
        proj.manifest.compatibility = insp.compatibility;
        proj.manifest.compatibility_reasons = insp.reasons;
        proj.manifest.executable_rel_path = insp.executable_rel_path;
        proj.manifest.env_prefix = insp.env_prefix;
        proj.manifest.shares_larp_game_dir = insp.shares_larp_game_dir;
        proj.manifest.capabilities = insp.capabilities;
        proj.manifest.pipeline_contract = insp.pipeline_contract;
    }

    proj.installed_versions.retain(|v| v.tag != tag);
    proj.installed_versions.push(InstalledProjectVersion {
        tag: tag.to_string(),
        install_dir: dest_dir.to_string_lossy().to_string(),
        installed_at: Local::now().to_rfc3339(),
        executable_path: exe_full.to_string_lossy().to_string(),
        sha256: Some(computed_sha),
        size_bytes,
    });
    proj.latest_remote_tag = proj.latest_remote_tag.clone().or_else(|| Some(tag.to_string()));
    let updated = proj.clone();
    save_projects_at(&reg_path, &adapters_dir_path(), &projects)?;

    append_launcher_log(
        "INFO",
        &format!(
            "Nexus Project Manager: instalada versão {} de {} em {}.",
            tag,
            updated.manifest.name,
            dest_dir.display()
        ),
    );
    append_operation_history(
        "update",
        &format!("Projeto instalado: {} ({tag})", updated.manifest.name),
        &format!("Extraído com verificação para {}", dest_dir.display()),
        true,
    );
    let _ = launcher_log_file();
    Ok(updated)
}

pub fn uninstall_project_version_at(
    reg_path: &Path,
    adapters_dir: &Path,
    engines_root: &Path,
    project_id: &str,
    tag: &str,
) -> AppResult<ManagedProject> {
    let mut projects = load_projects_at(reg_path);
    let idx = projects
        .iter()
        .position(|p| p.manifest.id == project_id)
        .ok_or_else(|| AppError::Validation(format!("Projeto não encontrado: {project_id}")))?;
    let proj = &mut projects[idx];

    if let Some(pos) = proj.installed_versions.iter().position(|v| v.tag == tag) {
        let ver = proj.installed_versions[pos].clone();
        let target_dir = PathBuf::from(&ver.install_dir);
        // Guarda de segurança: nunca apagar pastas fora do diretório `engines` gerenciado (preserva saves/jogo)
        let expected = engines_root.join(sanitize_slug(project_id)).join(sanitize_slug(tag));
        if expected.canonicalize().ok() != target_dir.canonicalize().ok() {
            return Err(AppError::Validation("Somente pastas de versões gerenciadas podem ser removidas.".into()));
        }
        if let (Ok(canon_root), Ok(canon_target)) =
            (engines_root.canonicalize(), target_dir.canonicalize())
        {
            if canon_target.starts_with(&canon_root) && canon_target != canon_root {
                fs::remove_dir_all(&canon_target)?;
            }
        }
        proj.installed_versions.remove(pos);
        if proj.active_version.as_deref() == Some(tag) {
            proj.active_version = proj.installed_versions.first().map(|v| v.tag.clone());
        }
    }

    let updated = proj.clone();
    save_projects_at(reg_path, adapters_dir, &projects)?;
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_hydra_keeps_prior_selection_and_registry() {
        let root = std::env::temp_dir().join(format!("hydra-opt-in-{}", std::process::id()));
        let registry = root.join("launcher/projects.json");
        let id = "nexus-hybrid-test1-vodka";
        let bin = root.join("engines").join(id).join("v1.3.1-hydra.2/bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("larp.exe"), b"fixture").unwrap();
        let mut hydra = load_projects_at(&registry).into_iter().find(|p| p.manifest.id == id).unwrap();
        assert!(hydra.active_version.is_none());
        assert!(!registry.exists());
        hydra.installed_versions[0].tag = "older".into();
        hydra.active_version = Some("older".into());
        let prior = serde_json::to_vec(&vec![hydra]).unwrap();
        fs::create_dir_all(registry.parent().unwrap()).unwrap();
        fs::write(&registry, &prior).unwrap();
        let list = load_projects_at(&registry);
        let hydra = list.iter().find(|p| p.manifest.id == id).unwrap();
        assert_eq!(hydra.active_version.as_deref(), Some("older"));
        assert_eq!(hydra.installed_versions.len(), 2);
        assert_eq!(fs::read(&registry).unwrap(), prior);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn discovers_the_separate_ram_engine_without_activating_it() {
        let base = std::env::temp_dir().join(format!("nexus-pm-engine-discovery-{}", std::process::id()));
        let registry = base.join("launcher").join("projects.json");
        let tag = "v1.3.1-test1-nexus-ram.1";
        let install = base.join("engines").join("nexus-larp-exp").join(tag);
        let exe = install.join("bin").join("larp.exe");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, b"test-only executable marker").unwrap();

        let projects = load_projects_at(&registry);
        let experimental = projects.iter().find(|p| p.manifest.id == "nexus-larp-exp").unwrap();
        let version = experimental.installed_versions.iter().find(|v| v.tag == tag).unwrap();
        assert_eq!(version.install_dir, install.to_string_lossy());
        assert_eq!(version.executable_path, exe.to_string_lossy());
        assert_eq!(version.size_bytes, b"test-only executable marker".len() as u64);
        assert!(experimental.active_version.is_none());

        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn parses_github_gitlab_codeberg_and_local_sources() {
        let gh = parse_project_source("https://github.com/larpcity/larp").unwrap();
        assert_eq!(gh.kind, "github");
        assert_eq!(gh.owner_repo.as_deref(), Some("larpcity/larp"));
        assert_eq!(gh.suggested_id, "larpcity-larp");

        let gl = parse_project_source("https://gitlab.com/team/sub/my-fork").unwrap();
        assert_eq!(gl.kind, "gitlab");
        assert_eq!(gl.owner_repo.as_deref(), Some("team/sub/my-fork"));

        let cb = parse_project_source("https://codeberg.org/dev/engine-port").unwrap();
        assert_eq!(cb.kind, "codeberg");
        assert_eq!(cb.owner_repo.as_deref(), Some("dev/engine-port"));

        let loc = parse_project_source("E:\\Engines\\CustomPort").unwrap();
        assert_eq!(loc.kind, "local_dir");
        assert_eq!(loc.suggested_id, "local-customport");
    }

    #[test]
    fn classifies_native_larp_adapted_independent_and_unknown_by_real_files() {
        let base = std::env::temp_dir().join(format!("nexus-pm-inspect-{}", std::process::id()));
        let larp_dir = base.join("larp-copy");
        let dd_dir = base.join("dd-copy");
        let ind_dir = base.join("custom-emu");
        let empty_dir = base.join("empty");
        let vodka_dir = base.join("vodka-copy");

        fs::create_dir_all(larp_dir.join("bin")).unwrap();
        fs::write(larp_dir.join("bin").join("larp.exe"), b"MZ").unwrap();
        let i_larp = inspect_local_runtime_structure(&larp_dir);
        assert_eq!(i_larp.compatibility, "native_larp");
        assert!(i_larp.capabilities.stream_budget_cli);

        fs::create_dir_all(dd_dir.join("bin")).unwrap();
        fs::create_dir_all(dd_dir.join("scripts")).unwrap();
        fs::write(dd_dir.join("bin").join("doomsday.exe"), b"MZ").unwrap();
        fs::write(dd_dir.join("scripts").join("launch.ps1"), b"").unwrap();
        let i_dd = inspect_local_runtime_structure(&dd_dir);
        assert_eq!(i_dd.compatibility, "adapted");
        assert_eq!(i_dd.pipeline_contract.as_deref(), Some("script-20-21-22"));
        assert!(i_dd.capabilities.pipeline_list);

        fs::create_dir_all(&ind_dir).unwrap();
        fs::write(ind_dir.join("xenia_canary.exe"), b"MZ").unwrap();
        let i_ind = inspect_local_runtime_structure(&ind_dir);
        assert_eq!(i_ind.compatibility, "independent");
        assert!(!i_ind.shares_larp_game_dir);

        fs::create_dir_all(&vodka_dir).unwrap();
        fs::write(vodka_dir.join("vodka-launcher.exe"), b"GUI marker").unwrap();
        fs::write(vodka_dir.join("vodka.exe"), b"CLI marker").unwrap();
        let i_vodka = inspect_local_runtime_structure(&vodka_dir);
        assert_eq!(i_vodka.compatibility, "independent");
        assert_eq!(i_vodka.executable_rel_path, "vodka.exe");
        assert_eq!(i_vodka.pipeline_contract.as_deref(), Some("vodka-cli"));
        assert!(!i_vodka.shares_larp_game_dir);

        let builtins = builtin_managed_projects();
        let hybrid = builtins.iter().find(|p| p.manifest.id == "nexus-vodka").unwrap();
        assert_eq!(hybrid.manifest.compatibility, "independent");
        assert_eq!(hybrid.manifest.source_url, "https://github.com/skuza-oss/vodka");

        fs::create_dir_all(&empty_dir).unwrap();
        let i_emp = inspect_local_runtime_structure(&empty_dir);
        assert_eq!(i_emp.compatibility, "unknown");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn persists_multiple_versions_and_safely_uninstalls_old_version_without_touching_saves() {
        let base = std::env::temp_dir().join(format!("nexus-pm-store-{}", std::process::id()));
        let reg = base.join("projects.json");
        let adapters = base.join("adapters");
        let engines = base.join("engines");
        let saves_dir = base.join("data").join("7952987A").join("storage");
        let v1_dir = engines.join("larpcity-larp").join("v1-2-6");
        let v2_dir = engines.join("larpcity-larp").join("v1-3-0");
        fs::create_dir_all(&saves_dir).unwrap();
        fs::create_dir_all(&v1_dir).unwrap();
        fs::create_dir_all(&v2_dir).unwrap();
        fs::write(saves_dir.join("save.dat"), b"USER_SAVE").unwrap();
        fs::write(v1_dir.join("larp.exe"), b"MZ").unwrap();
        fs::write(v2_dir.join("larp.exe"), b"MZ").unwrap();

        let mut list = load_projects_at(&reg);
        let p = list
            .iter_mut()
            .find(|x| x.manifest.id == "larpcity-larp")
            .unwrap();
        p.installed_versions = vec![
            InstalledProjectVersion {
                tag: "v1.2.6".into(),
                install_dir: v1_dir.to_string_lossy().to_string(),
                installed_at: "2026-12-08".into(),
                executable_path: v1_dir.join("larp.exe").to_string_lossy().to_string(),
                sha256: None,
                size_bytes: 2,
            },
            InstalledProjectVersion {
                tag: "v1.3.0".into(),
                install_dir: v2_dir.to_string_lossy().to_string(),
                installed_at: "2026-12-09".into(),
                executable_path: v2_dir.join("larp.exe").to_string_lossy().to_string(),
                sha256: None,
                size_bytes: 2,
            },
        ];
        p.active_version = Some("v1.3.0".into());
        save_projects_at(&reg, &adapters, &list).unwrap();
        assert!(adapters.join("larpcity-larp.json").is_file());

        let after = uninstall_project_version_at(
            &reg,
            &adapters,
            &engines,
            "larpcity-larp",
            "v1.2.6",
        )
        .unwrap();
        assert_eq!(after.installed_versions.len(), 1);
        assert_eq!(after.installed_versions[0].tag, "v1.3.0");
        assert!(!v1_dir.exists());
        assert!(v2_dir.exists());
        assert!(saves_dir.join("save.dat").is_file());

        let _ = fs::remove_dir_all(&base);
    }
}
