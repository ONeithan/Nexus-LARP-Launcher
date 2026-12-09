use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::atomic::atomic_write_str;
use crate::config::profiles_file_path;
use crate::error::{AppError, AppResult};
use crate::ini::{load_ini, save_ini, IniDocument};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchProfile {
    pub id: String,
    pub name: String,
    pub description: String,
    pub builtin: bool,
    pub console: String,
    pub resolution: String,
    pub frame_rate: String,
    pub upscaler: String,
    pub upscaler_mode: String,
    pub upscaler_sharpening: String,
    pub frame_generation: String,
    pub frame_generator: String,
    pub reflex: String,
    pub texture_detail: String,
    pub display_mode: String,
    pub perf_overlay: String,
    pub stream_budget: String,
    pub card_budget: String,
    pub nvapi_cvv: String,
    pub extra_picture: BTreeMap<String, String>,
}

pub fn builtin_profiles() -> Vec<LaunchProfile> {
    vec![
        LaunchProfile {
            id: "desempenho-maximo".into(),
            name: "Desempenho máximo".into(),
            description: "Melhor equilíbrio entre FPS estável (~19–23+ FPS) e nitidez em 936p com Series S, Upscaler Balanced e texturas 1 level down.".into(),
            builtin: true,
            console: "series-s".into(),
            resolution: "1664x936".into(),
            frame_rate: "60".into(),
            upscaler: "dlss".into(),
            upscaler_mode: "balanced".into(),
            upscaler_sharpening: "0.3".into(),
            frame_generation: "off".into(),
            frame_generator: "dlss".into(),
            reflex: "boost".into(),
            texture_detail: "1 level down".into(),
            display_mode: "borderless".into(),
            perf_overlay: "mini".into(),
            stream_budget: "default".into(),
            card_budget: "".into(),
            nvapi_cvv: "default".into(),
            extra_picture: BTreeMap::new(),
        },
        LaunchProfile {
            id: "equilibrado".into(),
            name: "Equilibrado".into(),
            description: "Balanço entre nitidez visual (1080p + DLSS Balanced) e segurança em GPUs de 8 GB.".into(),
            builtin: true,
            console: "series-s".into(),
            resolution: "1920x1080".into(),
            frame_rate: "60".into(),
            upscaler: "dlss".into(),
            upscaler_mode: "balanced".into(),
            upscaler_sharpening: "0.2".into(),
            frame_generation: "off".into(),
            frame_generator: "dlss".into(),
            reflex: "on".into(),
            texture_detail: "full".into(),
            display_mode: "borderless".into(),
            perf_overlay: "mini".into(),
            stream_budget: "default".into(),
            card_budget: "".into(),
            nvapi_cvv: "default".into(),
            extra_picture: BTreeMap::new(),
        },
        LaunchProfile {
            id: "qualidade-grafica".into(),
            name: "Qualidade gráfica (Series X)".into(),
            description: "Usa Series X em 1440p com Upscaler Quality e Frame Generation 2x (recomendado para 12 GB+ VRAM).".into(),
            builtin: true,
            console: "series-x".into(),
            resolution: "2560x1440".into(),
            frame_rate: "60".into(),
            upscaler: "dlss".into(),
            upscaler_mode: "quality".into(),
            upscaler_sharpening: "0.2".into(),
            frame_generation: "2x".into(),
            frame_generator: "dlss".into(),
            reflex: "on".into(),
            texture_detail: "full".into(),
            display_mode: "borderless".into(),
            perf_overlay: "off".into(),
            stream_budget: "default".into(),
            card_budget: "".into(),
            nvapi_cvv: "default".into(),
            extra_picture: BTreeMap::new(),
        },
        LaunchProfile {
            id: "series-x-padrao".into(),
            name: "Series X Padrão".into(),
            description: "Perfil padrão de Xbox Series X em tela cheia sem bordas, 1080p/1440p e qualidade equilibrada.".into(),
            builtin: true,
            console: "series-x".into(),
            resolution: "1920x1080".into(),
            frame_rate: "60".into(),
            upscaler: "dlss".into(),
            upscaler_mode: "quality".into(),
            upscaler_sharpening: "0.2".into(),
            frame_generation: "off".into(),
            frame_generator: "dlss".into(),
            reflex: "on".into(),
            texture_detail: "full".into(),
            display_mode: "borderless".into(),
            perf_overlay: "0".into(),
            stream_budget: "default".into(),
            card_budget: "".into(),
            nvapi_cvv: "default".into(),
            extra_picture: BTreeMap::new(),
        },
        LaunchProfile {
            id: "series-x-desempenho".into(),
            name: "Desempenho máximo (Series X)".into(),
            description: "Fidelidade de Xbox Series X com Upscaler Balanced + Frame Generation 2x para alto FPS em 1080p/1440p.".into(),
            builtin: true,
            console: "series-x".into(),
            resolution: "1920x1080".into(),
            frame_rate: "60".into(),
            upscaler: "dlss".into(),
            upscaler_mode: "balanced".into(),
            upscaler_sharpening: "0.3".into(),
            frame_generation: "2x".into(),
            frame_generator: "dlss".into(),
            reflex: "boost".into(),
            texture_detail: "full".into(),
            display_mode: "borderless".into(),
            perf_overlay: "mini".into(),
            stream_budget: "default".into(),
            card_budget: "".into(),
            nvapi_cvv: "default".into(),
            extra_picture: BTreeMap::new(),
        },
        LaunchProfile {
            id: "series-x-estabilidade".into(),
            name: "Estabilidade (Series X)".into(),
            description: "Perfil conservador para Xbox Series X (1080p, 30 FPS ou FG Off) priorizando frametime constante.".into(),
            builtin: true,
            console: "series-x".into(),
            resolution: "1920x1080".into(),
            frame_rate: "30".into(),
            upscaler: "dlss".into(),
            upscaler_mode: "balanced".into(),
            upscaler_sharpening: "0.2".into(),
            frame_generation: "off".into(),
            frame_generator: "dlss".into(),
            reflex: "on".into(),
            texture_detail: "1 level down".into(),
            display_mode: "borderless".into(),
            perf_overlay: "mini".into(),
            stream_budget: "3072".into(),
            card_budget: "".into(),
            nvapi_cvv: "default".into(),
            extra_picture: BTreeMap::new(),
        },
        LaunchProfile {
            id: "qualidade-series-s".into(),
            name: "Qualidade gráfica (Series S)".into(),
            description: "Nitidez alta para Series S em 1080p com Upscaler Quality, texturas completas e Reflex.".into(),
            builtin: true,
            console: "series-s".into(),
            resolution: "1920x1080".into(),
            frame_rate: "60".into(),
            upscaler: "dlss".into(),
            upscaler_mode: "quality".into(),
            upscaler_sharpening: "0.3".into(),
            frame_generation: "off".into(),
            frame_generator: "dlss".into(),
            reflex: "on".into(),
            texture_detail: "full".into(),
            display_mode: "borderless".into(),
            perf_overlay: "0".into(),
            stream_budget: "default".into(),
            card_budget: "".into(),
            nvapi_cvv: "default".into(),
            extra_picture: BTreeMap::new(),
        },
        LaunchProfile {
            id: "series-s-padrao".into(),
            name: "Series S Padrão".into(),
            description: "Perfil padrão recomendado: console Series S, tela cheia sem bordas, DLSS Balanced e Reflex ativo em qualquer resolução.".into(),
            builtin: true,
            console: "series-s".into(),
            resolution: "default".into(),
            frame_rate: "60".into(),
            upscaler: "dlss".into(),
            upscaler_mode: "balanced".into(),
            upscaler_sharpening: "0.2".into(),
            frame_generation: "off".into(),
            frame_generator: "dlss".into(),
            reflex: "on".into(),
            texture_detail: "full".into(),
            display_mode: "borderless".into(),
            perf_overlay: "0".into(),
            stream_budget: "default".into(),
            card_budget: "".into(),
            nvapi_cvv: "default".into(),
            extra_picture: BTreeMap::new(),
        },
        LaunchProfile {
            id: "estabilidade".into(),
            name: "Estabilidade".into(),
            description: "Sugestão inicial conservadora para sessões longas em 8 GB VRAM: Series S, 720p, 30 FPS, DLSS, sem Frame Gen, Reflex e memória conservadora.".into(),
            builtin: true,
            console: "series-s".into(),
            resolution: "1280x720".into(),
            frame_rate: "30".into(),
            upscaler: "dlss".into(),
            upscaler_mode: "balanced".into(),
            upscaler_sharpening: "default".into(),
            frame_generation: "off".into(),
            frame_generator: "dlss".into(),
            reflex: "on".into(),
            texture_detail: "1 level down".into(),
            display_mode: "borderless".into(),
            perf_overlay: "mini".into(),
            stream_budget: "2500".into(),
            card_budget: "".into(),
            nvapi_cvv: "default".into(),
            extra_picture: BTreeMap::new(),
        },
        LaunchProfile {
            id: "personalizado".into(),
            name: "Personalizado".into(),
            description: "Perfil livre editável pelo usuário sem sobrescrever as predefinições originais.".into(),
            builtin: true,
            console: "series-s".into(),
            resolution: "1280x720".into(),
            frame_rate: "60".into(),
            upscaler: "dlss".into(),
            upscaler_mode: "balanced".into(),
            upscaler_sharpening: "default".into(),
            frame_generation: "off".into(),
            frame_generator: "dlss".into(),
            reflex: "on".into(),
            texture_detail: "default".into(),
            display_mode: "borderless".into(),
            perf_overlay: "0".into(),
            stream_budget: "default".into(),
            card_budget: "".into(),
            nvapi_cvv: "default".into(),
            extra_picture: BTreeMap::new(),
        },
    ]
}

