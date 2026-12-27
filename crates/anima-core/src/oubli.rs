//! Oubli (V2.1) — the right to be forgotten, written down.
//!
//! Explicit, irreversible purge of a fact / a subject / everything, followed by a
//! dated re-chaining of the journal: the erased lines disappear, the remaining
//! events are re-numbered and re-hashed (seq 1..n), and a final `efface` event
//! records what was erased, when, and by whom. From then on `journal verify`
//! passes again on a chain that no longer contains the erased trace.
//!
//! Nothing is ever deleted except by you — and then it is written.

use crate::journal::{compute_hash, Event, Journal};
use crate::refs;
use crate::RefKind;
use serde_json::json;
use std::fs;

#[derive(Debug, Clone)]
pub enum Cible {
    /// A fact (`F-…`), an event (`E-…`) or any referenced object.
    Ref(String),
    /// Everything that belongs to a topic.
    Sujet(String),
    /// The whole journal.
    Tout,
}

impl Cible {
    pub fn libelle(&self) -> String {
        match self {
            Cible::Ref(r) => format!("ref {r}"),
            Cible::Sujet(s) => format!("sujet {s}"),
            Cible::Tout => "tout".to_string(),
        }
    }
    pub fn genre(&self) -> &'static str {
        match self {
            Cible::Ref(_) => "ref",
            Cible::Sujet(_) => "sujet",
            Cible::Tout => "tout",
        }
    }
    pub fn valeur(&self) -> String {
        match self {
            Cible::Ref(r) => r.clone(),
            Cible::Sujet(s) => s.clone(),
            Cible::Tout => "*".to_string(),
        }
    }
}

fn correspond(e: &Event, c: &Cible) -> bool {
    match c {
        Cible::Ref(r) => &e.ref_ == r || e.objet.as_deref() == Some(r.as_str()),
        Cible::Sujet(s) => e.sujet.as_deref() == Some(s.as_str()),
        Cible::Tout => true,
    }
}

#[derive(Debug)]
pub struct Apercu {
    pub effaces: usize,
    pub restants: usize,
    pub refs: Vec<String>,
}

/// What would disappear — no write.
pub fn apercu(j: &Journal, c: &Cible) -> Result<Apercu, String> {
    let evs = j.read_all().map_err(|e| e.to_string())?;
    let mut refs_out = Vec::new();
    let mut effaces = 0;
    for e in &evs {
        if correspond(e, c) {
            effaces += 1;
            if refs_out.len() < 20 {
                refs_out.push(format!(
                    "{} {} {}",
                    e.ref_,
                    e.kind,
                    e.objet.clone().unwrap_or_default()
                ));
            }
        }
    }
    Ok(Apercu {
        effaces,
        restants: evs.len() - effaces,
        refs: refs_out,
    })
}

#[derive(Debug)]
pub struct Rapport {
    pub effaces: usize,
    pub restants: usize,
    pub ev_ref: String,
}

