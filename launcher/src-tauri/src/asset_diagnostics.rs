//! Read-only inventory of loose DDS resources and RPF archives in the chosen game folder.
use crate::{
    commands::AppState,
    error::{AppError, AppResult},
};
use serde::Serialize;
use std::{collections::BTreeMap, fs::File, io::Read, path::Path};
use walkdir::WalkDir;

#[derive(Default, Serialize)]
pub struct Inventory {
    archives: usize,
    archive_bytes: u64,
    signatures: BTreeMap<String, usize>,
    dds_mip_levels: BTreeMap<u32, usize>,
    dds_formats: BTreeMap<String, usize>,
    unreadable: usize,
    archive_mentions: BTreeMap<String, usize>,
}

fn inspect(root: &Path, log: &str) -> AppResult<Inventory> {
    if !root.is_dir() || !root.is_absolute() {
        return Err(AppError::InvalidPath(root.display().to_string()));
    }
    let mut result = Inventory::default();
    let logged_names: BTreeMap<_, _> = regex::Regex::new(r"(?i)[a-z0-9_.-]+\.rpf")
        .unwrap()
        .find_iter(log)
        .fold(BTreeMap::new(), |mut counts, name| {
            *counts
                .entry(name.as_str().to_ascii_lowercase())
                .or_insert(0usize) += 1;
            counts
        });
    for entry in WalkDir::new(root).follow_links(false) {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => {
                result.unreadable += 1;
                continue;
            }
        };
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        if !ext.eq_ignore_ascii_case("rpf") && !ext.eq_ignore_ascii_case("dds") {
            continue;
        }
        let parsed = (|| -> std::io::Result<()> {
            let mut file = File::open(path)?;
            if ext.eq_ignore_ascii_case("rpf") {
                let mut sig = [0u8; 4];
                file.read_exact(&mut sig)?;
                let size = file.metadata()?.len();
                result.archives += 1;
                result.archive_bytes += size;
                *result.signatures.entry(hex::encode(sig)).or_default() += 1;
                let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                if let Some(n) = logged_names.get(&name) {
                    result.archive_mentions.insert(name, *n);
                }
            } else {
                let mut h = [0u8; 128];
                file.read_exact(&mut h)?;
                let u32_at = |i: usize| u32::from_le_bytes(h[i..i + 4].try_into().unwrap());
                if &h[..4] != b"DDS " || u32_at(4) != 124 || u32_at(76) != 32 {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "DDS header",
                    ));
                }
                let format = if &h[84..88] == b"DX10" {
                    let mut dx10 = [0u8; 20];
                    file.read_exact(&mut dx10)?;
                    format!("DXGI {}", u32::from_le_bytes(dx10[..4].try_into().unwrap()))
                } else if u32_at(80) & 4 != 0 {
                    format!("FourCC {}", hex::encode(&h[84..88]))
                } else {
                    format!("{} bpp", u32_at(88))
                };
                *result.dds_formats.entry(format).or_default() += 1;
                *result.dds_mip_levels.entry(u32_at(28).max(1)).or_default() += 1;
            }
            Ok(())
        })();
        if parsed.is_err() {
            result.unreadable += 1;
        }
    }
    Ok(result)
}

#[tauri::command]
pub async fn inspect_game_assets(state: tauri::State<'_, AppState>) -> AppResult<Inventory> {
    let config = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let mut log = String::new();
        if let Ok(file) = File::open(Path::new(&config.larp_dir).join("logs/play.log")) {
            // Scanning archive names only; a bounded prefix keeps huge debug logs out of memory.
            let mut prefix = vec![];
            file.take(16 * 1024 * 1024).read_to_end(&mut prefix)?;
            log = String::from_utf8_lossy(&prefix).into_owned();
        }
        inspect(Path::new(&config.game_dir), &log)
    })
    .await
    .map_err(|e| AppError::Process(e.to_string()))?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_headers_and_matches_only_reported_names() {
        let dir = std::env::temp_dir().join(format!("nexus-assets-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("textures.rpf"), b"9FPRabcdef").unwrap();
        std::fs::write(dir.join("bad.dds"), b"DD").unwrap();
        let i = inspect(&dir, "textures.rpf TEXTURES.RPF").unwrap();
        assert_eq!(i.archives, 1);
        assert_eq!(i.archive_bytes, 10);
        assert_eq!(i.archive_mentions["textures.rpf"], 2);
        assert_eq!(i.unreadable, 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
