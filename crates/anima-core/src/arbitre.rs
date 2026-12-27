//! L1 — arbiter before writing (separate check), L2 — dead references, L3 — counter.
//!
//! No fact enters without going through `soumettre`: if the arbiter refuses, an `echec`
//! event is journaled (reason + rule) — refusal is a first-class answer, and it is counted.

use crate::facts::{self, date_ok, Facts, NewFact, Statut};
use crate::journal::{Event, Journal};
use serde_json::json;
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Accepte,
    Refuse { regle: &'static str, raison: String },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Issue {
    Cree(String),
    DejaPresent(String),
    Refuse(String),
}

fn tokens(s: &str) -> HashSet<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.chars().count() >= 3)
        .map(String::from)
        .collect()
}

fn nombres(s: &str) -> HashSet<String> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|t| !t.is_empty())
        .map(String::from)
        .collect()
}

/// Invalid quoted date in the text (e.g. 31/02/1990).
pub fn date_invalide_dans(texte: &str) -> Option<String> {
    for raw in texte.split(|c: char| !(c.is_ascii_digit() || c == '/' || c == '-' || c == '.')) {
        let raw = raw.trim_matches(|c: char| c == '/' || c == '-' || c == '.');
        let parts: Vec<&str> = raw.split(['/', '-', '.']).collect();
        if parts.len() == 3 && parts[0].len() <= 2 && parts[1].len() <= 2 && parts[2].len() == 4 {
            if let (Ok(d), Ok(m), Ok(y)) = (
                parts[0].parse::<u32>(),
                parts[1].parse::<u32>(),
                parts[2].parse::<i32>(),
            ) {
                if chrono::NaiveDate::from_ymd_opt(y, m, d).is_none() {
                    return Some(raw.to_string());
                }
            }
        }
    }
    None
}

/// Looks for a living fact on the same topic, more recent or same date, very close in words
/// but with different numbers → likely contradiction.
/// Cache des jetons par fait : un rebuild en lot ne tokenise chaque fait qu'une fois
/// (sinon la comparaison de contradiction est en O(n²) de tokenisation).
pub type CacheTokens = std::collections::HashMap<String, std::collections::HashSet<String>>;

pub fn contradiction(st: &Facts, sujet: &str, texte: &str, date: &str) -> Option<String> {
    contradiction_avec_cache(st, sujet, texte, date, &mut CacheTokens::new())
}

pub fn contradiction_avec_cache(
    st: &Facts,
    sujet: &str,
    texte: &str,
    date: &str,
    cache: &mut CacheTokens,
) -> Option<String> {
    let tc = tokens(texte);
    if tc.is_empty() {
        return None;
    }
    for f in st
        .facts
        .iter()
        .filter(|f| f.sujet == sujet && f.statut == Statut::Vive)
    {
        if f.valide_du.as_str() < date {
            continue; // older fact: it is not the one contradicting
        }
        let tf = cache
            .entry(f.id.clone())
            .or_insert_with(|| tokens(&f.texte));
        let inter = tc.intersection(tf).count() as f64;
        let union = (tc.len() + tf.len()) as f64 - inter;
        let jac = if union > 0.0 { inter / union } else { 0.0 };
        if jac >= 0.45 {
            let nc = nombres(texte);
            let nf = nombres(&f.texte);
            if nc != nf {
                return Some(f.id.clone());
            }
        }
    }
    None
}

/// The arbiter: decides whether a candidate fact may enter the journal.
pub fn arbitrer(nf: &NewFact, st: &Facts, today: &str) -> Verdict {
    arbitrer_avec_cache(nf, st, today, &mut CacheTokens::new())
}

