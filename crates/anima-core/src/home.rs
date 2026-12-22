//! Dossier de données : `~/.anima/` (ou `ANIMA_HOME`).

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

/// Crée le dossier de données s'il n'existe pas.
pub fn ensure_home(home: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(home)
}
