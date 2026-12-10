use crate::diagnostics::{extract_telemetry, strip_ansi, LogTelemetrySummary};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::SystemTime;

#[derive(PartialEq)]
struct LogKey {
    directory: PathBuf,
    stamps: [Option<(u64, SystemTime)>; 2],
}

static CACHE: Mutex<Option<(LogKey, Arc<LogTelemetrySummary>)>> = Mutex::new(None);
static EMPTY: LazyLock<Arc<LogTelemetrySummary>> =
    LazyLock::new(|| Arc::new(extract_telemetry("", None)));

pub fn preview_telemetry(directory: &Path) -> Arc<LogTelemetrySummary> {
    let paths = [directory.join("play.log"), directory.join("play.log.err")];
    let stamps = paths.each_ref().map(|p| {
        let meta = fs::metadata(p).ok()?;
        Some((meta.len(), meta.modified().ok()?))
    });
    if stamps.iter().all(Option::is_none) {
        return EMPTY.clone();
    }
    let key = LogKey {
        directory: directory.to_owned(),
        stamps,
    };
    let mut cache = CACHE.lock().unwrap();
    if let Some((last_key, summary)) = cache.as_ref() {
        if *last_key == key {
            return summary.clone();
        }
    }
    let mut text = String::new();
    for (path, stamp) in paths.iter().zip(key.stamps) {
        if stamp.is_none() {
            continue;
        }
        let Ok(bytes) = fs::read(path) else {
            return EMPTY.clone();
        };
        text.push_str(&String::from_utf8_lossy(&bytes));
        text.push('\n');
    }
    let parsed = Arc::new(extract_telemetry(&strip_ansi(&text), None));
    *cache = Some((key, parsed.clone()));
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reuse_and_invalidate_on_stderr_change() {
        let root = std::env::temp_dir().join(format!("nexus-preview-test-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("play.log"), "boot").unwrap();
        let cold = preview_telemetry(&root);
        assert!(Arc::ptr_eq(&cold, &preview_telemetry(&root)));
        fs::write(
            root.join("play.log.err"),
            "3.8 fps, 260.1 ms/frame (0 being made); the card about 100% busy",
        )
        .unwrap();
        let newer = preview_telemetry(&root);
        assert_eq!(newer.samples.len(), 1);
        assert!(!Arc::ptr_eq(&cold, &newer));
        fs::remove_dir_all(root).unwrap();
    }
}