/// Même arbitre, avec le cache des jetons (lot).
pub fn arbitrer_avec_cache(
    nf: &NewFact,
    st: &Facts,
    today: &str,
    cache: &mut CacheTokens,
) -> Verdict {
    if nf.sujet.trim().is_empty() || nf.texte.trim().is_empty() {
        return Verdict::Refuse {
            regle: "champs_vides",
            raison: "sujet et texte obligatoires".into(),
        };
    }
    let vd = if nf.valide_du.trim().is_empty() {
        today
    } else {
        nf.valide_du.trim()
    };
    if !date_ok(vd) {
        return Verdict::Refuse {
            regle: "date_invalide",
            raison: format!("date invalide : {vd}"),
        };
    }
    if vd > today {
        return Verdict::Refuse {
            regle: "date_future",
            raison: format!("date dans le futur : {vd}"),
        };
    }
    if let Some(d) = date_invalide_dans(&nf.texte) {
        return Verdict::Refuse {
            regle: "date_texte",
            raison: format!("date impossible dans le texte : {d}"),
        };
    }
    if !nf.remplace.is_empty() {
        match st.get(&nf.remplace) {
            None => {
                return Verdict::Refuse {
                    regle: "cible_inconnue",
                    raison: format!("cible inconnue : {}", nf.remplace),
                }
            }
            Some(old) => {
                if old.sujet != nf.sujet {
                    return Verdict::Refuse {
                        regle: "cible_sujet",
                        raison: format!("sujets différents : {} ≠ {}", old.sujet, nf.sujet),
                    };
                }
                if old.statut != Statut::Vive {
                    return Verdict::Refuse {
                        regle: "cible_close",
                        raison: format!("{} n'est plus vive ({})", old.id, old.statut.as_str()),
                    };
                }
                if vd < old.valide_du.as_str() {
                    return Verdict::Refuse {
                        regle: "ordre_dates",
                        raison: format!("plus ancien ({vd}) que l'ancien fait ({})", old.valide_du),
                    };
                }
            }
        }
    } else if let Some(id) = contradiction_avec_cache(st, &nf.sujet, &nf.texte, vd, cache) {
        return Verdict::Refuse {
            regle: "contradiction_recente",
            raison: format!("contredit un fait plus récent : {id}"),
        };
    }
    let support =
        !nf.source.trim().is_empty() || !nf.origines.is_empty() || !nf.vu || nf.acteur == "A-1";
    if !support {
        return Verdict::Refuse {
            regle: "sans_support",
            raison: "ni source ni origine (et pas assertion de A-1)".into(),
        };
    }
    Verdict::Accepte
}

/// Submits a candidate fact: arbitrate → write (fait_cree + possible fait_supplante) or refuse (echec).
pub fn soumettre(j: &Journal, nf: &NewFact) -> Result<Issue, String> {
    let evs = j.read_all().map_err(|e| e.to_string())?;
    let st = Facts::from_events(&evs);
    // Dedup: same topic + normalized text → already present
    for f in &st.facts {
        if f.sujet == nf.sujet.trim() && facts::norm(&f.texte) == facts::norm(&nf.texte) {
            return Ok(Issue::DejaPresent(f.id.clone()));
        }
    }
    let today = facts::today();
    match arbitrer(nf, &st, &today) {
        Verdict::Accepte => {
            let (id, created) = facts::create(j, nf)?;
            if created {
                Ok(Issue::Cree(id))
            } else {
                Ok(Issue::DejaPresent(id))
            }
        }
        Verdict::Refuse { regle, raison } => {
            j.add(
                "echec",
                &nf.acteur,
                None,
                Some(&nf.sujet),
                None,
                json!({"regle": regle, "raison": raison, "texte": nf.texte}),
            )
            .map_err(|e| e.to_string())?;
            Ok(Issue::Refuse(format!("{regle} — {raison}")))
        }
    }
}

