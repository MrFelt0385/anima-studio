//! Calendrier — l'index des jours.
//!
//! Vue dérivée, recalculée depuis le journal (jamais une source de vérité) :
//! pour chaque jour touché, ce que le journal contient ce jour-là. Le
//! calendrier ne comprend pas la question — c'est le rôle de `temps` ; il donne
//! la structure : bornes, jours touchés, trous, comptages, et la grille d'un
//! mois pour l'écran.

use chrono::{Datelike, NaiveDate};
use std::collections::BTreeMap;

use crate::journal::Event;
use crate::lecture::lignes;
use crate::temps::jour_iso;

/// Un jour touché : ce que le journal y a déposé.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Jour {
    /// Jour absolu (jours depuis le 1970-01-01).
    pub j: i64,
    /// Date ISO, AAAA-MM-JJ.
    pub date: String,
    /// Faits vivants datés ce jour-là.
    pub faits: usize,
    /// Occurrences du registre datées ce jour-là.
    pub occurrences: usize,
    /// Sujets touchés ce jour-là (sans doublon, dans l'ordre d'arrivée).
    pub sujets: Vec<String>,
}

impl Jour {
    /// « 3 faits, 1 occurrence — sujets : x, y »
    pub fn resume(&self) -> String {
        let mut s = String::new();
        if self.faits > 0 {
            s.push_str(&format!("{} fait(s)", self.faits));
        }
        if self.occurrences > 0 {
            if !s.is_empty() {
                s.push_str(", ");
            }
            s.push_str(&format!("{} occurrence(s)", self.occurrences));
        }
        if self.sujets.is_empty() {
            s.push_str("—");
        } else {
            s.push_str(" — ");
            s.push_str(&self.sujets.join(", "));
        }
        s
    }
}

/// L'index des jours : seulement les jours touchés, du plus ancien au plus récent.
#[derive(Clone, Debug, Default)]
pub struct Calendrier {
    pub jours: BTreeMap<i64, Jour>,
}

impl Calendrier {
    /// Construit l'index depuis le journal.
    pub fn depuis(evs: &[Event]) -> Self {
        let mut jours: BTreeMap<i64, Jour> = BTreeMap::new();
        for l in lignes(evs) {
            let Some(j) = jour_iso(&l.date) else { continue };
            let e = jours.entry(j).or_insert_with(|| Jour {
                j,
                date: l.date.clone(),
                ..Default::default()
            });
            match l.genre {
                "fait" => e.faits += 1,
                "occurrence" => e.occurrences += 1,
                _ => {}
            }
            if !e.sujets.iter().any(|s| s == &l.sujet) {
                e.sujets.push(l.sujet.clone());
            }
        }
        Self { jours }
    }

    pub fn vide(&self) -> bool {
        self.jours.is_empty()
    }

    pub fn premier(&self) -> Option<i64> {
        self.jours.keys().next().copied()
    }

    pub fn dernier(&self) -> Option<i64> {
        self.jours.keys().next_back().copied()
    }

    /// Nombre de jours touchés.
    pub fn touches(&self) -> usize {
        self.jours.len()
    }

    /// Les jours touchés d'une fenêtre [du, au], bornes incluses.
    pub fn dans(&self, du: i64, au: i64) -> Vec<&Jour> {
        if du > au {
            return Vec::new();
        }
        self.jours.range(du..=au).map(|(_, v)| v).collect()
    }

    /// Nombre de jours sans rien dans la fenêtre [du, au].
    pub fn trous(&self, du: i64, au: i64) -> usize {
        if du > au {
            return 0;
        }
        let total = (au - du + 1) as usize;
        total.saturating_sub(self.dans(du, au).len())
    }

    /// Le dernier jour touché à cette date ou avant.
    pub fn dernier_avant(&self, j: i64) -> Option<&Jour> {
        self.jours.range(..=j).next_back().map(|(_, v)| v)
    }

    /// Le premier jour touché à cette date ou après.
    pub fn premier_apres(&self, j: i64) -> Option<&Jour> {
        self.jours.range(j..).next().map(|(_, v)| v)
    }

    /// Totaux : (jours touchés, faits, occurrences).
    pub fn totaux(&self) -> (usize, usize, usize) {
        let f: usize = self.jours.values().map(|j| j.faits).sum();
        let o: usize = self.jours.values().map(|j| j.occurrences).sum();
        (self.jours.len(), f, o)
    }

