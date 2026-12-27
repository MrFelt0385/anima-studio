//! Preference extractor — deterministic, no LLM.
//!
//! `TypeFait::Preference` exists in the core, but nothing wrote such facts: what the
//! user said they prefer stayed buried in the raw sessions. This extractor reads the
//! user turns and returns one dated line per preference sentence.
//!
//! Rules: a sentence of a **user** turn containing a marker (« je préfère », « I prefer »,
//! « I hate »…), word-bounded. Nothing is stored — derived at read time, like the entity
//! index, so it is always in sync with the journal.

use crate::journal::Event;
use serde::{Deserialize, Serialize};

/// A dated preference sentence.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preference {
    pub date: String,
    pub session: String,
    pub texte: String,
    pub marque: String,
}

/// The markers, French and English (the bench is in English).
const MARQUES: &[&str] = &[
    // français
    "je préfère",
    "je prefere",
    "j'aime mieux",
    "j'aime bien",
    "je n'aime pas",
    "je n aime pas",
    "j'adore",
    "je déteste",
    "je deteste",
    "je ne supporte pas",
    "j'ai horreur de",
    // english
    "i prefer",
    "i'd rather",
    "i would rather",
    "i like",
    "i love",
    "i hate",
    "i don't like",
    "i dont like",
    "i dislike",
    "i can't stand",
    "i cannot stand",
    "my favorite",
    "my favourite",
];

/// True when `m` appears in `bas` on word boundaries.
fn contient(bas: &str, m: &str) -> bool {
    let mut depart = 0usize;
    while depart < bas.len() {
        match bas[depart..].find(m) {
            None => return false,
            Some(p) => {
                let d = depart + p;
                let f = d + m.len();
                let avant_ok = bas[..d]
                    .chars()
                    .next_back()
                    .map(|c| !c.is_alphanumeric())
                    .unwrap_or(true);
                let apres_ok = bas[f..]
                    .chars()
                    .next()
                    .map(|c| !c.is_alphanumeric())
                    .unwrap_or(true);
                if avant_ok && apres_ok {
                    return true;
                }
                depart = f;
            }
        }
    }
    false
}

/// Split a text into sentences (`.`, `!`, `?`, newline), keeping the substantial ones.
fn phrases(texte: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut pousser = |c: &mut String, out: &mut Vec<String>| {
        let t = c.trim().to_string();
        c.clear();
        if t.chars().count() >= 8 {
            let t: String = if t.chars().count() > 240 {
                t.chars().take(240).collect()
            } else {
                t
            };
            out.push(t);
        }
    };
    for c in texte.chars() {
        if c == '.' || c == '!' || c == '?' || c == '\n' {
            pousser(&mut cur, &mut out);
        } else {
            cur.push(c);
        }
    }
    pousser(&mut cur, &mut out);
    out
}

/// La phrase qui porte une marque, avec sa marque — None si aucune.
pub fn extraire(phrase: &str) -> Option<&'static str> {
    let bas = phrase.to_lowercase();
    MARQUES.iter().find(|m| contient(&bas, m)).copied()
}

/// Toutes les préférences des tours **utilisateur** (une par phrase marquée), datées.
pub fn from_events(evs: &[Event]) -> Vec<Preference> {
    let mut out: Vec<Preference> = Vec::new();
    let mut vus: std::collections::HashSet<(String, String)> = std::collections::HashSet::new();
    for s in crate::conversations::from_events(evs) {
        for t in s.tours.iter() {
            if t.role != "user" {
                continue;
            }
            for ph in phrases(&t.texte) {
                if let Some(m) = extraire(&ph) {
                    let cle = (s.date.clone(), ph.to_lowercase());
                    if vus.insert(cle) {
                        out.push(Preference {
                            date: s.date.clone(),
                            session: s.id.clone(),
                            texte: ph.clone(),
                            marque: m.to_string(),
                        });
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.date.cmp(&b.date).then(a.session.cmp(&b.session)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversations::{ajouter, Tour};
    use crate::journal::Journal;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!(
            "anima-pref-{}-{}",
            name,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn extrait_les_preferences_des_tours_utilisateur() {
        let d = tmp("base");
        let j = Journal::in_home(&d);
        let tours = vec![
            Tour {
                role: "user".into(),
                texte: "I prefer tea over coffee. My favorite color is blue.".into(),
            },
            Tour {
                role: "assistant".into(),
                texte: "I prefer to help whenever I can.".into(),
            },
        ];
        ajouter(&j, "2023-05-20", "s1", "perso", &tours, "s:test").unwrap();
        let evs = j.read_all().unwrap();
        let ps = from_events(&evs);
        assert_eq!(ps.len(), 2, "{ps:?}");
        assert!(ps.iter().all(|p| p.date == "2023-05-20"));
        assert!(ps.iter().any(|p| p.texte.contains("I prefer tea")));
        assert!(ps.iter().any(|p| p.texte.contains("My favorite color")));
    }

    #[test]
    fn les_frontieres_de_mot_evitent_les_faux_positifs() {
        assert!(extraire("I prefer tea over coffee").is_some());
        assert!(extraire("I liked it a lot").is_none());
        assert!(extraire("je préfère le thé").is_some());
        assert!(extraire("il préfère le thé").is_none());
    }
}
