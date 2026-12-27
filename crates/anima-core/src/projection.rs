//! Markdown projection of the vault (read-only on the originals).
//!
//! The projection writes ONLY into a dedicated folder (`<root>/Faits`, `<root>/Sujets`,
//! `Projection — MOC.md`): never into the vault's human notes. The original stays intact (R1).

use crate::facts::{Facts, Statut};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::Path;

/// Slug without accents (first words, lowercase, hyphens).
pub fn slug(texte: &str, max_mots: usize) -> String {
    let mut out = String::new();
    let mut mots = 0usize;
    for c in texte.chars() {
        let l = match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' | 'õ' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' | 'Ç' => 'c',
            'ÿ' | 'ý' => 'y',
            'œ' => 'o',
            _ => c,
        };
        if l.is_alphanumeric() {
            out.push(l.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
            mots += 1;
            if mots >= max_mots {
                break;
            }
        }
    }
    let s = out.trim_matches('-').to_string();
    if s.is_empty() {
        "fait".to_string()
    } else {
        s
    }
}

fn yaml_val(v: &str) -> String {
    if v.is_empty() {
        return String::new();
    }
    if v.contains(':')
        || v.starts_with(['[', '{', '"', '\'', '-', '?', '#', '&', '*', '!', '|', '>'])
    {
        format!("\"{}\"", v.replace('"', "\\\""))
    } else {
        v.to_string()
    }
}

