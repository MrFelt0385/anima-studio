//! Santé mémoire (vague 2, V2.5) — un rapport lisible, calculé sur les faits et les sujets.
//!
//! Ce qu'on cherche : les faits orphelins (sujet inconnu du vault), les faits contestés,
//! les échéances dépassées, les sujets sans activité depuis N jours, les sujets sans aucun
//! fait, et le compte par statut. Aucune écriture, aucun réseau, zéro LLM.
//!
//! Depuis le 26/12 (recherche dans docs/SANTE_MEMOIRE.md), le rapport porte aussi les
//! dimensions de la santé mémoire : fraîcheur (faits périmés), cohérence (doublons, chaînes
//! de supplantation), traçabilité (faits sans source) — et un indice unique : part des faits
//! vifs, sourcés et non contestés.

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

/// Mots porteurs d'un texte (4 lettres et plus, minuscules) — pour comparer deux faits.
fn mots(t: &str) -> Vec<String> {
    t.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4)
        .map(|w| w.to_string())
        .collect()
}

/// Deux textes de fait disent la même chose : jaccard des mots ≥ 0,8.
fn quasi_egaux(a: &str, b: &str) -> bool {
    let (ma, mb) = (mots(a), mots(b));
    if ma.is_empty() || mb.is_empty() {
        return false;
    }
    let sa: std::collections::HashSet<&String> = ma.iter().collect();
    let sb: std::collections::HashSet<&String> = mb.iter().collect();
    let inter = sa.intersection(&sb).count();
    let union = sa.union(&sb).count();
    union > 0 && inter * 10 >= union * 8
}

pub struct Sante {
    pub faits: usize,
    pub vives: usize,
    pub supplantees: usize,
    pub ecartees: usize,
    pub dormantes: usize,
    pub sujets: usize,
    pub orphelins: Vec<(String, String)>, // (id, sujet inconnu)
    pub contestes: Vec<String>,           // id
    pub echeances_depassees: Vec<(String, String)>, // (topic, date)
    pub sans_activite: Vec<(String, String)>, // (topic, last_touch)
    pub sans_fait: Vec<String>,           // topic
    pub perimes: Vec<String>,             // id — valide_jusqu_a < today
    pub sans_source: Vec<String>,         // id
    pub doublons: Vec<(String, String)>,  // (id1, id2) — même sujet, même texte
    pub chaines: usize,                   // faits supplantés par un autre (remplace_par)
    pub indice: u32,                      // % de faits VIFS sourcés, non contestés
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
            "perimes": self.perimes,
            "sans_source": self.sans_source,
            "doublons": self.doublons.iter().map(|(a, b)| json!({"a": a, "b": b})).collect::<Vec<_>>(),
            "chaines": self.chaines,
            "indice": self.indice,
            "seuil_jours": seuil_jours,
            "journal": journal,
        })
    }
}