    /// Phrase de synthèse, lisible telle quelle.
    pub fn resume(&self) -> String {
        match (self.premier(), self.dernier()) {
            (Some(a), Some(b)) => {
                let (n, f, o) = self.totaux();
                let trous = self.trous(a, b);
                format!(
                    "{} jour(s) touché(s), {} fait(s), {} occurrence(s), du {} au {} ; {} jour(s) sans rien entre les deux.",
                    n,
                    f,
                    o,
                    date_de(a),
                    date_de(b),
                    trous
                )
            }
            _ => "calendrier vide".to_string(),
        }
    }

    /// La grille d'un mois pour l'écran : du 1er au dernier jour du mois,
    /// `Some(jour)` quand le jour a été touché, `None` sinon.
    pub fn grille_mois(&self, annee: i32, mois: u32) -> Vec<Option<Jour>> {
        let Some(debut) = NaiveDate::from_ymd_opt(annee, mois, 1) else {
            return Vec::new();
        };
        let mut grille = Vec::new();
        let mut d = debut;
        while d.month() == mois {
            let date = format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day());
            grille.push(jour_iso(&date).and_then(|j| self.jours.get(&j).cloned()));
            match d.succ_opt() {
                Some(x) => d = x,
                None => break,
            }
        }
        grille
    }
}

fn date_de(j: i64) -> String {
    crate::temps::date_iso(j).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Journal;
    use serde_json::json;
    use std::path::PathBuf;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "anima-calendrier-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn evs_deux_jours() -> Vec<Event> {
        let d = tmp("deux");
        let j = Journal::in_home(&d);
        j.add(
            "fait_cree",
            "A-2",
            Some("F-AAA"),
            Some("plantes"),
            None,
            json!({"texte":"acheté un sansevieria","valide_du":"2026-03-05"}),
        )
        .unwrap();
        j.add(
            "fait_cree",
            "A-2",
            Some("F-BBB"),
            Some("plantes"),
            None,
            json!({"texte":"acheté un peace lily","valide_du":"2026-03-20"}),
        )
        .unwrap();
        j.read_all().unwrap()
    }

    #[test]
    fn le_calendrier_compte_par_jour_et_voit_les_trous() {
        let cal = Calendrier::depuis(&evs_deux_jours());
        assert_eq!(cal.touches(), 2);
        assert_eq!(cal.premier(), jour_iso("2026-03-05"));
        assert_eq!(cal.dernier(), jour_iso("2026-03-20"));
        let du = jour_iso("2026-03-05").unwrap();
        let au = jour_iso("2026-03-20").unwrap();
        assert_eq!(cal.dans(du, au).len(), 2);
        assert_eq!(cal.trous(du, au), 14);
        let jour = cal.dans(du, du)[0];
        assert_eq!(jour.faits, 1);
        assert_eq!(jour.sujets, vec!["plantes".to_string()]);
        assert!(jour.resume().contains("1 fait(s)"));
    }

    #[test]
    fn dernier_avant_et_premier_apres() {
        let cal = Calendrier::depuis(&evs_deux_jours());
        let j10 = jour_iso("2026-03-10").unwrap();
        assert_eq!(cal.dernier_avant(j10).unwrap().date, "2026-03-05");
        assert_eq!(cal.premier_apres(j10).unwrap().date, "2026-03-20");
        assert_eq!(cal.dernier_avant(jour_iso("2026-03-04").unwrap()), None);
    }

    #[test]
    fn la_grille_du_mois_a_trente_et_un_jours() {
        let cal = Calendrier::depuis(&evs_deux_jours());
        let g = cal.grille_mois(2026, 3);
        assert_eq!(g.len(), 31);
        assert!(g[4].is_some(), "le 5 mars est touché");
        assert!(g[5].is_none(), "le 6 mars ne l'est pas");
        assert!(g[19].is_some(), "le 20 mars est touché");
        assert!(cal.grille_mois(2026, 2).len() == 28);
    }

    #[test]
    fn un_calendrier_vide_ne_casse_rien() {
        let cal = Calendrier::depuis(&[]);
        assert!(cal.vide());
        assert_eq!(cal.premier(), None);
        assert_eq!(cal.resume(), "calendrier vide");
        assert!(cal.dans(0, 10).is_empty());
        assert_eq!(cal.trous(0, 10), 11);
    }
}
