//! Vecteurs de sens — le tunnel dense, fichier seulement (le réseau reste au CLI).
//!
//! Chaque session a sa « carte de sens » calculée une fois à l'ingestion
//! (`anima session import`, le CLI appelle le service local d'embeddings) et rangée
//! dans `vecteurs.jsonl`. À la lecture, le classement BM25 de la question est fusionné
//! avec le classement par cosinus (RRF) — essai 25 : top6 449 contre 439 sur 500.

use crate::conversations::Session;
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn chemin(home: &Path) -> PathBuf {
    home.join("vecteurs.jsonl")
}

/// Charge les vecteurs du home (pour un même id, la dernière ligne gagne).
pub fn charger(home: &Path) -> HashMap<String, Vec<f32>> {
    let mut out: HashMap<String, Vec<f32>> = HashMap::new();
    let Ok(texte) = std::fs::read_to_string(chemin(home)) else {
        return out;
    };
    for ligne in texte.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(ligne) else {
            continue;
        };
        let (Some(id), Some(arr)) = (v["id"].as_str(), v["v"].as_array()) else {
            continue;
        };
        let vec: Vec<f32> = arr
            .iter()
            .filter_map(|x| x.as_f64().map(|f| f as f32))
            .collect();
        if !vec.is_empty() {
            out.insert(id.to_string(), vec);
        }
    }
    out
}

/// Enregistre (ajoute) le vecteur d'une session.
pub fn enregistrer(home: &Path, id: &str, v: &[f32]) -> std::io::Result<()> {
    if v.is_empty() {
        return Ok(());
    }
    let ligne = serde_json::json!({"id": id, "v": v}).to_string();
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(chemin(home))?;
    writeln!(f, "{ligne}")
}

/// Cosinus entre deux vecteurs (0 si l'un est vide ou de longueurs différentes).
pub fn cosinus(a: &[f32], b: &[f32]) -> f64 {
    if a.is_empty() || a.len() != b.len() {
        return 0.0;
    }
    let (mut dot, mut na, mut nb) = (0.0f64, 0.0f64, 0.0f64);
    for (x, y) in a.iter().zip(b.iter()) {
        let (x, y) = (*x as f64, *y as f64);
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        dot / (na.sqrt() * nb.sqrt())
    }
}

/// Le texte encodé pour une session : titre + tours, tronqué à 1500 caractères
/// (le protocole de la mesure, essai 24/25).
pub fn texte_session(s: &Session) -> String {
    let mut t = String::new();
    if !s.titre.is_empty() {
        t.push_str(&s.titre);
        t.push('\n');
    }
    for tour in &s.tours {
        t.push_str(&tour.role);
        t.push_str(": ");
        t.push_str(&tour.texte);
        t.push('\n');
    }
    t.chars().take(1500).collect()
}

/// Classements RRF : (BM25 par compte de segments, cosinus de la question) → indices de
/// `sess` triés par score décroissant. `None` si aucune carte de sens n'est disponible.
pub fn classer(
    sess: &[Session],
    compte: &HashMap<String, usize>,
    qvec: &[f32],
    vecs: &HashMap<String, Vec<f32>>,
) -> Option<Vec<usize>> {
    let n = sess.len();
    if n == 0 || vecs.is_empty() || qvec.is_empty() {
        return None;
    }
    let mut par_bm25: Vec<usize> = (0..n).collect();
    par_bm25.sort_by(|&a, &b| {
        let ca = compte.get(&sess[a].id).copied().unwrap_or(0);
        let cb = compte.get(&sess[b].id).copied().unwrap_or(0);
        cb.cmp(&ca)
            .then_with(|| sess[a].date.cmp(&sess[b].date))
            .then_with(|| sess[a].id.cmp(&sess[b].id))
    });
    let mut rb = vec![0usize; n];
    for (r, &i) in par_bm25.iter().enumerate() {
        rb[i] = r;
    }
    let score_sens = |i: usize| -> f64 {
        vecs.get(&sess[i].id)
            .map(|v| cosinus(qvec, v))
            .unwrap_or(-2.0)
    };
    let mut par_sens: Vec<usize> = (0..n).collect();
    par_sens.sort_by(|&a, &b| {
        score_sens(b)
            .partial_cmp(&score_sens(a))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut rs = vec![0usize; n];
    for (r, &i) in par_sens.iter().enumerate() {
        rs[i] = r;
    }
    let mut scores: Vec<(usize, f64)> = (0..n)
        .map(|i| {
            (
                i,
                1.0 / (60.0 + rb[i] as f64) + 1.0 / (60.0 + rs[i] as f64),
            )
        })
        .collect();
    scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    Some(scores.into_iter().map(|(i, _)| i).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversations::Tour;

    fn s(id: &str, date: &str) -> Session {
        Session {
            id: id.to_string(),
            date: date.to_string(),
            titre: String::new(),
            tours: vec![Tour {
                role: "user".into(),
                texte: "hello".into(),
            }],
            espace: String::new(),
        }
    }

    #[test]
    fn cosinus_basique() {
        assert!((cosinus(&[1.0, 0.0], &[1.0, 0.0]) - 1.0).abs() < 1e-6);
        assert!(cosinus(&[1.0, 0.0], &[0.0, 1.0]).abs() < 1e-6);
        assert_eq!(cosinus(&[], &[1.0]), 0.0);
    }

    #[test]
    fn classer_fait_remonter_la_session_proche_par_le_sens() {
        // a : aucun mot commun (compte 0), b : compte 2. Le vecteur de a est proche.
        let sess = vec![s("a", "2023-01-01"), s("b", "2023-01-02")];
        let mut compte = HashMap::new();
        compte.insert("b".to_string(), 2usize);
        let mut vecs = HashMap::new();
        vecs.insert("a".to_string(), vec![1.0, 0.0]);
        vecs.insert("b".to_string(), vec![0.0, 1.0]);
        let cl = classer(&sess, &compte, &[0.9, 0.1], &vecs).unwrap();
        assert_eq!(cl[0], 0, "a doit remonter par le sens : {:?}", cl);
    }

    #[test]
    fn classer_sans_vecteurs_renvoie_none() {
        let sess = vec![s("a", "2023-01-01")];
        assert!(classer(&sess, &HashMap::new(), &[1.0], &HashMap::new()).is_none());
    }

    #[test]
    fn enregistrer_et_charger() {
        let dir = std::env::temp_dir().join(format!(
            "anima-vecteurs-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        enregistrer(&dir, "s1", &[1.0, 2.0]).unwrap();
        enregistrer(&dir, "s1", &[3.0, 4.0]).unwrap();
        let v = charger(&dir);
        assert_eq!(v.get("s1"), Some(&vec![3.0f32, 4.0]));
    }
}
