//! Registre des occurrences (vague 3, V3.1) — la liste datée de ce qui s'est passé.
//!
//! Une occurrence = quand | sujet | quoi | statut (`fait` / `plan`) | citation | source.
//! Le journal est la vérité (événement `occurrence_cree`) ; le registre est un index
//! reconstruit à la demande. Le code filtre par sujet et par plage de dates, compte,
//! et rend la liste que le lecteur recopie — le modèle ne compte plus de tête.
//!
//! Règle : la date est la date où la chose est arrivée (résolue à l'ingestion), pas la
//! date de la conversation qui l'a racontée.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::journal::{Event, Journal};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Occurrence {
    /// Référence de l'événement journal qui porte l'occurrence (E-…).
    #[serde(rename = "ref")]
    pub repere: String,
    /// Date où la chose est arrivée, ISO `AAAA-MM-JJ`.
    pub date: String,
    pub sujet: String,
    pub quoi: String,
    /// `fait` (c'est arrivé) ou `plan` (c'est prévu).
    pub statut: String,
    pub citation: String,
    pub source: String,
    /// Espace de rangement (vide ou `partage` = public, `perso:<acteur>` = privé).
    #[serde(default)]
    pub espace: String,
}

#[derive(Clone, Debug, Default)]
pub struct Filtre {
    pub sujet: Option<String>,
    pub du: Option<String>,
    pub au: Option<String>,
    pub statut: Option<String>,
}

impl Filtre {
    pub fn garde(&self, o: &Occurrence) -> bool {
        if let Some(s) = &self.sujet {
            if !o.sujet.to_lowercase().contains(&s.to_lowercase()) {
                return false;
            }
        }
        if let Some(d) = &self.du {
            if o.date.as_str() < d.as_str() {
                return false;
            }
        }
        if let Some(d) = &self.au {
            if o.date.as_str() > d.as_str() {
                return false;
            }
        }
        if let Some(s) = &self.statut {
            if !o.statut.eq_ignore_ascii_case(s) {
                return false;
            }
        }
        true
    }
}

#[derive(Debug, Default, Serialize)]
pub struct Registre {
    pub occurrences: Vec<Occurrence>,
    pub problems: Vec<String>,
}

impl Registre {
    /// Reconstruit le registre depuis le journal. Trié par date puis par seq du journal.
    pub fn from_events(evs: &[Event]) -> Registre {
        let mut out = Registre::default();
        for ev in evs {
            if ev.kind != "occurrence_cree" {
                continue;
            }
            let p = &ev.payload;
            let date = p
                .get("date")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if !crate::facts::date_ok(&date) {
                out.problems
                    .push(format!("{} : date invalide « {date} »", ev.ref_));
                continue;
            }
            out.occurrences.push(Occurrence {
                repere: ev.ref_.clone(),
                date,
                sujet: p
                    .get("sujet")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                quoi: p
                    .get("quoi")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                statut: p
                    .get("statut")
                    .and_then(Value::as_str)
                    .unwrap_or("fait")
                    .to_string(),
                citation: p
                    .get("citation")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                source: p
                    .get("source")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                espace: p
                    .get("espace")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            });
        }
        out.occurrences
            .sort_by(|a, b| a.date.cmp(&b.date).then(a.repere.cmp(&b.repere)));
        out
    }

    /// Le registre tel que `lecteur` a le droit de le voir (même règle que `Facts::pour`).
    pub fn from_events_pour(
        evs: &[Event],
        reg: &crate::acteurs::Registre,
        lecteur: &str,
    ) -> Registre {
        let mut r = Registre::from_events(evs);
        r.occurrences.retain(|o| reg.voit(lecteur, &o.espace));
        r
    }

    pub fn filtrer(&self, f: &Filtre) -> Vec<&Occurrence> {
        self.occurrences.iter().filter(|o| f.garde(o)).collect()
    }

    pub fn compter(&self, f: &Filtre) -> usize {
        self.filtrer(f).len()
    }

    pub fn to_json(&self) -> Value {
        json!({
            "count": self.occurrences.len(),
            "occurrences": self.occurrences,
            "problems": self.problems,
        })
    }
}

/// Ajoute une occurrence au journal. Refuse une date qui n'existe pas.
pub fn ajouter(
    j: &Journal,
    date: &str,
    sujet: &str,
    quoi: &str,
    statut: &str,
    citation: &str,
    source: &str,
) -> Result<Event, String> {
    ajouter_dans(j, date, sujet, quoi, statut, citation, source, "")
}