/// Comme `soumettre`, mais sur un tampon d'événements déjà relu : le journal n'est pas
/// relu à chaque fait (rebuilds en lot). Le tampon reçoit les événements écrits.
pub fn soumettre_en_lot(
    j: &Journal,
    nf: &NewFact,
    evs: &mut Vec<Event>,
    cache: &mut CacheTokens,
) -> Result<Issue, String> {
    let st = Facts::from_events(evs);
    for f in &st.facts {
        if f.sujet == nf.sujet.trim() && facts::norm(&f.texte) == facts::norm(&nf.texte) {
            return Ok(Issue::DejaPresent(f.id.clone()));
        }
    }
    let today = facts::today();
    match arbitrer_avec_cache(nf, &st, &today, cache) {
        Verdict::Accepte => {
            let (id, created) = facts::create_sur(j, nf, evs, &st)?;
            if created {
                Ok(Issue::Cree(id))
            } else {
                Ok(Issue::DejaPresent(id))
            }
        }
        Verdict::Refuse { regle, raison } => {
            let ev = j
                .add(
                    "echec",
                    &nf.acteur,
                    None,
                    Some(&nf.sujet),
                    None,
                    json!({"regle": regle, "raison": raison, "texte": nf.texte}),
                )
                .map_err(|e| e.to_string())?;
            evs.push(ev);
            Ok(Issue::Refuse(format!("{regle} — {raison}")))
        }
    }
}

/// L2 — dead references: a fact pointing to a vanished target.
pub fn refs_mortes(st: &Facts) -> Vec<String> {
    let mut out = Vec::new();
    for f in &st.facts {
        if !f.remplace.is_empty() && st.get(&f.remplace).is_none() {
            out.push(format!(
                "{} : référence morte — remplace {} inconnu",
                f.id, f.remplace
            ));
        }
        if !f.remplace_par.is_empty() && st.get(&f.remplace_par).is_none() {
            out.push(format!(
                "{} : référence morte — remplace_par {} inconnu",
                f.id, f.remplace_par
            ));
        }
    }
    out
}

/// L3 — counter: candidates = written + refused (+ gap, which must stay at zero).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Compteur {
    pub candidats: usize,
    pub ecrits: usize,
    pub refuses: usize,
    pub ecarts: usize,
}

