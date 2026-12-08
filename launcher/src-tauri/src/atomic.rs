use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};
use zip::ZipArchive;

use crate::error::{AppError, AppResult};

/// Escreve `bytes` de forma atômica usando arquivo temporário no mesmo diretório,
/// `sync_all()` e substituição segura com retry para bloqueios transitórios no Windows.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> AppResult<()> {
    let parent = path.parent().ok_or_else(|| {
        AppError::InvalidPath(format!("Caminho sem diretório pai: {}", path.display()))
    })?;
    if !parent.as_os_str().is_empty() {
        fs::create_dir_all(parent)?;
    }

    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("config");
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let tmp_path = parent.join(format!(".{file_name}.nexus-tmp.{}.{nonce}", std::process::id()));

    {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }

    // No Windows, rename sobre arquivo existente falha; removemos/substituímos com retry curto.
    let mut last_err = None;
    for attempt in 0..5 {
        if path.exists() {
            let bak = parent.join(format!(".{file_name}.nexus-old.{nonce}"));
            match fs::rename(path, &bak) {
                Ok(_) => {
                    match fs::rename(&tmp_path, path) {
                        Ok(_) => {
                            let _ = fs::remove_file(&bak);
                            return Ok(());
                        }
                        Err(e) => {
                            let _ = fs::rename(&bak, path);
                            last_err = Some(e);
                        }
                    }
                }
                Err(e) => {
                    last_err = Some(e);
                }
            }
        } else {
            match fs::rename(&tmp_path, path) {
                Ok(_) => return Ok(()),
                Err(e) => last_err = Some(e),
            }
        }
        if attempt < 4 {
            std::thread::sleep(Duration::from_millis(40 * (attempt as u64 + 1)));
        }
    }

    let _ = fs::remove_file(&tmp_path);
    Err(AppError::Io(last_err.unwrap_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::Other, "Falha na escrita atômica")
    })))
}

pub fn atomic_write_str(path: &Path, text: &str) -> AppResult<()> {
    atomic_write(path, text.as_bytes())
}

pub fn validate_non_empty_path(raw: &str) -> AppResult<PathBuf> {
    let trimmed = raw.trim().trim_matches('"');
    if trimmed.is_empty() {
        return Err(AppError::InvalidPath("Caminho vazio".into()));
    }
    Ok(PathBuf::from(trimmed))
}

pub fn validate_existing_dir(raw: &str) -> AppResult<PathBuf> {
    let p = validate_non_empty_path(raw)?;
    if !p.is_dir() {
        return Err(AppError::InvalidPath(format!(
            "Diretório não encontrado: {}",
            p.display()
        )));
    }
    Ok(p)
}

pub fn sha256_file(path: &Path) -> AppResult<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Verifica se um arquivo está estável (tamanho e mtime idênticos entre duas amostras)
/// para evitar copiar arquivos ainda sendo gravados.
pub fn check_file_stable(path: &Path) -> AppResult<bool> {
    let m1 = fs::metadata(path)?;
    std::thread::sleep(Duration::from_millis(120));
    let m2 = fs::metadata(path)?;
    Ok(m1.len() == m2.len() && m1.modified().ok() == m2.modified().ok())
}

/// Copia diretório recursivamente validando que arquivos não estão mudando em tempo real.
pub fn copy_dir_recursive(src: &Path, dst: &Path) -> AppResult<usize> {
    if !src.is_dir() {
        return Err(AppError::InvalidPath(format!(
            "Origem não é um diretório: {}",
            src.display()
        )));
    }
    fs::create_dir_all(dst)?;
    let mut count = 0usize;
    for entry in walkdir::WalkDir::new(src).min_depth(1) {
        let entry = entry.map_err(|e| AppError::Io(e.into()))?;
        let rel = entry
            .path()
            .strip_prefix(src)
            .map_err(|e| AppError::Security(e.to_string()))?;
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)?;
        } else if entry.file_type().is_file() {
            if let Some(p) = target.parent() {
                fs::create_dir_all(p)?;
            }
            let _ = check_file_stable(entry.path())?;
            fs::copy(entry.path(), &target)?;
            count += 1;
        }
    }
    Ok(count)
}