/// Erases, re-chains, appends the `efface` event, writes atomically.
pub fn oublier(j: &Journal, c: &Cible, acteur: &str) -> Result<Rapport, String> {
    let evs = j.read_all().map_err(|e| e.to_string())?;
    if evs.is_empty() {
        return Err("journal vide — rien à oublier".into());
    }
    let mut gardes: Vec<Event> = Vec::new();
    let mut effaces = 0usize;
    for e in evs {
        if correspond(&e, c) {
            effaces += 1;
        } else {
            gardes.push(e);
        }
    }
    if effaces == 0 {
        return Err("aucun événement ne correspond à cette cible".into());
    }

    // Re-chaîne : seq 1..n, prev = hash précédent, hash recalculé.
    let mut prev = String::new();
    for (i, e) in gardes.iter_mut().enumerate() {
        e.seq = (i as u64) + 1;
        e.prev = prev.clone();
        e.hash = compute_hash(e);
        prev = e.hash.clone();
    }

    // The `efface` event itself, dated, appended at the end of the new chain.
    let mut r = refs::gen_ref(RefKind::Evenement);
    while gardes.iter().any(|e| e.ref_ == r) {
        r = refs::gen_ref(RefKind::Evenement);
    }
    let ts = chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false);
    let mut ev = Event {
        ref_: r.clone(),
        seq: (gardes.len() as u64) + 1,
        ts,
        kind: "efface".to_string(),
        acteur: acteur.to_string(),
        objet: Some(c.valeur()),
        source: None,
        sujet: if let Cible::Sujet(s) = c {
            Some(s.clone())
        } else {
            None
        },
        payload: json!({
            "cible": c.genre(),
            "valeur": c.valeur(),
            "effaces": effaces,
            "le": crate::facts::today(),
        }),
        prev,
        hash: String::new(),
    };
    ev.hash = compute_hash(&ev);
    gardes.push(ev.clone());

    let mut out = String::new();
    for e in &gardes {
        out.push_str(&serde_json::to_string(e).map_err(|x| x.to_string())?);
        out.push('\n');
    }
    let tmp = j.path.with_extension("jsonl.tmp");
    fs::write(&tmp, out).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &j.path).map_err(|e| e.to_string())?;

    Ok(Rapport {
        effaces,
        restants: gardes.len() - 1,
        ev_ref: r,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Event;

    fn tmp(tag: &str) -> (Journal, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "anima-oubli-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        (Journal::in_home(&dir), dir)
    }

    fn seed(j: &Journal) -> (String, String) {
        let a = j
            .add(
                "fait_cree",
                "A-2",
                Some("F-AAAA1111"),
                Some("alpha"),
                None,
                json!({"texte": "un", "preuve": "etabli"}),
            )
            .unwrap();
        j.add(
            "fait_cree",
            "A-2",
            Some("F-BBBB2222"),
            Some("beta"),
            None,
            json!({"texte": "deux", "preuve": "etabli"}),
        )
        .unwrap();
        j.add(
            "fait_cree",
            "A-2",
            Some("F-CCCC3333"),
            Some("alpha"),
            None,
            json!({"texte": "trois", "preuve": "etabli"}),
        )
        .unwrap();
        (a.ref_, a.objet.unwrap())
    }

    #[test]
    fn oublie_a_fact_and_rechains() {
        let (j, _d) = tmp("ref");
        let (_eref, fref) = seed(&j);
        let ap = apercu(&j, &Cible::Ref(fref.clone())).unwrap();
        assert_eq!(ap.effaces, 1);
        let r = oublier(&j, &Cible::Ref(fref.clone()), "A-1").unwrap();
        assert_eq!(r.effaces, 1);
        assert_eq!(j.verify().unwrap(), 3); // 2 facts left + the efface event
        let evs: Vec<Event> = j.read_all().unwrap();
        assert!(!evs
            .iter()
            .any(|e| e.objet.as_deref() == Some(fref.as_str()) && e.kind != "efface"));
        let last = evs.last().unwrap();
        assert_eq!(last.kind, "efface");
        assert_eq!(last.objet.as_deref(), Some(fref.as_str()));
        assert_eq!(last.payload["effaces"], 1);
    }

    #[test]
    fn oublie_a_subject_keeps_the_rest() {
        let (j, _d) = tmp("sujet");
        seed(&j);
        let r = oublier(&j, &Cible::Sujet("alpha".into()), "A-1").unwrap();
        assert_eq!(r.effaces, 2);
        let evs = j.read_all().unwrap();
        assert!(!evs
            .iter()
            .any(|e| e.sujet.as_deref() == Some("alpha") && e.kind != "efface"));
        assert_eq!(j.verify().unwrap(), 2); // beta fact + efface
    }

    #[test]
    fn oublie_tout_empties_everything_but_the_mark() {
        let (j, _d) = tmp("tout");
        seed(&j);
        let r = oublier(&j, &Cible::Tout, "A-1").unwrap();
        assert_eq!(r.effaces, 3);
        let evs = j.read_all().unwrap();
        assert_eq!(evs.len(), 1);
        assert_eq!(evs[0].kind, "efface");
        assert_eq!(evs[0].seq, 1);
        assert_eq!(j.verify().unwrap(), 1);
    }

    #[test]
    fn nothing_to_erase_is_an_error() {
        let (j, _d) = tmp("vide");
        seed(&j);
        assert!(oublier(&j, &Cible::Ref("F-ZZZZ9999".into()), "A-1").is_err());
        assert!(j.verify().unwrap() >= 3);
    }
}
