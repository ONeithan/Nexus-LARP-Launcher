use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use crate::atomic::atomic_write_str;
use crate::error::AppResult;

/// Par (chave_antiga_v1_2_3, chave_nova_main) de `crates/larp-game/src/settings.rs`.
pub const RENAMED_UNTESTED_KEYS: &[(&str, &str)] = &[
    ("lod_scale", "object_detail_distance"),
    ("tex_lod_scale_global", "texture_distance_all"),
    ("tex_lod_scale_mat_high", "texture_distance_high_mat"),
    ("tex_lod_scale_mat_med", "texture_distance_medium_mat"),
    ("tex_lod_scale_mat_low", "texture_distance_low_mat"),
    ("tex_lod_scale_buildings", "texture_distance_buildings"),
    ("tex_lod_scale_objects", "texture_distance_objects"),
    ("tex_lod_scale_hd", "texture_distance_hd_models"),
    ("tex_lod_scale_orphan_hd", "texture_distance_lone_hd"),
    ("tex_lod_scale_lod", "texture_distance_distant"),
    ("tex_lod_scale_slod1", "texture_distance_far_1"),
    ("tex_lod_scale_slod2", "texture_distance_far_2"),
    ("tex_lod_scale_slod3", "texture_distance_far_3"),
    ("tex_lod_scale_slod4", "texture_distance_far_4"),
    ("max_tex_upgrades_per_frame", "texture_upgrades_a_frame"),
    ("decoration_resolution_shift", "decoration_texture_shift"),
    ("manual_mip_bias", "texture_level_bias"),
    ("ped_max_texture_quality", "people_texture_limit"),
    ("ped_prop_max_texture_quality", "people_props_texture_limit"),
    ("vehicle_max_texture_quality", "vehicle_texture_limit"),
    ("weapon_max_texture_quality", "weapon_texture_limit"),
];

pub fn canonical_to_legacy_key(canonical: &str) -> Option<&'static str> {
    RENAMED_UNTESTED_KEYS
        .iter()
        .find(|(_, new)| *new == canonical)
        .map(|(old, _)| *old)
}

pub fn legacy_to_canonical_key(legacy: &str) -> Option<&'static str> {
    RENAMED_UNTESTED_KEYS
        .iter()
        .find(|(old, _)| *old == legacy)
        .map(|(_, new)| *new)
}

#[derive(Debug, Clone)]
enum IniLine {
    Raw(String),
    Section {
        raw: String,
        name: String,
    },
    KeyValue {
        section: String,
        key: String,
        value: String,
        inline_comment: Option<String>,
    },
}

/// Documento INI que preserva exatamente comentários, espaços, ordem e chaves desconhecidas.
#[derive(Debug, Clone)]
pub struct IniDocument {
    lines: Vec<IniLine>,
    line_ending: &'static str,
}