/// Idem, en rangeant l'occurrence dans un espace (`""` ou `partage` = public,
/// `perso:<acteur>` = privé de cet acteur).
#[allow(clippy::too_many_arguments)]
pub fn ajouter_dans(
    j: &Journal,
    date: &str,
    sujet: &str,
    quoi: &str,
    statut: &str,
    citation: &str,
    source: &str,
    espace: &str,
) -> Result<Event, String> {
    if !crate::facts::date_ok(date) {
        return Err(format!("date invalide « {date} » — attendu AAAA-MM-JJ"));
    }
    if sujet.trim().is_empty() || quoi.trim().is_empty() {
        return Err("sujet et quoi sont obligatoires".to_string());
    }
    let statut = match statut {
        "" => "fait",
        s if s.eq_ignore_ascii_case("fait") => "fait",
        s if s.eq_ignore_ascii_case("plan") => "plan",
        s => return Err(format!("statut « {s} » — attendu fait ou plan")),
    };
    // La même occurrence (date, quoi) n'entre qu'une fois : les lots d'ingestion
    // incrémentale peuvent se recouper, le moteur tranche (pas l'agent).
    let quoi_norm = quoi.trim().to_lowercase();
    if let Ok(evs) = j.read_all() {
        let deja = evs.iter().any(|e| {
            e.kind == "occurrence_cree"
                && e.payload.get("date").and_then(|x| x.as_str()) == Some(date)
                && e.payload
                    .get("quoi")
                    .and_then(|x| x.as_str())
                    .map(|x| x.trim().to_lowercase())
                    .as_deref()
                    == Some(quoi_norm.as_str())
        });
        if deja {
            return Err(format!(
                "doublon — occurrence déjà au journal ({date}, « {} »)",
                quoi.trim()
            ));
        }
    }
    j.add(
        "occurrence_cree",
        "A-2",
        None,
        Some(sujet),
        None,
        json!({
            "date": date,
            "sujet": sujet,
            "quoi": quoi,
            "statut": statut,
            "citation": citation,
            "source": source,
            "espace": espace,
        }),
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!(
            "anima-registre-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn le_registre_compte_et_filtre_par_date_et_sujet() {
        let d = tmp("base");
        let j = Journal::in_home(&d);
        ajouter(
            &j,
            "2026-03-05",
            "plantes",
            "bought a snake plant",
            "fait",
            "I got a snake plant",
            "s1",
        )
        .unwrap();
        ajouter(
            &j,
            "2026-03-20",
            "plantes",
            "bought a peace lily",
            "fait",
            "a peace lily",
            "s2",
        )
        .unwrap();
        ajouter(
            &j,
            "2026-03-28",
            "plantes",
            "repot the basil",
            "plan",
            "I'll repot it",
            "s3",
        )
        .unwrap();
        ajouter(
            &j,
            "2026-02-01",
            "projets",
            "started redoing the bathroom",
            "fait",
            "bathroom redo",
            "s4",
        )
        .unwrap();

        let evs = j.read_all().unwrap();
        let reg = Registre::from_events(&evs);
        assert_eq!(reg.occurrences.len(), 4);
        assert_eq!(reg.occurrences[0].date, "2026-02-01");

        let f = Filtre {
            sujet: Some("plantes".into()),
            ..Default::default()
        };
        assert_eq!(reg.compter(&f), 3);
        let f = Filtre {
            sujet: Some("plantes".into()),
            du: Some("2026-03-01".into()),
            au: Some("2026-03-15".into()),
            ..Default::default()
        };
        assert_eq!(reg.compter(&f), 1);
        let f = Filtre {
            statut: Some("plan".into()),
            ..Default::default()
        };
        assert_eq!(reg.compter(&f), 1);
    }

    #[test]
    fn doublon_date_quoi_refuse() {
        let d = tmp("doublon");
        let j = Journal::in_home(&d);
        ajouter(
            &j,
            "2026-03-05",
            "plantes",
            "bought a snake plant",
            "fait",
            "c1",
            "s1",
        )
        .unwrap();
        // même date + même quoi, à la casse et aux espaces près → refusé
        assert!(ajouter(
            &j,
            "2026-03-05",
            "plantes",
            "  Bought a snake plant ",
            "fait",
            "c2",
            "s2"
        )
        .is_err());
        // même quoi, autre date → accepté
        assert!(ajouter(
            &j,
            "2026-03-06",
            "plantes",
            "bought a snake plant",
            "fait",
            "c3",
            "s3"
        )
        .is_ok());
        assert_eq!(j.read_all().unwrap().len(), 2);
    }

    #[test]
    fn date_invalide_refusee() {
        let d = tmp("date");
        let j = Journal::in_home(&d);
        assert!(ajouter(&j, "2026-02-30", "x", "y", "fait", "", "").is_err());
        assert!(ajouter(&j, "2026-01-10", "", "y", "fait", "", "").is_err());
        assert!(ajouter(&j, "2026-01-10", "x", "y", "peut-etre", "", "").is_err());
        assert!(j.read_all().unwrap().is_empty());
    }

    #[test]
    fn une_occurrence_privee_ne_se_voit_que_par_son_acteur() {
        let d = std::env::temp_dir().join(format!("anima-reg-esp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let j = Journal::in_home(&d);
        ajouter(
            &j,
            "2026-01-05",
            "jardin",
            "tondeuse achetée",
            "fait",
            "",
            "",
        )
        .unwrap();
        ajouter_dans(
            &j,
            "2026-01-06",
            "sante",
            "ordonnance du Dr Martin",
            "fait",
            "",
            "",
            "perso:A-2",
        )
        .unwrap();
        let evs = j.read_all().unwrap();
        let reg = crate::acteurs::Registre::par_defaut();
        // sans acteurs déclarés, personne n'est humain : les deux vues voient le public
        assert_eq!(
            Registre::from_events_pour(&evs, &reg, "A-3")
                .occurrences
                .len(),
            1
        );
        assert_eq!(
            Registre::from_events_pour(&evs, &reg, "A-2")
                .occurrences
                .len(),
            2
        );
        assert_eq!(Registre::from_events(&evs).occurrences.len(), 2);
    }
}
