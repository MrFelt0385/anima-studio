//! Disposable index: SQLite + FTS5, rebuilt from the journal at any time.
//! No write here touches the journal: `rebuild` redoes everything from the facts.

use crate::facts::Facts;
use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};

pub fn index_path(home: &Path) -> PathBuf {
    home.join("index.sqlite")
}

/// Rebuilds the index (deletes it then recreates it).
pub fn rebuild(home: &Path, facts: &Facts) -> Result<usize, String> {
    let path = index_path(home);
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{}", path.display(), suffix));
    }
    let conn = Connection::open(&path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "CREATE TABLE faits (
            id TEXT PRIMARY KEY, sujet TEXT NOT NULL, texte TEXT NOT NULL,
            statut TEXT, preuve TEXT, type TEXT, valide_du TEXT, valide_jusqu_a TEXT, origines TEXT,
            espace TEXT);
         CREATE VIRTUAL TABLE faits_fts USING fts5(
            id UNINDEXED, sujet, texte, tokenize='unicode61 remove_diacritics 2');",
    )
    .map_err(|e| e.to_string())?;
    let mut n = 0usize;
    for f in &facts.facts {
        conn.execute(
            "INSERT INTO faits (id, sujet, texte, statut, preuve, type, valide_du, valide_jusqu_a, origines, espace)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                f.id, f.sujet, f.texte, f.statut.as_str(), f.preuve.as_str(), f.r#type.as_str(),
                f.valide_du, f.valide_jusqu_a, f.origines.join(","), f.espace
            ],
        )
        .map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO faits_fts (id, sujet, texte) VALUES (?1, ?2, ?3)",
            params![f.id, f.sujet, texte_indexable(&f.texte)],
        )
        .map_err(|e| e.to_string())?;
        n += 1;
    }
    Ok(n)
}

/// 4-grams of characters of a word (a word of fewer than 4 letters has none).
fn ngrammes_mot(w: &str) -> Vec<String> {
    let c: Vec<char> = w.chars().collect();
    if c.len() < 4 {
        return Vec::new();
    }
    (0..=c.len() - 4).map(|i| c[i..i + 4].iter().collect()).collect()
}

/// "combo" indexed text: each word + its 4-grams (language-free stemming:
/// "décision" and "décisions" share dec i/ecis/cisi/isio/sion).
pub fn texte_indexable(texte: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for w in texte
        .split_whitespace()
        .map(|w| w.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase())
        .filter(|w| !w.is_empty())
    {
        out.extend(ngrammes_mot(&w));
        out.push(w);
    }
    out.join(" ")
}

/// FTS5 expression from a free query: words (≥ 2 letters) and their 4-grams, joined by OR.
pub fn requete_fts(q: &str) -> String {
    let mut vus = std::collections::HashSet::new();
    let mut terms: Vec<String> = Vec::new();
    for w in q
        .split_whitespace()
        .map(|w| w.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase())
        .filter(|w| w.chars().count() >= 2)
    {
        for t in std::iter::once(w.clone()).chain(ngrammes_mot(&w)) {
            if vus.insert(t.clone()) {
                terms.push(format!("\"{t}\""));
            }
        }
    }
    terms.join(" OR ")
}

