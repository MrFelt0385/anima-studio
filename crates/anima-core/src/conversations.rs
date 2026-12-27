//! Conversations — les sessions datées, stockées dans le journal (kind `session_cree`).
//!
//! Une session = un identifiant, une date, un titre, des tours (rôle + texte verbatim).
//! L'index est recalculé depuis les événements, comme le reste du cœur.

use crate::journal::{Event, Journal};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io;

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Tour {
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub texte: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Session {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub titre: String,
    #[serde(default)]
    pub tours: Vec<Tour>,
    /// Espace de rangement (vide ou `partage` = public, `perso:<acteur>` = privé).
    #[serde(default)]
    pub espace: String,
}

/// Ajoute une session datée au journal.
pub fn ajouter(
    j: &Journal,
    date: &str,
    id: &str,
    titre: &str,
    tours: &[Tour],
    source: &str,
) -> io::Result<Event> {
    ajouter_dans(j, date, id, titre, tours, source, "")
}

/// Idem, en rangeant la session dans un espace (`""` ou `partage` = public,
/// `perso:<acteur>` = privé de cet acteur).
#[allow(clippy::too_many_arguments)]
pub fn ajouter_dans(
    j: &Journal,
    date: &str,
    id: &str,
    titre: &str,
    tours: &[Tour],
    source: &str,
    espace: &str,
) -> io::Result<Event> {
    if date.trim().is_empty() || id.trim().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "date et id obligatoires",
        ));
    }
    let payload = json!({
        "date": date,
        "session_id": id,
        "titre": titre,
        "tours": tours,
        "source": source,
        "espace": espace,
    });
    j.add("session_cree", "A-2", None, None, None, payload)
}

/// Reconstruit les sessions depuis les événements (les plus anciennes d'abord).
pub fn from_events(evs: &[Event]) -> Vec<Session> {
    let mut out: Vec<Session> = Vec::new();
    for e in evs {
        if e.kind != "session_cree" {
            continue;
        }
        let sid = e
            .payload
            .get("session_id")
            .and_then(Value::as_str)
            .unwrap_or("");
        let date = e.payload.get("date").and_then(Value::as_str).unwrap_or("");
        let titre = e.payload.get("titre").and_then(Value::as_str).unwrap_or("");
        let tours: Vec<Tour> = e
            .payload
            .get("tours")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default();
        let espace = e
            .payload
            .get("espace")
            .and_then(Value::as_str)
            .unwrap_or("");
        out.push(Session {
            id: sid.to_string(),
            date: date.to_string(),
            titre: titre.to_string(),
            tours,
            espace: espace.to_string(),
        });
    }
    out.sort_by(|a, b| a.date.cmp(&b.date));
    out
}

/// Les sessions visibles pour `lecteur` (même règle que `Facts::pour`).
pub fn from_events_pour(
    evs: &[Event],
    reg: &crate::acteurs::Registre,
    lecteur: &str,
) -> Vec<Session> {
    from_events(evs)
        .into_iter()
        .filter(|s| reg.voit(lecteur, &s.espace))
        .collect()
}

/// Texte d'une session (tours rôle: texte), prêt à être lu.
pub fn texte(s: &Session) -> String {
    s.tours
        .iter()
        .map(|t| format!("{}: {}", t.role, t.texte))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Sessions qui n'ont encore aucune occurrence au registre (source `s:<id>`).
/// Sert de file d'attente : une session ingérée une fois n'y revient pas.
pub fn a_ingerer(evs: &[Event]) -> Vec<Session> {
    let reg = crate::registre::Registre::from_events(evs);
    let sources: Vec<&str> = reg.occurrences.iter().map(|o| o.source.as_str()).collect();
    from_events(evs)
        .into_iter()
        .filter(|s| {
            let marque = format!("s:{}", s.id);
            !sources
                .iter()
                .any(|x| *x == marque || x.starts_with(&format!("{marque} ")))
        })
        .collect()
}

/// La phrase du tour (session source `s:<id>`) qui recoupe le plus le texte d'un fait —
/// None si aucun tour ne partage au moins deux mots porteurs (4 lettres et plus).
pub fn phrase_source(evs: &[Event], session_id: &str, texte: &str) -> Option<String> {
    let s = from_events(evs).into_iter().find(|s| s.id == session_id)?;
    let diction = |t: &str| -> std::collections::HashSet<String> {
        t.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.chars().count() >= 4)
            .map(|w| w.to_string())
            .collect()
    };
    let mf = diction(texte);
    let mut best: Option<(usize, &Tour)> = None;
    for t in &s.tours {
        let mt = diction(&t.texte);
        let inter = mt.intersection(&mf).count();
        if inter >= 2 && inter > best.map(|(n, _)| n).unwrap_or(0) {
            best = Some((inter, t));
        }
    }
    let (_, t) = best?;
    Some(format!(
        "« {} » (tour {}, {}, session {})",
        t.texte.trim(),
        t.role,
        s.date,
        s.id
    ))
}

#[cfg(test)]
mod tests_phrase {
    use super::*;
    use crate::journal::Journal;

    #[test]
    fn la_phrase_source_est_retrouvee_dans_la_session() {
        let d = std::env::temp_dir().join(format!(
            "anima-phrase-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        let j = Journal::in_home(&d);
        let tours = vec![
            Tour {
                role: "user".into(),
                texte: "I bought a snake plant at the market.".into(),
            },
            Tour {
                role: "assistant".into(),
                texte: "Nice choice!".into(),
            },
        ];
        ajouter(&j, "2023-05-20", "s1", "jardin", &tours, "s:test").unwrap();
        let evs = j.read_all().unwrap();
        let p = phrase_source(&evs, "s1", "bought a snake plant").unwrap();
        assert!(p.contains("snake plant"), "{p}");
        assert!(phrase_source(&evs, "s1", "xyzzy plugh").is_none());
    }

    #[test]
    fn une_session_privee_ne_se_voit_que_par_son_acteur() {
        let d = std::env::temp_dir().join(format!("anima-sess-esp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let j = Journal::in_home(&d);
        let t = vec![Tour {
            role: "user".into(),
            texte: "bonjour".into(),
        }];
        ajouter(&j, "2026-01-05", "s1", "public", &t, "s:test").unwrap();
        ajouter_dans(&j, "2026-01-06", "s2", "privé", &t, "s:test", "perso:A-2").unwrap();
        let evs = j.read_all().unwrap();
        let reg = crate::acteurs::Registre::par_defaut();
        assert_eq!(from_events_pour(&evs, &reg, "A-3").len(), 1);
        assert_eq!(from_events_pour(&evs, &reg, "A-2").len(), 2);
        assert_eq!(from_events(&evs).len(), 2);
    }
}
