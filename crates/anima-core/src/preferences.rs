//! Preference extractor — deterministic, no LLM.
//!
//! `TypeFait::Preference` exists in the core, but nothing wrote such facts: what the
//! user said they prefer stayed buried in the raw sessions. This extractor reads the
//! user turns and returns one dated line per preference sentence.
//!
//! Rules: a sentence of a **user** turn containing a marker, word-bounded, French or
//! English (accents folded). Each marker carries a **nature** — aime, deteste, habitude,
//! changement, condition (see docs/PREFERENCES.md for where these come from). The longest
//! markers are tried first, so « je n'aime pas » wins over « j'aime », « je préfère
//! quand » over « je préfère ». Nothing is stored — derived at read time, like the entity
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
    #[serde(default)]
    pub nature: String,
    /// Espace de la session d'où la préférence est tirée (vide = partage).
    #[serde(default)]
    pub espace: String,
}

/// (marker, nature) — French and English (the bench is in English). Order matters: the
/// first match wins, so the specific markers come before the generic ones.
const MARQUES: &[(&str, &str)] = &[
    // ---- négations / aversions — avant les formes positives
    ("je ne supporte pas", "deteste"),
    ("je ne peux pas supporter", "deteste"),
    ("j'ai horreur de", "deteste"),
    ("je déteste", "deteste"),
    ("je deteste", "deteste"),
    ("je hais", "deteste"),
    ("je n'aime plus", "changement"),
    ("je n'aime pas", "deteste"),
    ("je n aime pas", "deteste"),
    ("j'aime plus", "changement"),
    ("j'aime pas", "deteste"),
    ("je ne veux plus", "changement"),
    ("plus jamais", "deteste"),
    ("je ne veux pas de", "deteste"),
    // ---- conditions — avant « je préfère »
    ("je préfère quand", "condition"),
    ("je prefere quand", "condition"),
    ("je préfère si", "condition"),
    ("je prefere si", "condition"),
    ("i prefer when", "condition"),
    ("i prefer if", "condition"),
    ("i'd rather when", "condition"),
    ("i would rather when", "condition"),
    // ---- changement
    ("désormais", "changement"),
    ("desormais", "changement"),
    ("à partir de maintenant", "changement"),
    ("a partir de maintenant", "changement"),
    ("maintenant je préfère", "changement"),
    ("maintenant je prefere", "changement"),
    ("je préfère maintenant", "changement"),
    ("i no longer", "changement"),
    ("from now on", "changement"),
    ("now i prefer", "changement"),
    // ---- habitude (préférence révélée)
    ("je fais toujours", "habitude"),
    ("je ne fais jamais", "habitude"),
    ("j'ai l'habitude de", "habitude"),
    ("d'habitude", "habitude"),
    ("en général", "habitude"),
    ("en general", "habitude"),
    ("i usually", "habitude"),
    ("i always", "habitude"),
    ("i never", "habitude"),
    ("as a rule", "habitude"),
    // ---- goûts (forme positive)
    ("je préfère", "aime"),
    ("je prefere", "aime"),
    ("j'aime mieux", "aime"),
    ("j'aime bien", "aime"),
    ("j'adore", "aime"),
    ("j'aime", "aime"),
    ("i'd rather", "aime"),
    ("i would rather", "aime"),
    ("i prefer", "aime"),
    ("i love", "aime"),
    ("i like", "aime"),
    ("my favorite", "aime"),
    ("my favourite", "aime"),
    ("i'm a fan of", "aime"),
    // ---- anglais — aversions
    ("i can't stand", "deteste"),
    ("i cannot stand", "deteste"),
    ("i can not stand", "deteste"),
    ("i don't like", "deteste"),
    ("i dont like", "deteste"),
    ("i do not like", "deteste"),
    ("i dislike", "deteste"),
    ("i hate", "deteste"),
    ("i loathe", "deteste"),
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

/// La phrase qui porte une marque : (marque, nature) — None si aucune.
pub fn extraire(phrase: &str) -> Option<(&'static str, &'static str)> {
    let bas = phrase.to_lowercase();
    MARQUES.iter().find(|(m, _)| contient(&bas, m)).copied()
}

/// Les préférences visibles pour `lecteur` (celles des sessions qu'il peut lire).
pub fn from_events_pour(
    evs: &[Event],
    reg: &crate::acteurs::Registre,
    lecteur: &str,
) -> Vec<Preference> {
    from_events(evs)
        .into_iter()
        .filter(|p| reg.voit(lecteur, &p.espace))
        .collect()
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
                if let Some((m, nature)) = extraire(&ph) {
                    let cle = (s.date.clone(), ph.to_lowercase());
                    if vus.insert(cle) {
                        out.push(Preference {
                            date: s.date.clone(),
                            session: s.id.clone(),
                            texte: ph.clone(),
                            marque: m.to_string(),
                            nature: nature.to_string(),
                            espace: s.espace.clone(),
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
        assert!(ps
            .iter()
            .any(|p| p.texte.contains("I prefer tea") && p.nature == "aime"));
        assert!(ps
            .iter()
            .any(|p| p.texte.contains("My favorite color") && p.nature == "aime"));
    }

    #[test]
    fn les_frontieres_de_mot_evitent_les_faux_positifs() {
        assert!(extraire("I prefer tea over coffee").is_some());
        assert!(extraire("I liked it a lot").is_none());
        assert!(extraire("je préfère le thé").is_some());
        assert!(extraire("il préfère le thé").is_none());
    }

    #[test]
    fn les_natures_sont_distinguees() {
        assert_eq!(
            extraire("je n'aime pas le café").map(|(_, n)| n),
            Some("deteste")
        );
        assert_eq!(
            extraire("j'aime pas le café").map(|(_, n)| n),
            Some("deteste")
        );
        assert_eq!(
            extraire("je préfère quand tu écris court").map(|(_, n)| n),
            Some("condition")
        );
        assert_eq!(
            extraire("d'habitude je prends le thé").map(|(_, n)| n),
            Some("habitude")
        );
        assert_eq!(
            extraire("désormais je travaille le matin").map(|(_, n)| n),
            Some("changement")
        );
        assert_eq!(extraire("je préfère le thé").map(|(_, n)| n), Some("aime"));
        assert_eq!(
            extraire("from now on I want short answers").map(|(_, n)| n),
            Some("changement")
        );
        assert_eq!(
            extraire("I can't stand long meetings").map(|(_, n)| n),
            Some("deteste")
        );
    }

    #[test]
    fn les_marques_specifiques_passent_avant_les_generales() {
        // « je n'aime pas » avant « j'aime » : la négation ne doit pas être lue comme un goût
        assert_eq!(
            extraire("je n'aime pas les longues réunions").map(|(m, _)| m),
            Some("je n'aime pas")
        );
        // « je préfère quand » avant « je préfère »
        assert_eq!(
            extraire("je préfère quand le code est commenté").map(|(m, _)| m),
            Some("je préfère quand")
        );
    }

    #[test]
    fn une_preference_suit_l_espace_de_sa_session() {
        let d = tmp("espace");
        let j = Journal::in_home(&d);
        let t1 = vec![Tour {
            role: "user".into(),
            texte: "Je déteste les trains bondés.".into(),
        }];
        crate::conversations::ajouter(&j, "2026-01-05", "s1", "public", &t1, "s:test").unwrap();
        let t2 = vec![Tour {
            role: "user".into(),
            texte: "Je déteste les réveils tôt.".into(),
        }];
        crate::conversations::ajouter_dans(
            &j,
            "2026-01-06",
            "s2",
            "privé",
            &t2,
            "s:test",
            "perso:A-2",
        )
        .unwrap();
        let evs = j.read_all().unwrap();
        let reg = crate::acteurs::Registre::par_defaut();
        assert_eq!(from_events(&evs).len(), 2);
        assert_eq!(from_events_pour(&evs, &reg, "A-3").len(), 1);
        assert_eq!(from_events_pour(&evs, &reg, "A-2").len(), 2);
        assert_eq!(from_events_pour(&evs, &reg, "A-1").len(), 2); // humain : tout
        assert_eq!(
            from_events_pour(&evs, &reg, "A-3")[0].texte,
            "Je déteste les trains bondés"
        );
    }
}
