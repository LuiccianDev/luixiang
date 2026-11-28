//! Local application configuration and storage paths.

pub mod settings;

pub use settings::{AppLang, Settings};

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;

const MIGRATED_FILES: [&str; 5] = ["settings.txt", "water.txt", "todo.txt", "shelf.txt", "ai.key"];

/// Returns the local data directory (`%LOCALAPPDATA%\Luixiang`).
pub fn data_dir() -> Option<PathBuf> {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|base| base.join("Luixiang"))
}

/// Ensures the local data directory exists and migrates legacy `NusaApp` files once if needed.
pub fn ensure_data_dir() -> io::Result<PathBuf> {
    let dir = data_dir().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA is not set")
    })?;
    let is_new = !dir.exists();
    fs::create_dir_all(&dir)?;
    if is_new {
        if let Some(legacy_dir) = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|base| base.join("NusaApp"))
        {
            if legacy_dir.is_dir() {
                for name in MIGRATED_FILES {
                    let src = legacy_dir.join(name);
                    let dst = dir.join(name);
                    if src.is_file() && !dst.exists() {
                        let _ = fs::copy(&src, &dst);
                    }
                }
            }
        }
    }
    Ok(dir)
}