fn sanitize_builtin_profiles_list(list: &mut Vec<LaunchProfile>) -> bool {
    let mut migrated = false;
    for p in list.iter_mut() {
        if !p.builtin {
            continue;
        }
        if p.id.ends_with("-sala") {
            p.id = "series-s-padrao".to_string();
            p.name = "Series S Padrão".to_string();
            p.description = "Perfil padrão recomendado: console Series S, tela cheia sem bordas, DLSS Balanced e Reflex ativo em qualquer resolução.".to_string();
            migrated = true;
        }
        if p.id == "qualidade-grafica" && p.name == "Qualidade gráfica" {
            p.name = "Qualidade gráfica (Series X)".to_string();
            migrated = true;
        }
        if matches!(p.card_budget.trim(), "6144" | "7168") {
            p.card_budget.clear();
            migrated = true;
        }
        if p.id == "desempenho-maximo" && p.stream_budget.trim() == "2000" {
            p.resolution = "1664x936".to_string();
            p.upscaler_mode = "balanced".to_string();
            p.stream_budget = "default".to_string();
            p.description = "Melhor equilíbrio entre FPS estável (~19–23+ FPS) e nitidez em 936p com Series S, Upscaler Balanced e texturas 1 level down.".to_string();
            migrated = true;
        }
        if p.id == "equilibrado" && p.stream_budget.trim() == "2500" {
            p.stream_budget = "default".to_string();
            migrated = true;
        }
        if p.id == "qualidade-series-s" && p.stream_budget.trim() == "2560" {
            p.stream_budget = "default".to_string();
            migrated = true;
        }
        if p.id == "estabilidade" && p.stream_budget.trim() == "2000" {
            p.stream_budget = "2500".to_string();
            migrated = true;
        }
    }
    for def_p in builtin_profiles() {
        if !list.iter().any(|p| p.id == def_p.id) {
            list.push(def_p);
            migrated = true;
        }
    }
    migrated
}

