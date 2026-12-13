//! Reading and writing Mooring's own JSON files without losing data.

use serde::de::DeserializeOwned;
use serde::Serialize;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// What was found on disk.
pub enum Loaded<T> {
    /// There's no file yet.
    Missing,
    Read(T),
    /// The file exists but couldn't be used. It was moved aside to this path, or
    /// is still in place (`None`) if even that failed.
    Damaged(Option<PathBuf>),
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Loaded<T> {
    let reason = match std::fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str(&text) {
            Ok(value) => return Loaded::Read(value),
            Err(e) => e.to_string(),
        },
        Err(e) if e.kind() == ErrorKind::NotFound => return Loaded::Missing,
        Err(e) => e.to_string(),
    };
    log::error!("could not read {}: {reason}", file_name(path));
    let aside = damaged_path(path);
    match std::fs::rename(path, &aside) {
        Ok(()) => Loaded::Damaged(Some(aside)),
        Err(e) => {
            log::error!("could not move {} aside: {e}", file_name(path));
            Loaded::Damaged(None)
        }
    }
}

/// Keeps a copy of a file that's only partly usable.
pub fn copy_aside(path: &Path) {
    if let Err(e) = std::fs::copy(path, damaged_path(path)) {
        log::error!("could not copy {} aside: {e}", file_name(path));
    }
}

/// Writes a new file next to the old one, then swaps it in, so a crash or a
/// full disk never leaves a half-written file.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let write = || -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, path)
    };
    write().map_err(|e| format!("could not save {}: {e}", file_name(path)))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// `layouts.json` -> `layouts.json.damaged-1765650000`
fn damaged_path(path: &Path) -> PathBuf {
    path.with_file_name(format!(
        "{}.damaged-{}",
        file_name(path),
        crate::engine::now_secs()
    ))
}

/// A folder for one test, removed when it ends.
#[cfg(test)]
pub struct TestDir(pub PathBuf);

#[cfg(test)]
impl TestDir {
    pub fn new() -> Self {
        use std::sync::atomic::{AtomicU32, Ordering};
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("mooring-test-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    /// Files set aside as damaged.
    pub fn damaged(&self) -> Vec<PathBuf> {
        std::fs::read_dir(&self.0)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.to_string_lossy().contains(".damaged-"))
            .collect()
    }
}

#[cfg(test)]
impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