/// Full-text search: (id, sujet, preuve, texte) sorted by BM25 relevance.
/// Only living facts visible to `lecteur` are returned: the shared space, its own private
/// space (`perso:<lecteur>`), or all of them when the reader is a `humain` actor.
pub fn search(home: &Path, q: &str, limit: usize, lecteur: &str) -> Result<Vec<(String, String, String, String)>, String> {
    let path = index_path(home);
    if !path.exists() {
        return Err("index absent — lancer `anima index rebuild`".into());
    }
    let expr = requete_fts(q);
    if expr.is_empty() {
        return Ok(Vec::new());
    }
    let conn = Connection::open(&path).map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT f.id, f.sujet, f.preuve, f.texte
             FROM faits_fts JOIN faits f ON f.id = faits_fts.id
             WHERE faits_fts MATCH ?1 AND f.statut = 'vive'
               AND (f.espace = '' OR f.espace = 'partage' OR f.espace = ?3 OR ?4 = 1)
             ORDER BY bm25(faits_fts)
             LIMIT ?2",
        )
        .map_err(|e| e.to_string())?;
    let humain = crate::acteurs::charger(home)
        .get(lecteur)
        .map(|a| a.role == "humain")
        .unwrap_or(false);
    let rows = stmt
        .query_map(params![expr, limit as i64, format!("perso:{lecteur}"), humain as i64], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::{create, Facts, NewFact};
    use crate::journal::Journal;

    fn tmp_home(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "anima-index-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn rebuild_and_search() {
        let home = tmp_home("search");
        let j = Journal::in_home(&home);
        let mut a = NewFact::default();
        a.sujet = "demo".into();
        a.texte = "Le déploiement est fixé au 15 janvier 2027.".into();
        create(&j, &a).unwrap();
        let mut b = NewFact::default();
        b.sujet = "demo".into();
        b.texte = "Le certificat matelot de pont se passe à Bastia.".into();
        create(&j, &b).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        assert_eq!(rebuild(&home, &st).unwrap(), 2);
        let r = search(&home, "deploiement", 5, "A-2").unwrap();
        assert_eq!(r.len(), 1);
        assert!(r[0].3.contains("15 janvier"));
        let r2 = search(&home, "bastia certificat", 5, "A-2").unwrap();
        assert_eq!(r2.len(), 1);
        assert!(r2[0].3.contains("Bastia"));
        assert!(search(&home, "zzzzzz", 5, "A-2").unwrap().is_empty());
        // 4-grams: an inflected form finds the fact ("décisions" → "décision")
        let mut c = NewFact::default();
        c.sujet = "demo".into();
        c.texte = "La décision du conseil est prise.".into();
        create(&j, &c).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        rebuild(&home, &st).unwrap();
        let r3 = search(&home, "decisions", 5, "A-2").unwrap();
        assert!(!r3.is_empty() && r3[0].3.contains("décision"), "{:?}", r3);
    }

    #[test]
    fn search_honours_the_spaces() {
        let home = tmp_home("espace");
        let j = Journal::in_home(&home);
        let mut a = NewFact::default();
        a.sujet = "demo".into();
        a.texte = "Le code du coffre est 4821.".into();
        a.espace = "perso:A-2".into();
        create(&j, &a).unwrap();
        let mut b = NewFact::default();
        b.sujet = "demo".into();
        b.texte = "Le code du portail est 1234.".into();
        create(&j, &b).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        rebuild(&home, &st).unwrap();
        assert_eq!(search(&home, "coffre", 5, "A-2").unwrap().len(), 1);
        assert!(search(&home, "coffre", 5, "A-3").unwrap().is_empty(), "A-3 ne voit pas perso:A-2");
        assert_eq!(search(&home, "coffre", 5, "A-1").unwrap().len(), 1, "l'humain voit tout");
        assert_eq!(search(&home, "portail", 5, "A-3").unwrap().len(), 1);
    }

    /// The read-time guard: a fact superseded by another is never returned by search —
    /// the failure the revocation study (arXiv 2609.08258) found in every system it measured.
    #[test]
    fn search_never_returns_a_supplanted_fact() {
        let home = tmp_home("revoked");
        let j = Journal::in_home(&home);
        let mut a = NewFact::default();
        a.sujet = "demo".into();
        a.texte = "La politique de remboursement est de 30 jours.".into();
        let (old, _) = create(&j, &a).unwrap();
        let mut b = NewFact::default();
        b.sujet = "demo".into();
        b.texte = "La politique de remboursement est de 14 jours.".into();
        b.remplace = old.clone();
        let (new, _) = create(&j, &b).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        rebuild(&home, &st).unwrap();
        let r = search(&home, "remboursement", 10, "A-2").unwrap();
        assert!(r.iter().all(|(id, ..)| id != &old), "revoked fact served: {:?}", r);
        assert!(r.iter().any(|(id, ..)| id == &new), "replacement missing: {:?}", r);
    }
}