pub fn md_fait(f: &crate::facts::Fact) -> String {
    let mut s = String::new();
    s.push_str("---\n");
    s.push_str("type: fait\n");
    s.push_str(&format!(
        "title: {}\n",
        yaml_val(&f.texte.chars().take(70).collect::<String>())
    ));
    s.push_str(&format!("id: {}\n", f.id));
    s.push_str(&format!("sujet: \"[[{}]]\"\n", f.sujet));
    s.push_str(&format!("status: {}\n", f.statut.as_str()));
    s.push_str(&format!("preuve: {}\n", f.preuve.as_str()));
    s.push_str(&format!("genre: {}\n", f.r#type.as_str()));
    s.push_str(&format!("valide_du: {}\n", f.valide_du));
    s.push_str(&format!("valide_jusqu_a: {}\n", f.valide_jusqu_a));
    s.push_str(&format!("vu: {}\n", if f.vu { "vrai" } else { "faux" }));
    s.push_str(&format!("source: {}\n", yaml_val(&f.source)));
    s.push_str(&format!("remplace: {}\n", f.remplace));
    s.push_str(&format!("remplace_par: {}\n", f.remplace_par));
    s.push_str(&format!("acteur: {}\n", f.acteur));
    s.push_str(&format!("pour_le_compte_de: {}\n", f.pour_le_compte_de));
    s.push_str(&format!("origines: [{}]\n", f.origines.join(", ")));
    s.push_str(&format!("reserves: [{}]\n", f.reserves.join(" | ")));
    s.push_str(&format!("tags: [{}]\n", f.tags.join(", ")));
    s.push_str(&format!(
        "genere: {}\n",
        if f.acteur == "A-1" { "humain" } else { "agent" }
    ));
    s.push_str("---\n\n");
    s.push_str(&f.texte);
    s.push('\n');
    s
}

/// Markdown of a topic: living facts, history.
pub fn md_sujet(st: &Facts, sujet: &str) -> String {
    let mut s = format!("# {sujet}\n\n");
    if let Some(f) = crate::facts::fiche_sujet(st, sujet) {
        s.push_str(&f);
    }
    s
}

/// Projection MOC: links to the topics.
pub fn md_moc(st: &Facts) -> String {
    let mut sujets: BTreeSet<&str> = BTreeSet::new();
    for f in &st.facts {
        sujets.insert(f.sujet.as_str());
    }
    let mut s = String::from(
        "# Projection ANIMA — MOC\n\nGénéré depuis le journal ; ne pas éditer à la main.\n\n",
    );
    for su in sujets {
        s.push_str(&format!("- [[{su}]] {}\n", sujets_de(st, su)));
    }
    s
}

fn sujets_de(st: &Facts, sujet: &str) -> String {
    let f = st
        .facts
        .iter()
        .filter(|f| f.sujet == sujet && f.statut == Statut::Vive)
        .count();
    format!("— {f} fait(s) vivant(s)")
}

/// Writes the projection: Faits/<id>.md, Sujets/<slug>.md, MOC. Never touches the originals.
pub fn projeter(st: &Facts, racine: &Path) -> Result<usize, String> {
    let faits_dir = racine.join("Faits");
    let sujets_dir = racine.join("Sujets");
    std::fs::create_dir_all(&faits_dir).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&sujets_dir).map_err(|e| e.to_string())?;
    let mut n = 0usize;
    for f in &st.facts {
        let nom = format!("Fait - {} - {}.md", slug(&f.texte, 5), f.id);
        std::fs::write(faits_dir.join(nom), md_fait(f)).map_err(|e| e.to_string())?;
        n += 1;
    }
    let mut sujets: BTreeSet<String> = BTreeSet::new();
    for f in &st.facts {
        sujets.insert(f.sujet.clone());
    }
    for su in &sujets {
        std::fs::write(
            sujets_dir.join(format!("{}.md", slug(su, 4))),
            md_sujet(st, su),
        )
        .map_err(|e| e.to_string())?;
        n += 1;
    }
    std::fs::write(racine.join("Projection — MOC.md"), md_moc(st)).map_err(|e| e.to_string())?;
    n += 1;
    Ok(n)
}

/// SHA-256 fingerprint of a file (to check the original has not moved).
pub fn sha_fichier(p: &Path) -> String {
    let b = std::fs::read(p).unwrap_or_default();
    let mut h = Sha256::new();
    h.update(&b);
    hex(&h.finalize())
}

/// Fingerprint of a folder (sorted paths + contents).
pub fn sha_dossier(dir: &Path) -> String {
    let mut noms: Vec<String> = std::fs::read_dir(dir)
        .map(|it| {
            it.filter_map(|e| e.ok())
                .filter(|e| e.path().is_file())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    noms.sort();
    let mut h = Sha256::new();
    for n in noms {
        h.update(n.as_bytes());
        h.update(std::fs::read(dir.join(&n)).unwrap_or_default());
    }
    hex(&h.finalize())
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::{create, Facts, NewFact};
    use crate::journal::Journal;

    fn tmp(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "anima-proj-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn slug_basic() {
        assert_eq!(
            slug("Le déploiement est fixé au 15 janvier 2027.", 5),
            "le-deploiement-est-fixe-au"
        );
        assert_eq!(slug("!!!", 5), "fait");
        assert_eq!(slug("Anima", 5), "anima");
    }

    #[test]
    fn md_fait_has_frontmatter_fields() {
        let dir = tmp("md");
        let j = Journal::in_home(&dir);
        let n = NewFact {
            sujet: "demo".into(),
            texte: "Le déploiement est fixé au 15 janvier 2027.".into(),
            source: "s:sess-1".into(),
            ..Default::default()
        };
        let (id, _) = create(&j, &n).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let f = st.get(&id).unwrap();
        let md = md_fait(f);
        assert!(md.contains("id: F-"));
        assert!(md.contains("preuve: etabli"));
        assert!(md.contains("genre: fait"));
        assert!(md.contains("sujet: \"[[demo]]\""));
        assert!(md.contains(&f.texte));
    }

    #[test]
    fn projeter_writes_only_in_its_dir_and_is_idempotent() {
        let dir = tmp("proj");
        let j = Journal::in_home(&dir.join("home"));
        let n = NewFact {
            sujet: "demo".into(),
            texte: "Le déploiement est fixé au 15 janvier 2027.".into(),
            source: "s:sess-1".into(),
            ..Default::default()
        };
        let (id1, _) = create(&j, &n).unwrap();
        let n2 = NewFact {
            sujet: "demo".into(),
            texte: "Le déploiement est reporté au 22 janvier 2027.".into(),
            source: "s:sess-2".into(),
            remplace: id1.clone(),
            ..Default::default()
        };
        create(&j, &n2).unwrap();

        // an "original" file next to it, which must not move
        let orig = dir.join("original.md");
        std::fs::write(&orig, "contenu humain intact\n").unwrap();
        let before = sha_fichier(&orig);

        let st = Facts::from_events(&j.read_all().unwrap());
        let racine = dir.join("Projection");
        let n1 = projeter(&st, &racine).unwrap();
        assert!(n1 >= 4);
        assert!(racine.join("Projection — MOC.md").exists());
        assert!(std::fs::read_dir(racine.join("Faits")).unwrap().count() == 2);
        assert!(std::fs::read_dir(racine.join("Sujets")).unwrap().count() == 1);
        let h1 = sha_dossier(&racine);
        let n2 = projeter(&st, &racine).unwrap();
        assert_eq!(n1, n2);
        assert_eq!(h1, sha_dossier(&racine)); // idempotent
        assert_eq!(before, sha_fichier(&orig)); // original intact
    }
}