/// Cópia rápida segura mesmo com o jogo rodando: não dorme por arquivo, ignora pastas
/// transitórias (`*.new`, `*.tmp`, `*.gone`) e faz retry curto caso algum arquivo esteja
/// sendo salvo no exato milissegundo da leitura.
pub fn copy_dir_snapshot_live<F>(src: &Path, dst: &Path, mut on_progress: F) -> AppResult<usize>
where
    F: FnMut(usize),
{
    if !src.is_dir() {
        return Err(AppError::InvalidPath(format!(
            "Origem não é um diretório: {}",
            src.display()
        )));
    }
    fs::create_dir_all(dst)?;
    let mut count = 0usize;
    for entry in walkdir::WalkDir::new(src).min_depth(1).into_iter().filter_entry(|e| {
        let name = e.file_name().to_string_lossy();
        !(name.ends_with(".new") || name.ends_with(".tmp") || name.ends_with(".gone"))
    }) {
        let entry = entry.map_err(|e| AppError::Io(e.into()))?;
        let rel = entry
            .path()
            .strip_prefix(src)
            .map_err(|e| AppError::Security(e.to_string()))?;
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)?;
        } else if entry.file_type().is_file() {
            if let Some(p) = target.parent() {
                fs::create_dir_all(p)?;
            }
            let mut copied_ok = false;
            let mut last_err = None;
            for attempt in 0..3 {
                match fs::copy(entry.path(), &target) {
                    Ok(_) => {
                        copied_ok = true;
                        break;
                    }
                    Err(e) => {
                        last_err = Some(e);
                        if attempt < 2 {
                            std::thread::sleep(Duration::from_millis(80));
                        }
                    }
                }
            }
            if !copied_ok {
                return Err(AppError::Io(last_err.unwrap_or_else(|| {
                    std::io::Error::new(std::io::ErrorKind::Other, "Falha ao copiar arquivo em uso")
                })));
            }
            count += 1;
            on_progress(count);
        }
    }
    Ok(count)
}

/// Extrai ZIP protegendo estritamente contra Zip-Slip (`..`, caminhos absolutos ou prefixo inválido).
pub fn safe_extract_zip(zip_path: &Path, dest_dir: &Path) -> AppResult<Vec<PathBuf>> {
    fs::create_dir_all(dest_dir)?;
    let dest_canon = fs::canonicalize(dest_dir)?;
    let file = File::open(zip_path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut extracted = Vec::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let Some(rel_path) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            return Err(AppError::Security(format!(
                "Entrada ZIP insegura (Zip-Slip bloqueado): {}",
                entry.name()
            )));
        };

        // Verificação dupla contra componentes pai ou raiz.
        for comp in rel_path.components() {
            if matches!(comp, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
                return Err(AppError::Security(format!(
                    "Componente de caminho proibido no ZIP: {}",
                    entry.name()
                )));
            }
        }

        let out_path = dest_canon.join(&rel_path);
        if !out_path.starts_with(&dest_canon) {
            return Err(AppError::Security(format!(
                "Destino escapa do diretório alvo: {}",
                out_path.display()
            )));
        }

        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out_file = File::create(&out_path)?;
            std::io::copy(&mut entry, &mut out_file)?;
            out_file.sync_all()?;
            extracted.push(out_path);
        }
    }

    Ok(extracted)
}

pub fn dir_size_and_count(dir: &Path) -> (u64, usize) {
    if !dir.is_dir() {
        return (0, 0);
    }
    let mut bytes = 0u64;
    let mut files = 0usize;
    for entry in walkdir::WalkDir::new(dir).into_iter().flatten() {
        if entry.file_type().is_file() {
            if let Ok(m) = entry.metadata() {
                bytes = bytes.saturating_add(m.len());
                files += 1;
            }
        }
    }
    (bytes, files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::write::SimpleFileOptions;

    #[test]
    fn atomic_write_unicode_and_spaces() {
        let base = std::env::temp_dir().join(format!(
            "nexus atomic test ação {}",
            std::process::id()
        ));
        let target = base.join("sub pasta").join("arquivo_teste.ini");
        atomic_write_str(&target, "chave = valor\n").unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "chave = valor\n");
        atomic_write_str(&target, "chave = novo\n").unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "chave = novo\n");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn safe_extract_rejects_zip_slip() {
        let base = std::env::temp_dir().join(format!("nexus-zipslip-{}", std::process::id()));
        fs::create_dir_all(&base).unwrap();
        let zip_path = base.join("evil.zip");
        {
            let f = File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            zw.start_file("../../evil.txt", SimpleFileOptions::default())
                .unwrap();
            zw.write_all(b"boom").unwrap();
            zw.finish().unwrap();
        }
        let dest = base.join("out");
        let res = safe_extract_zip(&zip_path, &dest);
        assert!(res.is_err());
        assert!(!base.join("evil.txt").exists());
        let _ = fs::remove_dir_all(&base);
    }
}
