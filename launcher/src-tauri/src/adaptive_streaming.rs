use serde::Serialize;

#[derive(Debug, Clone)]
pub struct AdaptiveStreamingInput {
    pub gpu_vram_mb: u64,
    pub total_ram_mb: u64,
    pub wddm_budget_mb: u64,
    pub wddm_used_mb: u64,
    pub background_vram_mb: Option<u64>,
    pub monitor_width: i32,
    pub monitor_height: i32,
    pub target_monitor_name: Option<String>,
    pub configured_resolution: String,
    pub nvme_free_gb: f64,
    pub nvme_cache_limit_gb: u32,
    pub memory_profile: String,
    pub pager_refusals_last_run: u64,
    pub last_stream_budget_mb: Option<u64>,
    pub experimental_wait_spin_us: u32,
    pub sustained_vram_pressure: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdaptiveStreamingPlan {
    pub recommended_stream_budget_mb: u32,
    pub recommended_kept_mips_mb: u32,
    pub recommended_dstorage_cache_gb: u32,
    pub recommended_wait_spin_us: Option<u32>,
    pub nvme_free_gb: f64,
    pub nvme_safe_cap_gb: u32,
    pub wddm_budget_mb: u64,
    pub wddm_used_mb: u64,
    pub background_vram_mb: Option<u64>,
    pub resolution_exceeds_monitor: bool,
    pub monitor_resolution: String,
    pub configured_resolution: String,
    pub suggested_clamp_resolution: Option<String>,
    #[serde(default)]
    pub pixel_overshoot_pct: Option<f64>,
    #[serde(default)]
    pub pixel_reduction_pct: Option<f64>,
    #[serde(default)]
    pub target_monitor_label: Option<String>,
    pub pager_saturated_last_run: bool,
    pub constrained_by_last_session: bool,
    pub reasons: Vec<String>,
    pub warnings: Vec<String>,
}

const SUPPORTED_RESOLUTIONS: &[(u32, u32, &str)] = &[
    (3840, 2160, "3840x2160"),
    (3440, 1440, "3440x1440"),
    (2560, 1440, "2560x1440"),
    (1920, 1080, "1920x1080"),
    (1664, 936, "1664x936"),
    (1280, 720, "1280x720"),
];

pub fn parse_resolution_pair(raw: &str) -> Option<(u32, u32)> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() || trimmed == "default" {
        return None;
    }
    let (w_s, h_s) = trimmed.split_once('x')?;
    let w = w_s.trim().parse::<u32>().ok()?;
    let h = h_s.trim().parse::<u32>().ok()?;
    if w >= 640 && h >= 360 {
        Some((w, h))
    } else {
        None
    }
}

pub fn pick_best_resolution_within(max_w: u32, max_h: u32) -> String {
    for &(w, h, label) in SUPPORTED_RESOLUTIONS {
        if w <= max_w && h <= max_h {
            return label.to_string();
        }
    }
    "1280x720".to_string()
}