pub fn load_profiles() -> Vec<LaunchProfile> {
    let path = profiles_file_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut list) = serde_json::from_str::<Vec<LaunchProfile>>(&raw) {
            if !list.is_empty() {
                if sanitize_builtin_profiles_list(&mut list) {
                    let _ = save_profiles(&list);
                }
                return list;
            }
        }
    }
    let defaults = builtin_profiles();
    let _ = save_profiles(&defaults);
    defaults
}

pub fn save_profiles(profiles: &[LaunchProfile]) -> AppResult<()> {
    let json = serde_json::to_string_pretty(profiles)?;
    atomic_write_str(&profiles_file_path(), &json)
}

pub fn apply_profile_to_larp_files(
    profile: &LaunchProfile,
    larp_dir: &Path,
    effective_data_dir: &Path,
    title_id: &str,
) -> AppResult<()> {
    let title_data = effective_data_dir.join(title_id);
    fs::create_dir_all(&title_data)?;

    // 1. options.ini (estritamente frame_rate e stream_budget)
    let opt_path = larp_dir.join("options.ini");
    let mut opt_doc = if opt_path.is_file() {
        load_ini(&opt_path)
    } else {
        IniDocument::parse("frame_rate = 60\nstream_budget = default\n")
    };
    let fr = if matches!(profile.frame_rate.as_str(), "30" | "40" | "60") {
        profile.frame_rate.as_str()
    } else {
        "60"
    };
    let sb = if profile.stream_budget.trim().is_empty() {
        "default"
    } else {
        profile.stream_budget.trim()
    };
    opt_doc.set("", "frame_rate", fr);
    opt_doc.set("", "stream_budget", sb);
    save_ini(&opt_path, &opt_doc)?;

    // 2. settings.ini
    let set_path = title_data.join("settings.ini");
    let mut set_doc = load_ini(&set_path);
    set_doc.set("picture", "resolution", &profile.resolution);
    set_doc.set("picture", "frame_rate", &profile.frame_rate);
    let cfg = crate::config::load_config();
    let is_amd = crate::config::effective_larp_edition(
        &cfg,
        &crate::hardware::detect_gpu_vendor_fast(),
    ) == "amd";
    let upscaler = if is_amd && profile.upscaler.eq_ignore_ascii_case("dlss") {
        "fsr"
    } else {
        profile.upscaler.as_str()
    };
    let frame_generator = if is_amd && profile.frame_generator.eq_ignore_ascii_case("dlss") {
        "fsr"
    } else {
        profile.frame_generator.as_str()
    };
    set_doc.set("picture", "upscaler", upscaler);
    set_doc.set("picture", "upscaler_mode", &profile.upscaler_mode);
    set_doc.set("picture", "upscaler_sharpening", &profile.upscaler_sharpening);
    set_doc.set("picture", "frame_generation", &profile.frame_generation);
    set_doc.set("picture", "frame_generator", frame_generator);
    set_doc.set("picture", "reflex", &profile.reflex);
    set_doc.set("picture", "texture_detail", &profile.texture_detail);
    set_doc.set("picture", "nvapi_cvv", &profile.nvapi_cvv);
    for (k, v) in &profile.extra_picture {
        set_doc.set("picture", k, v);
    }
    save_ini(&set_path, &set_doc)?;

    // 3. menu_style.ini
    let ms_path = title_data.join("menu_style.ini");
    let mut ms_doc = load_ini(&ms_path);
    ms_doc.set("", "console", &profile.console);
    ms_doc.set("", "display_mode", &profile.display_mode);
    let overlay_val = match profile.perf_overlay.as_str() {
        "off" | "0" | "" => "0",
        "small" | "mini" => "mini",
        _ => "1",
    };
    ms_doc.set("", "perf_overlay", overlay_val);
    if sb == "default" {
        ms_doc.remove_key("", "stream_budget");
    } else {
        ms_doc.set("", "stream_budget", sb);
    }
    if profile.card_budget.trim().is_empty() {
        ms_doc.remove_key("", "card_budget");
    } else {
        ms_doc.set("", "card_budget", profile.card_budget.trim());
    }
    save_ini(&ms_path, &ms_doc)?;

    Ok(())
}

