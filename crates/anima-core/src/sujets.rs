//! Sujets (notes `2-Chantiers/*.md` du vault) : lecture seule du frontmatter.
//! La note humaine reste la vérité du sujet (cible, prochain pas, intention) ; la projection
//! et le wake la lisent sans jamais la modifier.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sujet {
    pub topic: String,
    pub title: String,
    pub status: String,
    pub horizon: String,
    pub domaine: String,
    pub last_touch: String,
    pub prochain_pas: String,
    pub cible: String,
    pub intention: String,
    pub echeance: String,
    pub chaud: String,
    pub fichier: String,
}

fn nettoie(v: &str) -> String {
    let s = v.trim();
    let s = s.trim_matches('"').trim_matches('\'');
    s.trim().to_string()
}

/// Frontmatter YAML minimal : `clé: valeur` entre la première paire de `---`.
pub fn lire_frontmatter(txt: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut lignes = txt.lines();
    match lignes.next() {
        Some(l) if l.trim() == "---" => {}
        _ => return out,
    }
    for l in lignes {
        if l.trim() == "---" {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            let k = k.trim();
            if !k.is_empty() && !k.starts_with('#') {
                out.push((k.to_string(), nettoie(v)));
            }
        }
    }
    out
}

fn champ(fm: &[(String, String)], k: &str) -> String {
    fm.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone()).unwrap_or_default()
}

/// Charge les sujets d'un dossier (`2-Chantiers`) : fichiers .md qui portent un `topic`.
pub fn charger_sujets(dir: &Path) -> Vec<Sujet> {
    let mut out: Vec<Sujet> = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("md") {
            continue;
        }
        let Ok(txt) = std::fs::read_to_string(&p) else { continue };
        let fm = lire_frontmatter(&txt);
        let topic = champ(&fm, "topic");
        if topic.is_empty() {
            continue;
        }
        out.push(Sujet {
            topic,
            title: champ(&fm, "title"),
            status: champ(&fm, "status"),
            horizon: champ(&fm, "horizon"),
            domaine: champ(&fm, "domaine"),
            last_touch: champ(&fm, "last_touch"),
            prochain_pas: champ(&fm, "prochain_pas"),
            cible: champ(&fm, "cible"),
            intention: champ(&fm, "intention"),
            echeance: champ(&fm, "echeance"),
            chaud: champ(&fm, "chaud"),
            fichier: p.to_string_lossy().to_string(),
        });
    }
    out.sort_by(|a, b| a.topic.cmp(&b.topic));
    out
}

pub fn get<'a>(sujets: &'a [Sujet], topic: &str) -> Option<&'a Sujet> {
    sujets.iter().find(|s| s.topic == topic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontmatter_parsed() {
        let txt = "---\ntopic: demo\ntitle: \"Un sujet\"\nstatus: actif\ncible: \"Une cible : précise\"\nprochain_pas: Faire ceci\n---\n\nCorps.\n";
        let fm = lire_frontmatter(txt);
        assert_eq!(champ(&fm, "topic"), "demo");
        assert_eq!(champ(&fm, "title"), "Un sujet");
        assert_eq!(champ(&fm, "cible"), "Une cible : précise");
        assert_eq!(champ(&fm, "prochain_pas"), "Faire ceci");
    }

    #[test]
    fn charger_sujets_reads_dir() {
        let dir = std::env::temp_dir().join(format!("anima-sujets-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("demo.md"), "---\ntopic: demo\ntitle: Démo\nstatus: actif\nlast_touch: 2026-12-22\nprochain_pas: Continuer\ncible: Aller loin\n---\n\nCorps\n").unwrap();
        std::fs::write(dir.join("_MOC.md"), "# Sommaire\n").unwrap();
        let s = charger_sujets(&dir);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].topic, "demo");
        assert_eq!(s[0].cible, "Aller loin");
        assert_eq!(get(&s, "demo").unwrap().prochain_pas, "Continuer");
        assert!(get(&s, "absent").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