pub fn rapport(facts: &Facts, sujets: &[Sujet], today: &str, seuil_jours: u32) -> Sante {
    let mut s = Sante {
        faits: facts.facts.len(),
        vives: 0,
        supplantees: 0,
        ecartees: 0,
        dormantes: 0,
        sujets: sujets.len(),
        orphelins: Vec::new(),
        contestes: Vec::new(),
        echeances_depassees: Vec::new(),
        sans_activite: Vec::new(),
        sans_fait: Vec::new(),
        perimes: Vec::new(),
        sans_source: Vec::new(),
        doublons: Vec::new(),
        chaines: 0,
        indice: 0,
    };
    let topics: Vec<&str> = sujets.iter().map(|x| x.topic.as_str()).collect();
    let mut faits_vifs: Vec<&crate::facts::Fact> = Vec::new();
    let mut sains = 0usize;
    for f in &facts.facts {
        match f.statut {
            Statut::Vive => {
                s.vives += 1;
                faits_vifs.push(f);
            }
            Statut::Supplantee => s.supplantees += 1,
            Statut::Ecartee => s.ecartees += 1,
            Statut::Dormante => s.dormantes += 1,
        }
        if !f.sujet.is_empty() && !topics.contains(&f.sujet.as_str()) {
            s.orphelins.push((f.id.clone(), f.sujet.clone()));
        }
        let conteste = !f.contestations.is_empty() || f.preuve == Preuve::Conteste;
        if conteste {
            s.contestes.push(f.id.clone());
        }
        if f.statut == Statut::Vive
            && !f.valide_jusqu_a.is_empty()
            && f.valide_jusqu_a.as_str() < today
        {
            s.perimes.push(f.id.clone());
        }
        if f.source.trim().is_empty() {
            s.sans_source.push(f.id.clone());
        }
        if !f.remplace_par.is_empty() {
            s.chaines += 1;
        }
        if f.statut == Statut::Vive && !conteste && !f.source.trim().is_empty() {
            sains += 1;
        }
    }
    // l'indice porte sur les faits VIVANTS : un fait supplanté ou écarté est de
    // l'historique sain, pas une maladie
    s.indice = (sains * 100)
        .checked_div(s.vives)
        .map(|x| x as u32)
        .unwrap_or(0);
    // doublons parmi les faits vifs, même sujet, texte quasi égal
    for i in 0..faits_vifs.len() {
        for j in (i + 1)..faits_vifs.len() {
            let (a, b) = (faits_vifs[i], faits_vifs[j]);
            if a.sujet == b.sujet && quasi_egaux(&a.texte, &b.texte) {
                s.doublons.push((a.id.clone(), b.id.clone()));
            }
        }
    }
    for x in sujets {
        if !x.echeance.is_empty() && x.echeance.as_str() < today {
            s.echeances_depassees
                .push((x.topic.clone(), x.echeance.clone()));
        }
        let ancien = match jours_depuis(&x.last_touch, today) {
            Some(d) => d >= seuil_jours as i64,
            None => true,
        };
        if ancien {
            s.sans_activite
                .push((x.topic.clone(), x.last_touch.clone()));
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
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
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
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        let j = Journal::in_home(&d);
        crate::arbitre::soumettre(
            &j,
            &NewFact {
                sujet: "alpha".into(),
                texte: "Le ciel est vert".into(),
                preuve: Preuve::Conteste,
                source: "s:t".into(),
                ..Default::default()
            },
        )
        .unwrap();
        let f = Facts::from_events(&j.read_all().unwrap());
        let s = rapport(&f, &[], "2026-12-25", 30);
        assert_eq!(s.contestes.len(), 1);
    }

    #[test]
    fn doublons_et_indice() {
        let facts = facts_de(&[
            (
                "a",
                "alpha",
                "Le vélo de randonnée s'appelle Barnabé et dort dans l'atelier",
            ),
            (
                "b",
                "alpha",
                "Le vélo de randonnée s'appelle Barnabé, il dort dans l'atelier",
            ),
            (
                "c",
                "beta",
                "Les clés de l'atelier sont chez la voisine Marie-Noëlle",
            ),
        ]);
        let s = rapport(&facts, &[], "2026-12-25", 30);
        assert_eq!(s.doublons.len(), 1, "a et b disent la même chose");
        assert_eq!(s.chaines, 0);
        assert_eq!(s.indice, 100, "trois faits vifs, sourcés, non contestés");
    }
    #[test]
    fn un_fait_ecarte_ne_pese_pas_sur_l_indice() {
        let d = std::env::temp_dir().join(format!(
            "anima-sante3-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        let j = Journal::in_home(&d);
        for t in [
            "Le premier fait est vrai",
            "Le second fait est mort et enterre",
        ] {
            crate::arbitre::soumettre(
                &j,
                &NewFact {
                    sujet: "alpha".into(),
                    texte: t.into(),
                    preuve: Preuve::Rapporte,
                    source: "s:t".into(),
                    ..Default::default()
                },
            )
            .unwrap();
        }
        let fs = Facts::from_events(&j.read_all().unwrap());
        let mort = fs
            .facts
            .iter()
            .find(|f| f.texte.contains("mort"))
            .unwrap()
            .id
            .clone();
        crate::facts::ecarter(&j, &mort, "test", "A-2").unwrap();
        let apres = Facts::from_events(&j.read_all().unwrap());
        let s = rapport(&apres, &[], "2026-12-25", 30);
        assert_eq!(s.vives, 1);
        assert_eq!(s.ecartees, 1);
        assert_eq!(
            s.indice, 100,
            "un fait ecarte est de l'historique, pas une maladie"
        );
    }
}
