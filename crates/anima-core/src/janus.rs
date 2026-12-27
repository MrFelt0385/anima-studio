//! Le point de Janus — la lecture arrière.
//!
//! ANIMA regarde en avant (le « prochain pas » d'un sujet). Janus regarde en arrière :
//! d'où vient un sujet, quel fait l'a ouvert, et la trace qui mène jusqu'à aujourd'hui.
//! Déterministe, sans LLM : on ne fait que relire le journal.

use crate::facts::{Fact, Facts, Statut};

#[derive(Debug, Clone)]
pub struct Janus {
    pub sujet: String,
    /// Le fait-pivot : le plus ancien fait vivant du sujet (celui qui l'a ouvert).
    pub pivot: Option<(String, String)>,
    /// La trace, du plus ancien au plus récent : (date, id, texte).
    pub trace: Vec<(String, String, String)>,
}

/// Le fait-pivot d'un sujet : le plus ancien fait encore vivant.
pub fn pivot<'a>(st: &'a Facts, sujet: &str) -> Option<&'a Fact> {
    st.facts
        .iter()
        .filter(|f| f.statut == Statut::Vive && f.sujet == sujet)
        .min_by(|a, b| {
            (a.valide_du.as_str(), a.id.as_str()).cmp(&(b.valide_du.as_str(), b.id.as_str()))
        })
}

/// Trace arrière complète : tous les faits vivants d'un sujet, du plus ancien au plus récent.
pub fn trace<'a>(st: &'a Facts, sujet: &str) -> Vec<&'a Fact> {
    let mut v: Vec<&Fact> = st
        .facts
        .iter()
        .filter(|f| f.statut == Statut::Vive && f.sujet == sujet)
        .collect();
    v.sort_by(|a, b| {
        (a.valide_du.as_str(), a.id.as_str()).cmp(&(b.valide_du.as_str(), b.id.as_str()))
    });
    v
}

/// Une entrée Janus par sujet (trié par le fait le plus récent, comme le wake).
pub fn par_sujet(st: &Facts, filtre: Option<&str>) -> Vec<Janus> {
    let mut sujets: Vec<String> = st
        .facts
        .iter()
        .filter(|f| f.statut == Statut::Vive)
        .filter(|f| filtre.map(|s| s == f.sujet).unwrap_or(true))
        .map(|f| f.sujet.clone())
        .collect();
    sujets.sort();
    sujets.dedup();
    let mut out: Vec<Janus> = sujets
        .into_iter()
        .map(|s| {
            let tr = trace(st, &s);
            let pivot = pivot(st, &s).map(|f| (f.id.clone(), f.valide_du.clone()));
            let trace = tr
                .iter()
                .map(|f| (f.valide_du.clone(), f.id.clone(), f.texte.clone()))
                .collect();
            Janus {
                sujet: s,
                pivot,
                trace,
            }
        })
        .collect();
    out.sort_by(|a, b| {
        let da = a.trace.last().map(|t| t.0.clone()).unwrap_or_default();
        let db = b.trace.last().map(|t| t.0.clone()).unwrap_or_default();
        db.cmp(&da)
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::{create, NewFact};
    use crate::journal::Journal;

    fn tmp_journal(tag: &str) -> Journal {
        let dir = std::env::temp_dir().join(format!(
            "anima-janus-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        Journal::in_home(&dir)
    }

    fn add(j: &Journal, sujet: &str, texte: &str, date: &str) -> String {
        let n = NewFact {
            sujet: sujet.into(),
            texte: texte.into(),
            valide_du: date.into(),
            ..Default::default()
        };
        create(j, &n).unwrap().0
    }

    #[test]
    fn pivot_est_le_plus_ancien_et_trace_chronologique() {
        let j = tmp_journal("trace");
        let c = add(&j, "anima", "Troisième fait.", "2026-12-22");
        let a = add(&j, "anima", "Le fait fondateur.", "2026-12-20");
        let b = add(&j, "anima", "Deuxième fait.", "2026-12-21");
        add(&j, "autre", "Hors sujet.", "2026-12-19");
        let st = Facts::from_events(&j.read_all().unwrap());
        let p = pivot(&st, "anima").unwrap();
        assert_eq!(p.id, a);
        let ids: Vec<&str> = trace(&st, "anima").iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, vec![a.as_str(), b.as_str(), c.as_str()]);
    }

    #[test]
    fn par_sujet_filtre_et_trie_par_recence() {
        let j = tmp_journal("filtre");
        add(&j, "alpha", "A1", "2026-12-20");
        add(&j, "beta", "B1", "2026-12-22");
        let st = Facts::from_events(&j.read_all().unwrap());
        let all = par_sujet(&st, None);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].sujet, "beta");
        let only = par_sujet(&st, Some("alpha"));
        assert_eq!(only.len(), 1);
        assert_eq!(only[0].trace.len(), 1);
    }
}
