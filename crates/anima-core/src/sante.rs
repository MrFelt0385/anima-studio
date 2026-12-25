//! Santé mémoire (vague 2, V2.5) — un rapport lisible, calculé sur les faits et les sujets.
//!
//! Ce qu'on cherche : les faits orphelins (sujet inconnu du vault), les faits contestés,
//! les échéances dépassées, les sujets sans activité depuis N jours, les sujets sans aucun
//! fait, et le compte par statut. Aucune écriture, aucun réseau, zéro LLM.

use serde_json::{json, Value};

use crate::facts::{Facts, Preuve, Statut};
use crate::sujets::Sujet;

pub fn aujourd_hui() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn jours_depuis(date: &str, today: &str) -> Option<i64> {
    let a = chrono::NaiveDate::parse_from_str(date.get(..10)?, "%Y-%m-%d").ok()?;
    let b = chrono::NaiveDate::parse_from_str(today.get(..10)?, "%Y-%m-%d").ok()?;
    Some((b - a).num_days())
}

pub struct Sante {
    pub faits: usize,
    pub vives: usize,
    pub supplantees: usize,
    pub ecartees: usize,
    pub dormantes: usize,
    pub sujets: usize,
    pub orphelins: Vec<(String, String)>,      // (id, sujet inconnu)
    pub contestes: Vec<String>,                // id
    pub echeances_depassees: Vec<(String, String)>, // (topic, date)
    pub sans_activite: Vec<(String, String)>,  // (topic, last_touch)
    pub sans_fait: Vec<String>,                // topic
}

impl Sante {
    pub fn to_json(&self, seuil_jours: u32, journal: &str) -> Value {
        json!({
            "faits": self.faits, "vives": self.vives, "supplantees": self.supplantees,
            "ecartees": self.ecartees, "dormantes": self.dormantes, "sujets": self.sujets,
            "orphelins": self.orphelins.iter().map(|(id, s)| json!({"id": id, "sujet": s})).collect::<Vec<_>>(),
            "contestes": self.contestes,
            "echeances_depassees": self.echeances_depassees.iter().map(|(t, d)| json!({"topic": t, "date": d})).collect::<Vec<_>>(),
            "sujets_sans_activite": self.sans_activite.iter().map(|(t, d)| json!({"topic": t, "last_touch": d})).collect::<Vec<_>>(),
            "sujets_sans_fait": self.sans_fait,
            "seuil_jours": seuil_jours,
            "journal": journal,
        })
    }
}

pub fn rapport(facts: &Facts, sujets: &[Sujet], today: &str, seuil_jours: u32) -> Sante {
    let mut s = Sante {
        faits: facts.facts.len(),
        vives: 0, supplantees: 0, ecartees: 0, dormantes: 0,
        sujets: sujets.len(),
        orphelins: Vec::new(), contestes: Vec::new(), echeances_depassees: Vec::new(),
        sans_activite: Vec::new(), sans_fait: Vec::new(),
    };
    let topics: Vec<&str> = sujets.iter().map(|x| x.topic.as_str()).collect();
    for f in &facts.facts {
        match f.statut {
            Statut::Vive => s.vives += 1,
            Statut::Supplantee => s.supplantees += 1,
            Statut::Ecartee => s.ecartees += 1,
            Statut::Dormante => s.dormantes += 1,
        }
        if !f.sujet.is_empty() && !topics.contains(&f.sujet.as_str()) {
            s.orphelins.push((f.id.clone(), f.sujet.clone()));
        }
        if !f.contestations.is_empty() || f.preuve == Preuve::Conteste {
            s.contestes.push(f.id.clone());
        }
    }
    for x in sujets {
        if !x.echeance.is_empty() && x.echeance.as_str() < today {
            s.echeances_depassees.push((x.topic.clone(), x.echeance.clone()));
        }
        let ancien = match jours_depuis(&x.last_touch, today) {
            Some(d) => d >= seuil_jours as i64,
            None => true,
        };
        if ancien {
            s.sans_activite.push((x.topic.clone(), x.last_touch.clone()));
        }
        if !facts.facts.iter().any(|f| f.sujet == x.topic) {
            s.sans_fait.push(x.topic.clone());
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::NewFact;
    use crate::journal::Journal;

    fn suj(topic: &str, echeance: &str, last_touch: &str) -> Sujet {
        Sujet {
            topic: topic.to_string(),
            echeance: echeance.to_string(),
            last_touch: last_touch.to_string(),
            ..Default::default()
        }
    }

    fn facts_de(evs: &[(&str, &str, &str)]) -> Facts {
        // (id, sujet, texte) → journal jetable
        let d = std::env::temp_dir().join(format!(
            "anima-sante-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        let j = Journal::in_home(&d);
        for (_id, sujet, texte) in evs {
            let _ = crate::arbitre::soumettre(
                &j,
                &NewFact {
                    sujet: sujet.to_string(),
                    texte: texte.to_string(),
                    preuve: Preuve::Rapporte,
                    source: "s:test".into(),
                    ..Default::default()
                },
            );
        }
        Facts::from_events(&j.read_all().unwrap_or_default())
    }

    #[test]
    fn detecte_orphelins_contestes_echeances_et_inactivite() {
        let facts = facts_de(&[
            ("x", "alpha", "Le chat dort"),
            ("y", "fantome", "Un fait sans sujet"),
        ]);
        let sujets = vec![
            suj("alpha", "2020-01-01", "2026-12-24"),
            suj("beta", "", "2020-01-01"),
        ];
        let s = rapport(&facts, &sujets, "2026-12-25", 30);
        assert_eq!(s.faits, 2);
        assert_eq!(s.orphelins.len(), 1);
        assert_eq!(s.orphelins[0].1, "fantome");
        assert_eq!(s.echeances_depassees.len(), 1);
        assert_eq!(s.echeances_depassees[0].0, "alpha");
        assert_eq!(s.sans_activite.len(), 1);
        assert_eq!(s.sans_activite[0].0, "beta");
        assert_eq!(s.sans_fait, vec!["beta".to_string()]);
    }

    #[test]
    fn un_fait_conteste_est_signale() {
        let d = std::env::temp_dir().join(format!(
            "anima-sante2-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        let j = Journal::in_home(&d);
        crate::arbitre::soumettre(
            &j,
            &NewFact { sujet: "alpha".into(), texte: "Le ciel est vert".into(), preuve: Preuve::Conteste, source: "s:t".into(), ..Default::default() },
        ).unwrap();
        let f = Facts::from_events(&j.read_all().unwrap());
        let s = rapport(&f, &[], "2026-12-25", 30);
        assert_eq!(s.contestes.len(), 1);
    }
}
