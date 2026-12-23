//! Data folder: `~/.anima/` (or `ANIMA_HOME`).

use std::path::PathBuf;

pub fn anima_home() -> PathBuf {
    if let Ok(h) = std::env::var("ANIMA_HOME") {
        if !h.is_empty() {
            return PathBuf::from(h);
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".anima")
}

/// Creates the data folder if it doesn't exist.
pub fn ensure_home(home: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(home)
}
