//! Dream engine — deterministic, no model.
//!
//! v0 picked cross-topic pairs sharing rare 4-grams. v1 adds the three leads
//! kept from the dream research (RECHERCHE_REVE.md):
//!  - incubation: a pair that touches a topic worked on today,
//!  - recency: a pair that includes a fact dated today (the night replays the day),
//!  - rescue: an old fact brought back next to a fresh one.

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
    #[serde(default)]
    pub raisons: Vec<String>,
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

fn melange(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// v0 — plain rare-4-gram cross-topic pairs (no context).
pub fn candidats(st: &Facts, n: usize, max_df: usize) -> Vec<Reve> {
    candidats_v1(st, "", &[], 30, n, max_df)
}

/// v1 — incubated dream. Bonuses on top of the rare-4-gram score:
///  +3.0 a pair touching a topic of `sujets_jour` (incubation)
///  +1.0 a fact dated today (recency)
///  +1.5 an old fact (older than `age_dormant` days) next to a fresh one (rescue)
pub fn candidats_v1(
    st: &Facts,
    today: &str,
    sujets_jour: &[String],
    age_dormant: i64,
    n: usize,
    max_df: usize,
) -> Vec<Reve> {
    candidats_v2(st, today, sujets_jour, age_dormant, n, max_df, 0)
}

/// v2 — v1 with a `lot` index (0 = first cycle of the night). Each lot rotates
/// the candidate list so the successive cycles draw different pairs.
pub fn candidats_v2(
    st: &Facts,
    today: &str,
    sujets_jour: &[String],
    age_dormant: i64,
    n: usize,
    max_df: usize,
    lot: usize,
) -> Vec<Reve> {
    let faits: Vec<&Fact> = st.vivants();
    let sets: Vec<HashSet<String>> = faits.iter().map(|f| ngrams4(&f.texte)).collect();
    let mut df: HashMap<String, usize> = HashMap::new();
    for s in &sets {
        for g in s {
            *df.entry(g.clone()).or_insert(0) += 1;
        }
    }
    let d0 = chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d").ok();
    let age = |f: &Fact| -> Option<i64> {
        d0.and_then(|a| {
            chrono::NaiveDate::parse_from_str(&f.valide_du, "%Y-%m-%d")
                .ok()
                .map(|b| (a - b).num_days())
        })
    };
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
            let mut score: f64 = communs.iter().map(|g| 1.0 / (df.get(g).copied().unwrap_or(1) as f64)).sum();
            let mut raisons: Vec<String> = Vec::new();
            if !sujets_jour.is_empty()
                && (sujets_jour.iter().any(|s| *s == faits[i].sujet) || sujets_jour.iter().any(|s| *s == faits[j].sujet))
            {
                score += 3.0;
                raisons.push("incubé".to_string());
            }
            if let (Some(ai), Some(aj)) = (age(faits[i]), age(faits[j])) {
                if ai == 0 || aj == 0 {
                    score += 1.0;
                    raisons.push("récent".to_string());
                }
                if (ai > age_dormant && aj <= 7) || (aj > age_dormant && ai <= 7) {
                    score += 1.5;
                    raisons.push("rescue".to_string());
                }
            }
            out.push(Reve {
                a: faits[i].id.clone(),
                sujet_a: faits[i].sujet.clone(),
                texte_a: faits[i].texte.clone(),
                b: faits[j].id.clone(),
                sujet_b: faits[j].sujet.clone(),
                texte_b: faits[j].texte.clone(),
                communs,
                score,
                raisons,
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
    if lot > 0 && !out.is_empty() {
        // Chaque lot réordonne les candidats de façon déterministe (FNV de ids|lot) :
        // les cycles de la nuit tirent ainsi des paires réellement différentes.
        // le lot vient en tête de la clé : un lot en fin de chaîne ne changerait
        // que l'octet final et garderait le même ordre (piège FNV rencontré).
        out.sort_by_key(|r| melange(&format!("{}|{}|{}", lot, r.a, r.b)));
    }
    // Diversity: at most 2 incubated pairs, then the best rescue, the best
    // recent pair, then fill by score — incubation alone would eat every slot.
    if n == 0 || out.is_empty() {
        return Vec::new();
    }
    let mut sel: Vec<usize> = Vec::new();
    let mut inc = 0usize;
    for (i, r) in out.iter().enumerate() {
        if inc >= 2 {
            break;
        }
        if r.raisons.iter().any(|x| x == "incubé") {
            sel.push(i);
            inc += 1;
        }
    }
    if sel.is_empty() {
        sel.push(0);
    }
    for want in ["rescue", "récent"] {
        if sel.len() >= n {
            break;
        }
        if let Some((i, _)) = out
            .iter()
            .enumerate()
            .find(|(i, r)| !sel.contains(i) && r.raisons.iter().any(|x| x == want))
        {
            sel.push(i);
        }
    }
    for i in 0..out.len() {
        if sel.len() >= n {
            break;
        }
        if !sel.contains(&i) && !out[i].raisons.iter().any(|x| x == "incubé") {
            sel.push(i);
        }
    }
    for i in 0..out.len() {
        if sel.len() >= n {
            break;
        }
        if !sel.contains(&i) {
            sel.push(i);
        }
    }
    sel.truncate(n);
    sel.into_iter().map(|i| out[i].clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::{create, Facts, NewFact};
    use crate::journal::Journal;

    fn tmp(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("anima-reve-{}-{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn paires_croisees_par_grams_rares() {
        let dir = tmp("v0");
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

    #[test]
    fn v1_incubation_recent_et_rescue() {
        let dir = tmp("v1");
        let j = Journal::in_home(&dir);
        let mut a = NewFact::default();
        a.sujet = "certificat".into();
        a.texte = "Le certificat matelot de pont se passe à Bastia au printemps.".into();
        a.valide_du = "2026-12-24".into();
        create(&j, &a).unwrap();
        let mut b = NewFact::default();
        b.sujet = "loisirs".into();
        b.texte = "La session de voile à Bastia commence au printemps.".into();
        b.valide_du = "2026-10-01".into();
        create(&j, &b).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let r = candidats_v1(&st, "2026-12-24", &["certificat".to_string()], 30, 5, 3);
        assert_eq!(r.len(), 1);
        assert!(r[0].raisons.contains(&"incubé".to_string()), "{:?}", r[0].raisons);
        assert!(r[0].raisons.contains(&"récent".to_string()), "{:?}", r[0].raisons);
        assert!(r[0].raisons.contains(&"rescue".to_string()), "{:?}", r[0].raisons);
        // sans contexte : aucun bonus
        let r0 = candidats_v1(&st, "", &[], 30, 5, 3);
        assert!(r0[0].raisons.is_empty());
    }
}