pub fn compute_adaptive_streaming_plan(input: &AdaptiveStreamingInput) -> AdaptiveStreamingPlan {
    let mut reasons = Vec::new();
    let mut warnings = Vec::new();
    let profile = input.memory_profile.trim().to_ascii_lowercase();
    let monitor_w = input.monitor_width.max(0) as u32;
    let monitor_h = input.monitor_height.max(0) as u32;
    let monitor_resolution = if monitor_w > 0 && monitor_h > 0 {
        format!("{monitor_w}x{monitor_h}")
    } else {
        "desconhecida".to_string()
    };

    let (resolution_exceeds_monitor, suggested_clamp_resolution, pixel_overshoot_pct, pixel_reduction_pct) =
        if let Some((cfg_w, cfg_h)) = parse_resolution_pair(&input.configured_resolution) {
            if monitor_w >= 1280 && monitor_h >= 720 && (cfg_w > monitor_w || cfg_h > monitor_h) {
                let clamped = pick_best_resolution_within(monitor_w, monitor_h);
                let cfg_px = (cfg_w as f64) * (cfg_h as f64);
                let mon_px = (monitor_w as f64) * (monitor_h as f64);
                let overshoot = (((cfg_px - mon_px) / mon_px) * 10000.0).round() / 100.0;
                let reduction = (((cfg_px - mon_px) / cfg_px) * 10000.0).round() / 100.0;
                reasons.push(format!(
                    "Swap chain configurada ({cfg_w}x{cfg_h}) possui +{overshoot:.2}% mais pixels que o monitor-alvo ({monitor_w}x{monitor_h}). Reduzir para {clamped} economiza {reduction:.2}% dos pixels — mantenha apenas se usar espelhamento, display secundário maior ou supersampling/DSR intencional."
                ));
                (true, Some(clamped), Some(overshoot), Some(reduction))
            } else {
                (false, None, None, None)
            }
        } else {
            (false, None, None, None)
        };

    let effective_wddm = if input.wddm_budget_mb > 0 {
        input.wddm_budget_mb
    } else if input.gpu_vram_mb > 0 {
        input.gpu_vram_mb.saturating_sub(700)
    } else {
        7000
    };

    let is_8gb_or_less = input.gpu_vram_mb > 0 && input.gpu_vram_mb <= 8_500;
    let last_budget = input.last_stream_budget_mb.unwrap_or(0);
    let pager_saturated_last_run = input.pager_refusals_last_run >= 50_000
        || (input.pager_refusals_last_run >= 5_000 && last_budget < 2800);

    let constrained_by_last_session = is_8gb_or_less && profile != "original" && input.sustained_vram_pressure;
    let (recommended_stream_budget_mb, recommended_kept_mips_mb) = if !is_8gb_or_less
        || profile == "original"
    {
        if is_8gb_or_less {
            (0, 128)
        } else {
            reasons.push(
                "GPU com >= 10 GB VRAM: mantém stream_budget nativo do título sem redução.".to_string(),
            );
            (0, 512)
        }
    } else if constrained_by_last_session {
        warnings.push("A última sessão registrou amostras consecutivas abaixo de 20 FPS sob pressão de memória de vídeo. Com orçamento automático, o modo adaptativo usa o limite nativo do motor e restringe o cache de mips inativos a 128 MiB.".into());
        (0, 128)
    } else if profile == "texture_integrity" {
        reasons.push(
            "Perfil Integridade de Texturas em 8 GB: stream_budget=3200 MB + LARP_KEPT_MIPS_MB=256 evita as ~2376 MB automáticas que causam recusas de textura pós-prólogo.".to_string(),
        );
        (3200, 256)
    } else if effective_wddm < 6400 {
        warnings.push(format!(
            "Orçamento WDDM comprimido ({effective_wddm} MB): feche apps pesados em 2º plano (ex.: Broadcast/Wallpaper/Navegador) antes de jogar."
        ));
        reasons.push(
            "Orçamento WDDM apertado em 8 GB: stream_budget=2700 MB equilibra carregamento de mundo aberto com proteção anti-spill.".to_string(),
        );
        (2700, 128)
    } else {
        reasons.push(
            "Perfil adaptativo em GPU 8 GB com WDDM saudável (>= 6400 MB): stream_budget=3000 MB (faixa oficial v1.3.0: 2500–3500 MB) requer verificação de recusas do pager e VRAM durante a sessão.".to_string(),
        );
        (3000, 128)
    };

    if pager_saturated_last_run {
        warnings.push(format!(
            "Última sessão registrou {} recusa(s) no streaming pager: verifique o orçamento efetivo e a margem de VRAM antes de elevá-lo.",
            input.pager_refusals_last_run
        ));
    }

    // Guarda NVMe: sempre preservar pelo menos 100 GB livres no volume ativo.
    let safe_nvme_headroom = (input.nvme_free_gb - 100.0).max(0.0);
    let requested_cap = input.nvme_cache_limit_gb.clamp(10, 100);
    let nvme_safe_cap_gb = (requested_cap as f64).min(safe_nvme_headroom).floor() as u32;

    let requested_store_gb = if profile == "original" {
        4
    } else if input.total_ram_mb >= 40_000
        && matches!(profile.as_str(), "high_capacity" | "texture_integrity" | "adaptive_x3d")
    {
        16
    } else if input.total_ram_mb >= 24_000 {
        8
    } else {
        4
    };
    let recommended_dstorage_cache_gb = nvme_safe_cap_gb.min(requested_store_gb);
    if recommended_dstorage_cache_gb < requested_store_gb {
        warnings.push(format!("Cache persistente do DirectStorage limitado a {recommended_dstorage_cache_gb} GiB pela margem disponível no volume de cache."));
    }

    let recommended_wait_spin_us = if input.experimental_wait_spin_us > 0 && profile != "original" {
        let clamped_spin = input.experimental_wait_spin_us.min(200);
        reasons.push(format!(
            "LARP_WAIT_SPIN_US={clamped_spin} ativado manualmente (opt-in experimental; requer benchmark A/B controlado no host antes de considerar validado)."
        ));
        Some(clamped_spin)
    } else {
        None
    };

    AdaptiveStreamingPlan {
        recommended_stream_budget_mb,
        recommended_kept_mips_mb,
        recommended_dstorage_cache_gb,
        recommended_wait_spin_us,
        nvme_free_gb: (input.nvme_free_gb * 10.0).round() / 10.0,
        nvme_safe_cap_gb,
        wddm_budget_mb: effective_wddm,
        wddm_used_mb: input.wddm_used_mb,
        background_vram_mb: input.background_vram_mb,
        resolution_exceeds_monitor,
        monitor_resolution,
        configured_resolution: if input.configured_resolution.trim().is_empty() {
            "default".to_string()
        } else {
            input.configured_resolution.clone()
        },
        suggested_clamp_resolution,
        pixel_overshoot_pct,
        pixel_reduction_pct,
        target_monitor_label: input.target_monitor_name.clone(),
        pager_saturated_last_run,
        constrained_by_last_session,
        reasons,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_8gb_input() -> AdaptiveStreamingInput {
        AdaptiveStreamingInput {
            gpu_vram_mb: 7896,
            total_ram_mb: 49076,
            wddm_budget_mb: 7128,
            wddm_used_mb: 6100,
            background_vram_mb: Some(900),
            monitor_width: 1920,
            monitor_height: 1080,
            target_monitor_name: Some("Primary (1920x1080)".to_string()),
            configured_resolution: "1920x1080".to_string(),
            nvme_free_gb: 187.0,
            nvme_cache_limit_gb: 25,
            memory_profile: "balanced".to_string(),
            pager_refusals_last_run: 21_871_167,
            last_stream_budget_mb: Some(2376),
            experimental_wait_spin_us: 0,
            sustained_vram_pressure: false,
        }
    }

    #[test]
    fn pager_saturation_on_8gb_recommends_3000mb_instead_of_2376mb() {
        let plan = compute_adaptive_streaming_plan(&base_8gb_input());
        assert_eq!(plan.recommended_stream_budget_mb, 3000);
        assert_eq!(plan.recommended_kept_mips_mb, 128);
        assert!(plan.pager_saturated_last_run);
        assert!(!plan.resolution_exceeds_monitor);
        assert_eq!(plan.recommended_wait_spin_us, None);

        // Residual minor refusals at 3200 MB must NOT trigger permanent red saturation
        let mut mild = base_8gb_input();
        mild.pager_refusals_last_run = 2_200;
        mild.last_stream_budget_mb = Some(3200);
        let mild_plan = compute_adaptive_streaming_plan(&mild);
        assert!(!mild_plan.pager_saturated_last_run);
    }

    #[test]
    fn pressure_overrides_texture_profile_without_changing_resolution() {
        let mut input = base_8gb_input();
        input.memory_profile = "texture_integrity".into();
        input.sustained_vram_pressure = true;
        let plan = compute_adaptive_streaming_plan(&input);
        assert!(plan.constrained_by_last_session);
        assert_eq!(plan.recommended_stream_budget_mb, 0);
        assert_eq!(plan.recommended_kept_mips_mb, 128);
        assert!(plan.suggested_clamp_resolution.is_none());
    }

    #[test]
    fn detects_1440p_overshoot_on_1080p_monitor() {
        let mut inp = base_8gb_input();
        inp.configured_resolution = "2560x1440".to_string();
        let plan = compute_adaptive_streaming_plan(&inp);
        assert!(plan.resolution_exceeds_monitor);
        assert_eq!(plan.suggested_clamp_resolution.as_deref(), Some("1920x1080"));
        assert_eq!(plan.pixel_overshoot_pct, Some(77.78));
        assert_eq!(plan.pixel_reduction_pct, Some(43.75));
    }

    #[test]
    fn enforces_100gb_free_space_guard_on_nvme() {
        let mut inp = base_8gb_input();
        inp.nvme_free_gb = 108.0;
        inp.nvme_cache_limit_gb = 50;
        inp.memory_profile = "high_capacity".to_string();
        let plan = compute_adaptive_streaming_plan(&inp);
        assert!(plan.nvme_safe_cap_gb <= 8);
        assert_eq!(plan.recommended_dstorage_cache_gb, 8);

        inp.nvme_free_gb = 99.0;
        let tight = compute_adaptive_streaming_plan(&inp);
        assert_eq!(tight.nvme_safe_cap_gb, 0);
        assert_eq!(tight.recommended_dstorage_cache_gb, 0);
        assert!(!tight.warnings.is_empty());
    }

    #[test]
    fn texture_integrity_and_x3d_profiles_differ_from_balanced() {
        let mut inp = base_8gb_input();
        inp.memory_profile = "texture_integrity".to_string();
        let tex = compute_adaptive_streaming_plan(&inp);
        assert_eq!(tex.recommended_stream_budget_mb, 3200);
        assert_eq!(tex.recommended_kept_mips_mb, 256);
        assert_eq!(tex.recommended_dstorage_cache_gb, 16);

        inp.memory_profile = "adaptive_x3d".to_string();
        let x3d = compute_adaptive_streaming_plan(&inp);
        assert_eq!(x3d.recommended_wait_spin_us, None);
        assert_eq!(x3d.recommended_dstorage_cache_gb, 16);

        inp.experimental_wait_spin_us = 50;
        let x3d_optin = compute_adaptive_streaming_plan(&inp);
        assert_eq!(x3d_optin.recommended_wait_spin_us, Some(50));
    }

    #[test]
    fn high_vram_16gb_leaves_stream_budget_untouched() {
        let mut inp = base_8gb_input();
        inp.gpu_vram_mb = 16384;
        inp.wddm_budget_mb = 15200;
        let plan = compute_adaptive_streaming_plan(&inp);
        assert_eq!(plan.recommended_stream_budget_mb, 0);
        assert_eq!(plan.recommended_kept_mips_mb, 512);
    }
}
