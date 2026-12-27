//! Sessions (notes `1-Court/Journal/Sessions/S-*.md`): read-only.
//! A session = `id`, `date`, `sujets[]`, `status` (brut, consolidated…).

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub date: String,
    pub status: String,
    pub sujets: Vec<String>,
    pub fichier: String,
}

fn nettoie(v: &str) -> String {
    v.trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim()
        .to_string()
}

pub fn charger_sessions(dir: &Path) -> Vec<Session> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("md") {
            continue;
        }
        let Some(nom) = p.file_name().and_then(|x| x.to_str()) else {
            continue;
        };
        if !nom.starts_with("S-") {
            continue;
        }
        let Ok(txt) = std::fs::read_to_string(&p) else {
            continue;
        };
        let fm = crate::sujets::lire_frontmatter(&txt);
        let get = |k: &str| {
            fm.iter()
                .find(|(a, _)| a == k)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        let sujets_brut = get("sujets");
        let sujets: Vec<String> = sujets_brut
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split(',')
            .map(|s| nettoie(s))
            .filter(|s| !s.is_empty())
            .collect();
        let id = {
            let g = get("id");
            if g.is_empty() {
                nom.trim_end_matches(".md").to_string()
            } else {
                g
            }
        };
        out.push(Session {
            id,
            date: get("date"),
            status: get("status"),
            sujets,
            fichier: p.to_string_lossy().to_string(),
        });
    }
    out.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charge_une_session() {
        let dir = std::env::temp_dir().join(format!("anima-sessions-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(
            dir.join("S-2026-12-22-ba1930.md"),
            "---\ntype: session\nid: S-20261222-1629\ndate: 2026-12-22\nsujets: [bf3-app, chronolex]\nstatus: brut\n---\n\n## Observations\n",
        )
        .unwrap();
        let s = charger_sessions(&dir);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].id, "S-20261222-1629");
        assert_eq!(
            s[0].sujets,
            vec!["bf3-app".to_string(), "chronolex".to_string()]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