impl IniDocument {
    pub fn parse(raw: &str) -> Self {
        let line_ending = if raw.contains("\r\n") { "\r\n" } else { "\n" };
        let mut lines = Vec::new();
        let mut current_section = String::new();

        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
                lines.push(IniLine::Raw(line.to_string()));
                continue;
            }
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                let name = trimmed[1..trimmed.len() - 1].trim().to_string();
                current_section = name.clone();
                lines.push(IniLine::Section {
                    raw: line.to_string(),
                    name,
                });
                continue;
            }
            if let Some((k, rest)) = line.split_once('=') {
                let key = k.trim().to_string();
                let (val_part, inline_comment) = split_inline_comment(rest);
                lines.push(IniLine::KeyValue {
                    section: current_section.clone(),
                    key,
                    value: val_part.trim().to_string(),
                    inline_comment,
                });
            } else {
                lines.push(IniLine::Raw(line.to_string()));
            }
        }

        Self { lines, line_ending }
    }

    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.lines.iter().find_map(|l| match l {
            IniLine::KeyValue {
                section: s,
                key: k,
                value,
                ..
            } if s.eq_ignore_ascii_case(section) && k == key => Some(value.as_str()),
            _ => None,
        })
    }

    /// Obtém valor de `settings.ini` reconhecendo tanto a chave canônica quanto a chave legada.
    pub fn get_setting_compat(&self, section: &str, key: &str) -> Option<&str> {
        if let Some(v) = self.get(section, key) {
            return Some(v);
        }
        if let Some(alt) = canonical_to_legacy_key(key) {
            if let Some(v) = self.get(section, alt) {
                return Some(v);
            }
        }
        if let Some(alt) = legacy_to_canonical_key(key) {
            if let Some(v) = self.get(section, alt) {
                return Some(v);
            }
        }
        None
    }

    pub fn set(&mut self, section: &str, key: &str, new_value: &str) {
        for l in &mut self.lines {
            if let IniLine::KeyValue {
                section: s,
                key: k,
                value,
                ..
            } = l
            {
                if s.eq_ignore_ascii_case(section) && k == key {
                    *value = new_value.to_string();
                    return;
                }
            }
        }

        let new_entry = IniLine::KeyValue {
            section: section.to_string(),
            key: key.to_string(),
            value: new_value.to_string(),
            inline_comment: None,
        };

        if section.is_empty() {
            let insert_at = self
                .lines
                .iter()
                .position(|l| matches!(l, IniLine::Section { .. }))
                .unwrap_or(self.lines.len());
            self.lines.insert(insert_at, new_entry);
            return;
        }

        if let Some(sec_idx) = self
            .lines
            .iter()
            .position(|l| matches!(l, IniLine::Section { name, .. } if name.eq_ignore_ascii_case(section)))
        {
            let next_sec = self.lines[sec_idx + 1..]
                .iter()
                .position(|l| matches!(l, IniLine::Section { .. }))
                .map(|off| sec_idx + 1 + off)
                .unwrap_or(self.lines.len());
            // Inserir antes das linhas em branco finais da seção.
            let mut insert_at = next_sec;
            while insert_at > sec_idx + 1 {
                if matches!(&self.lines[insert_at - 1], IniLine::Raw(r) if r.trim().is_empty()) {
                    insert_at -= 1;
                } else {
                    break;
                }
            }
            self.lines.insert(insert_at, new_entry);
        } else {
            if !self.lines.is_empty() {
                self.lines.push(IniLine::Raw(String::new()));
            }
            self.lines.push(IniLine::Section {
                raw: format!("[{section}]"),
                name: section.to_string(),
            });
            self.lines.push(new_entry);
        }
    }

    /// Define chave respeitando o formato existente no arquivo (legado v1.2.3 vs canônico `larp-main`).
    pub fn set_setting_compat(
        &mut self,
        section: &str,
        key: &str,
        new_value: &str,
        prefer_legacy: bool,
    ) {
        if self.get(section, key).is_some() {
            self.set(section, key, new_value);
            return;
        }
        if let Some(alt) = canonical_to_legacy_key(key) {
            if self.get(section, alt).is_some() {
                self.set(section, alt, new_value);
                return;
            }
        }
        if let Some(alt) = legacy_to_canonical_key(key) {
            if self.get(section, alt).is_some() {
                self.set(section, alt, new_value);
                return;
            }
        }
        let target_key = if prefer_legacy {
            canonical_to_legacy_key(key).unwrap_or(key)
        } else {
            legacy_to_canonical_key(key).unwrap_or(key)
        };
        self.set(section, target_key, new_value);
    }

    pub fn remove_key(&mut self, section: &str, key: &str) {
        self.lines.retain(|l| !matches!(l, IniLine::KeyValue { section: s, key: k, .. } if s.eq_ignore_ascii_case(section) && k == key));
    }

    pub fn to_map(&self) -> BTreeMap<String, BTreeMap<String, String>> {
        let mut out: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        for l in &self.lines {
            if let IniLine::KeyValue {
                section,
                key,
                value,
                ..
            } = l
            {
                out.entry(section.clone())
                    .or_default()
                    .insert(key.clone(), value.clone());
            }
        }
        out
    }

    pub fn serialize(&self) -> String {
        let mut out = Vec::with_capacity(self.lines.len());
        for l in &self.lines {
            match l {
                IniLine::Raw(r) => out.push(r.clone()),
                IniLine::Section { raw, .. } => out.push(raw.clone()),
                IniLine::KeyValue {
                    key,
                    value,
                    inline_comment,
                    ..
                } => {
                    if let Some(comment) = inline_comment {
                        out.push(format!("{key} = {value} {comment}"));
                    } else {
                        out.push(format!("{key} = {value}"));
                    }
                }
            }
        }
        let mut joined = out.join(self.line_ending);
        if !joined.ends_with('\n') {
            joined.push_str(self.line_ending);
        }
        joined
    }
}

fn split_inline_comment(rest: &str) -> (&str, Option<String>) {
    // No LARP, `;` ou `#` iniciam comentário de linha (ex.: controls.example.ini).
    for (idx, ch) in rest.char_indices() {
        if ch == ';' || ch == '#' {
            return (&rest[..idx], Some(rest[idx..].trim_end().to_string()));
        }
    }
    (rest, None)
}

pub fn load_ini(path: &Path) -> IniDocument {
    let raw = fs::read_to_string(path).unwrap_or_default();
    IniDocument::parse(&raw)
}

pub fn save_ini(path: &Path, doc: &IniDocument) -> AppResult<()> {
    atomic_write_str(path, &doc.serialize())
}

pub fn read_flat_ini_map(path: &Path) -> HashMap<String, String> {
    let doc = load_ini(path);
    doc.to_map()
        .into_values()
        .flat_map(|m| m.into_iter())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_comments_and_unknown_keys() {
        let input = "; header comment\n[picture]\n; resolution comment\nresolution = 1280x720\nfuture_unknown_opt = magic\n\n[layer]\npipeline_cache_dir = default\n";
        let mut doc = IniDocument::parse(input);
        doc.set("picture", "resolution", "1920x1080");
        doc.set("picture", "upscaler", "dlss");
        let out = doc.serialize();
        assert!(out.contains("; header comment"));
        assert!(out.contains("; resolution comment"));
        assert!(out.contains("resolution = 1920x1080"));
        assert!(out.contains("future_unknown_opt = magic"));
        assert!(out.contains("upscaler = dlss"));
        assert!(out.contains("[layer]\npipeline_cache_dir = default"));
    }

    #[test]
    fn compat_handles_legacy_and_canonical_keys() {
        let input = "[untested]\nlod_scale = 0.75\nmanual_mip_bias = -1\n";
        let mut doc = IniDocument::parse(input);
        assert_eq!(doc.get_setting_compat("untested", "object_detail_distance"), Some("0.75"));
        doc.set_setting_compat("untested", "object_detail_distance", "0.5", true);
        let out = doc.serialize();
        assert!(out.contains("lod_scale = 0.5"));
        assert!(!out.contains("object_detail_distance"));
    }
}
