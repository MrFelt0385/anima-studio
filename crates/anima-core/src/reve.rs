//! Dream engine, v0 — deterministic, no model.
//!
//! Picks pairs of *living* facts from *different* topics that share rare
//! 4-grams: coincidences nobody would think to look for. These pairs are
//! candidates for the "carnet de la nuit" — a dream, never a fact.

use crate::facts::{Fact, Facts};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Serialize)]
pub struct Reve {
    pub a: String,
    pub sujet_a: String,
    pub texte_a: String,
    pub b: String,
    pub sujet_b: String,
    pub texte_b: String,
    pub communs: Vec<String>,
    pub score: f64,
}

/// Set of 4-character grams over the words of a text (same idea as the
/// index's language-free stemmer: "décision" and "décisions" share grams).
pub fn ngrams4(texte: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for w in texte.split_whitespace() {
        let w: String = w.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
        let c: Vec<char> = w.chars().collect();
        if c.len() < 4 {
            continue;
        }
        for i in 0..=c.len() - 4 {
            out.insert(c[i..i + 4].iter().collect::<String>());
        }
    }
    out
}

/// Cross-topic pairs ordered by score; a 4-gram counts as rare when it appears
/// in at most `max_df` living facts. No pair ever joins two facts of one topic.
pub fn candidats(st: &Facts, n: usize, max_df: usize) -> Vec<Reve> {
    let faits: Vec<&Fact> = st.vivants();
    let sets: Vec<HashSet<String>> = faits.iter().map(|f| ngrams4(&f.texte)).collect();
    let mut df: HashMap<String, usize> = HashMap::new();
    for s in &sets {
        for g in s {
            *df.entry(g.clone()).or_insert(0) += 1;
        }
    }
    let mut out: Vec<Reve> = Vec::new();
    for i in 0..faits.len() {
        for j in (i + 1)..faits.len() {
            if faits[i].sujet == faits[j].sujet {
                continue;
            }
            let mut communs: Vec<String> = sets[i]
                .iter()
                .filter(|g| sets[j].contains(*g) && df.get(*g).copied().unwrap_or(0) <= max_df)
                .cloned()
                .collect();
            if communs.is_empty() {
                continue;
            }
            communs.sort();
            let score: f64 = communs.iter().map(|g| 1.0 / (df.get(g).copied().unwrap_or(1) as f64)).sum();
            out.push(Reve {
                a: faits[i].id.clone(),
                sujet_a: faits[i].sujet.clone(),
                texte_a: faits[i].texte.clone(),
                b: faits[j].id.clone(),
                sujet_b: faits[j].sujet.clone(),
                texte_b: faits[j].texte.clone(),
                communs,
                score,
            });
        }
    }
    out.sort_by(|x, y| {
        y.score
            .partial_cmp(&x.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| x.a.cmp(&y.a))
            .then_with(|| x.b.cmp(&y.b))
    });
    out.truncate(n);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::{create, Facts, NewFact};
    use crate::journal::Journal;

    #[test]
    fn paires_croisees_par_grams_rares() {
        let dir = std::env::temp_dir().join(format!("anima-reve-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let j = Journal::in_home(&dir);
        let mut a = NewFact::default();
        a.sujet = "certificat".into();
        a.texte = "Le certificat matelot de pont se passe à Bastia au printemps.".into();
        create(&j, &a).unwrap();
        let mut b = NewFact::default();
        b.sujet = "loisirs".into();
        b.texte = "La session de voile à Bastia commence au printemps.".into();
        create(&j, &b).unwrap();
        let mut c = NewFact::default();
        c.sujet = "cuisine".into();
        c.texte = "La recette de la soupe au potiron mijote doucement.".into();
        create(&j, &c).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let r = candidats(&st, 5, 3);
        assert!(!r.is_empty(), "au moins une paire croisée");
        assert!(r.iter().all(|x| x.sujet_a != x.sujet_b));
        assert!(r[0].communs.iter().any(|g| g == "asti" || g == "bast"), "{:?}", r[0].communs);
    }
}
