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
    if date.trim().is_empty() || id.trim().is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "date et id obligatoires"));
    }
    let payload = json!({
        "date": date,
        "session_id": id,
        "titre": titre,
        "tours": tours,
        "source": source,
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
        let sid = e.payload.get("session_id").and_then(Value::as_str).unwrap_or("");
        let date = e.payload.get("date").and_then(Value::as_str).unwrap_or("");
        let titre = e.payload.get("titre").and_then(Value::as_str).unwrap_or("");
        let tours: Vec<Tour> = e
            .payload
            .get("tours")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default();
        out.push(Session { id: sid.to_string(), date: date.to_string(), titre: titre.to_string(), tours });
    }
    out.sort_by(|a, b| a.date.cmp(&b.date));
    out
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
            !sources.iter().any(|x| *x == marque || x.starts_with(&format!("{marque} ")))
        })
        .collect()
}