pub fn compteur(evs: &[Event]) -> Compteur {
    let mut c = Compteur::default();
    for e in evs {
        match e.kind.as_str() {
            "fait_cree" => {
                c.candidats += 1;
                c.ecrits += 1;
            }
            "echec" => {
                c.candidats += 1;
                c.refuses += 1;
            }
            _ => {}
        }
    }
    c.ecarts = c.candidats.saturating_sub(c.ecrits + c.refuses);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_journal(tag: &str) -> Journal {
        let dir = std::env::temp_dir().join(format!(
            "anima-arb-{}-{}-{}",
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

    fn nf(sujet: &str, texte: &str) -> NewFact {
        NewFact {
            sujet: sujet.into(),
            texte: texte.into(),
            source: "s:test".into(),
            ..Default::default()
        }
    }

    #[test]
    fn accepts_supported_fact_and_journals_it() {
        let j = tmp_journal("accepte");
        let r = soumettre(&j, &nf("bf3", "Le cockpit Bf3 tourne sur le port 3001.")).unwrap();
        assert!(matches!(r, Issue::Cree(_)), "{r:?}");
        let c = compteur(&j.read_all().unwrap());
        assert_eq!((c.candidats, c.ecrits, c.refuses, c.ecarts), (1, 1, 0, 0));
    }

    #[test]
    fn refuses_without_support_and_counts_refusal() {
        let j = tmp_journal("support");
        let mut n = nf("demo", "Le certificat est financé par la région.");
        n.source = String::new();
        let r = soumettre(&j, &n).unwrap();
        assert!(
            matches!(&r, Issue::Refuse(m) if m.contains("sans_support")),
            "{r:?}"
        );
        let evs = j.read_all().unwrap();
        assert_eq!(evs.len(), 1);
        assert_eq!(evs[0].kind, "echec");
        assert_eq!(evs[0].payload["regle"], "sans_support");
        let c = compteur(&evs);
        assert_eq!((c.candidats, c.ecrits, c.refuses, c.ecarts), (1, 0, 1, 0));
    }

    #[test]
    fn human_assertion_needs_no_source() {
        let j = tmp_journal("a1");
        let mut n = nf("demo", "L'humain a demandé une chose.");
        n.source = String::new();
        n.acteur = "A-1".into();
        let r = soumettre(&j, &n).unwrap();
        assert!(matches!(r, Issue::Cree(_)), "{r:?}");
    }

    #[test]
    fn refuses_impossible_date_in_text() {
        let j = tmp_journal("datetxt");
        let r = soumettre(&j, &nf("demo", "Le candidat est né le 31/02/1990.")).unwrap();
        assert!(
            matches!(&r, Issue::Refuse(m) if m.contains("date_texte")),
            "{r:?}"
        );
    }

    #[test]
    fn refuses_future_or_invalid_valide_date() {
        let j = tmp_journal("datef");
        let mut n = nf("demo", "Un fait daté trop loin.");
        n.valide_du = "2099-01-01".into();
        assert!(
            matches!(soumettre(&j, &n).unwrap(), Issue::Refuse(m) if m.contains("date_future"))
        );
        let mut n2 = nf("demo", "Un fait mal daté.");
        n2.valide_du = "2026-13-99".into();
        assert!(
            matches!(soumettre(&j, &n2).unwrap(), Issue::Refuse(m) if m.contains("date_invalide"))
        );
    }

    #[test]
    fn refuses_contradiction_with_recent_fact() {
        let j = tmp_journal("contra");
        soumettre(&j, &nf("bf3", "Le cockpit Bf3 tourne sur le port 3001.")).unwrap();
        let r = soumettre(&j, &nf("bf3", "Le cockpit Bf3 tourne sur le port 3000.")).unwrap();
        assert!(
            matches!(&r, Issue::Refuse(m) if m.contains("contradiction_recente")),
            "{r:?}"
        );
        // refusals/writes: 1 write + 1 refusal
        let c = compteur(&j.read_all().unwrap());
        assert_eq!((c.ecrits, c.refuses, c.ecarts), (1, 1, 0));
    }

    #[test]
    fn refuses_unknown_target_and_closed_target() {
        let j = tmp_journal("cible");
        let mut n = nf("demo", "Un fait.");
        n.remplace = "F-00000000".into();
        assert!(
            matches!(soumettre(&j, &n).unwrap(), Issue::Refuse(m) if m.contains("cible_inconnue"))
        );
        let id = match soumettre(
            &j,
            &nf("demo", "Le déploiement est fixé au 15 janvier 2027."),
        )
        .unwrap()
        {
            Issue::Cree(i) => i,
            _ => panic!(),
        };
        let mut n2 = nf("demo", "Le déploiement est reporté au 22 janvier 2027.");
        n2.remplace = id.clone();
        soumettre(&j, &n2).unwrap();
        // re-supersedes the old one (already superseded) → cible_close
        let mut n3 = nf("demo", "Le déploiement est reporté au 25 janvier 2027.");
        n3.remplace = id;
        assert!(
            matches!(soumettre(&j, &n3).unwrap(), Issue::Refuse(m) if m.contains("cible_close"))
        );
    }

    #[test]
    fn dedup_returns_deja_present_not_a_refusal() {
        let j = tmp_journal("dedup");
        soumettre(
            &j,
            &nf("demo", "Le déploiement est fixé au 15 janvier 2027."),
        )
        .unwrap();
        let r = soumettre(
            &j,
            &nf("demo", "  le déploiement est fixé au 15 janvier 2027. "),
        )
        .unwrap();
        assert!(matches!(r, Issue::DejaPresent(_)), "{r:?}");
        let evs = j.read_all().unwrap();
        assert_eq!(evs.len(), 1); // no echec event
    }

    #[test]
    fn dead_reference_detected() {
        let j = tmp_journal("dead");
        let id = match soumettre(&j, &nf("demo", "Un fait normal.")).unwrap() {
            Issue::Cree(i) => i,
            _ => panic!(),
        };
        // forged event: supersedes to an unknown target
        j.add(
            "fait_supplante",
            "A-2",
            Some(&id),
            Some("demo"),
            None,
            json!({"par": "F-ZZZZZZZZ", "le": "2026-12-22"}),
        )
        .unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let m = refs_mortes(&st);
        assert!(m.iter().any(|x| x.contains("référence morte")), "{m:?}");
    }
}