pub fn export_profile_json(profile: &LaunchProfile, dest_path: &str) -> AppResult<()> {
    let json = serde_json::to_string_pretty(profile)?;
    atomic_write_str(Path::new(dest_path.trim()), &json)
}

pub fn import_profile_json(src_path: &str) -> AppResult<LaunchProfile> {
    let raw = fs::read_to_string(src_path.trim())?;
    let mut p: LaunchProfile = serde_json::from_str(&raw)?;
    if p.name.trim().is_empty() {
        return Err(AppError::Validation("Perfil importado sem nome.".into()));
    }
    p.builtin = false;
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_presets_include_stability_and_series_s_default() {
        let list = builtin_profiles();
        assert_eq!(list.len(), 10);
        let stab = list.iter().find(|p| p.id == "estabilidade").unwrap();
        assert_eq!(stab.console, "series-s");
        assert_eq!(stab.resolution, "1280x720");
        assert_eq!(stab.frame_rate, "30");
        assert_eq!(stab.upscaler, "dlss");
        assert_eq!(stab.frame_generation, "off");
        assert_eq!(stab.reflex, "on");
        let perf = list.iter().find(|p| p.id == "desempenho-maximo").unwrap();
        assert_eq!(perf.resolution, "1664x936");
        assert_eq!(perf.stream_budget, "default");
        assert_eq!(perf.card_budget, "");
    }

    #[test]
    fn sanitize_builtin_profiles_cleans_stale_card_and_stream_budget() {
        let mut stale = builtin_profiles();
        if let Some(p) = stale.iter_mut().find(|p| p.id == "qualidade-series-s") {
            p.card_budget = "6144".into();
            p.stream_budget = "2560".into();
        }
        if let Some(p) = stale.iter_mut().find(|p| p.id == "desempenho-maximo") {
            p.stream_budget = "2000".into();
            p.resolution = "1280x720".into();
        }
        assert!(sanitize_builtin_profiles_list(&mut stale));
        let q = stale.iter().find(|p| p.id == "qualidade-series-s").unwrap();
        assert_eq!(q.card_budget, "");
        assert_eq!(q.stream_budget, "default");
        let d = stale.iter().find(|p| p.id == "desempenho-maximo").unwrap();
        assert_eq!(d.resolution, "1664x936");
        assert_eq!(d.stream_budget, "default");
    }
}
