//! Le memory doctor — un diagnostic sur la mémoire et des ordonnances pour la soigner.
//!
//! Le diagnostic est déterministe (aucun LLM) : il lit le rapport de santé et les faits et
//! rend une liste d'ordonnances numérotées (O1, O2…). Chaque ordonnance nomme le problème,
//! ce qu'on propose de faire, et si le soin est applicable par la commande ou s'il faut la
//! main de l'utilisateur.
//!
//! Rien ne s'écrit sans qu'on le demande : `anima docteur` n'est que lecture ; seul
//! `anima docteur --appliquer O1` passe un soin — et ce soin est un événement du journal,
//! donc réversible et auditable.
//!
//! Ce qui reste au LLM (plus tard, sous la validation de l'utilisateur) : les conflits
//! implicites, les doublons que les mots ne voient pas, la formulation d'un fait neuf pour
//! un sujet sans fait.

use serde_json::{json, Value};

use crate::facts::{Facts, Preuve, Statut};
use crate::journal::Journal;
use crate::sante::Sante;
use crate::sujets::Sujet;

/// Le soin proposé pour une ordonnance.
#[derive(Debug, Clone, PartialEq)]
pub enum Soin {
    /// Supplanter un doublon par le fait gardé (le plus récent).
    Fusionner { garde: String, ancien: String },
    /// Écarter un fait périmé (validité dépassée).
    EcarterPerime { fait: String },
    /// Demander la main : rattacher l'orphelin à un sujet, alimenter un sujet vide,
    /// repousser une échéance, arbitrer un fait contesté.
    ALaMain { geste: String },
}

pub struct Ordonnance {
    pub id: String,
    pub genre: String,
    pub constat: String,
    pub soin: Soin,
}

impl Ordonnance {
    pub fn applicable(&self) -> bool {
        matches!(self.soin, Soin::Fusionner { .. } | Soin::EcarterPerime { .. })
    }

    pub fn ligne(&self) -> String {
        let quoi = match &self.soin {
            Soin::Fusionner { garde, ancien } => {
                format!("supplanter {ancien} par {garde} (fusionner le doublon)")
            }
            Soin::EcarterPerime { fait } => format!("écarter {fait} (périmé)"),
            Soin::ALaMain { geste } => format!("à la main : {geste}"),
        };
        format!("  {} [{}{}] {}\n      soin : {}", self.id, self.genre,
            if self.applicable() { "" } else { ", à la main" }, self.constat, quoi)
    }

    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id, "genre": self.genre, "constat": self.constat,
            "applicable": self.applicable(),
            "soin": match &self.soin {
                Soin::Fusionner { garde, ancien } => json!({"type": "fusionner", "garde": garde, "ancien": ancien}),
                Soin::EcarterPerime { fait } => json!({"type": "ecarter", "fait": fait}),
                Soin::ALaMain { geste } => json!({"type": "a_la_main", "geste": geste}),
            },
        })
    }
}

fn court(t: &str, n: usize) -> String {
    let s: String = t.chars().take(n).collect();
    if t.chars().count() > n { format!("{s}…") } else { s }
}

/// Construit les ordonnances, dans l'ordre de gravité : doublons, périmés, contestés,
/// orphelins, échéances dépassées, sujets sans fait.
pub fn diagnostiquer(s: &Sante, facts: &Facts, sujets: &[Sujet], today: &str) -> Vec<Ordonnance> {
    let mut out: Vec<Ordonnance> = Vec::new();
    let mut n = 0usize;
    let mut pousser = |genre: &str, constat: String, soin: Soin| {
        n += 1;
        out.push(Ordonnance { id: format!("O{n}"), genre: genre.to_string(), constat, soin });
    };
    for (a, b) in &s.doublons {
        // on garde le plus récent ; à défaut, le premier cité
        let (fa, fb) = (facts.get(a), facts.get(b));
        let (garde, ancien) = match (fa, fb) {
            (Some(x), Some(y)) => {
                if y.valide_du > x.valide_du { (b.clone(), a.clone()) } else { (a.clone(), b.clone()) }
            }
            _ => (a.clone(), b.clone()),
        };
        let texte = fa.map(|f| f.texte.clone()).unwrap_or_default();
        pousser("doublon", format!("{a} ≈ {b} — « {} »", court(&texte, 70)), Soin::Fusionner { garde, ancien });
    }
    for id in &s.perimes {
        let texte = facts.get(id).map(|f| f.texte.clone()).unwrap_or_default();
        pousser("périmé", format!("{id} — « {} »", court(&texte, 70)), Soin::EcarterPerime { fait: id.clone() });
    }
    for id in &s.contestes {
        let texte = facts.get(id).map(|f| f.texte.clone()).unwrap_or_default();
        pousser("contesté", format!("{id} — « {} »", court(&texte, 70)),
            Soin::ALaMain { geste: format!("arbitrer {id} : apporter une preuve ou écarter") });
    }
    for (id, sujet) in &s.orphelins {
        pousser("orphelin", format!("{id} porte le sujet inconnu « {sujet} »"),
            Soin::ALaMain { geste: format!("rattacher {id} à un sujet existant ou créer « {sujet} »") });
    }
    for (topic, date) in &s.echeances_depassees {
        pousser("échéance", format!("{topic} — échéance {date} dépassée"),
            Soin::ALaMain { geste: format!("repousser ou clore l'échéance de {topic}") });
    }
    for topic in &s.sans_fait {
        pousser("sujet vide", format!("{topic} n'a aucun fait"),
            Soin::ALaMain { geste: format!("alimenter {topic} : ajouter un fait ou retirer le sujet") });
    }
    let _ = (today, Preuve::Etabli, Statut::Vive, sujets);
    out
}

/// Applique une ordonnance : écrit l'événement du soin dans le journal. Retourne la ligne
/// à afficher. N'applique que les soins applicables.
pub fn appliquer(j: &Journal, o: &Ordonnance, today: &str) -> Result<String, String> {
    match &o.soin {
        Soin::Fusionner { garde, ancien } => {
            j.add("fait_supplante", "A-2", Some(ancien), Some(garde), None,
                json!({"par": garde, "le": today}))
                .map_err(|e| e.to_string())?;
            Ok(format!("{} : {ancien} supplanté par {garde} (doublon fusionné)", o.id))
        }
        Soin::EcarterPerime { fait } => {
            crate::facts::ecarter(j, fait, "périmé (validité dépassée)", "A-2")?;
            Ok(format!("{} : {fait} écarté (périmé)", o.id))
        }
        Soin::ALaMain { geste } => Err(format!("{} : à la main — {geste}", o.id)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::NewFact;

    fn journal_vide(tag: &str) -> (Journal, std::path::PathBuf) {
        let d = std::env::temp_dir().join(format!(
            "anima-docteur-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        (Journal::in_home(&d), d)
    }

    #[test]
    fn prefixe_du_plus_recent_est_garde() {
        let (j, _d) = journal_vide("garde");
        for (t, v) in [
            ("Le vélo Barnabé dort dans l'atelier près du mur", "2026-12-20"),
            ("Le vélo Barnabé dort dans l'atelier près du mur rouge", "2026-12-24"),
        ] {
            crate::arbitre::soumettre(&j, &NewFact {
                sujet: "velo".into(), texte: t.into(), preuve: Preuve::Rapporte,
                source: "s:t".into(), valide_du: v.into(), ..Default::default()
            }).unwrap();
        }
        let facts = Facts::from_events(&j.read_all().unwrap());
        let s = crate::sante::rapport(&facts, &[], "2026-12-25", 30);
        assert_eq!(s.doublons.len(), 1);
        let os = diagnostiquer(&s, &facts, &[], "2026-12-25");
        match &os[0].soin {
            Soin::Fusionner { garde, ancien } => {
                assert_eq!(facts.get(garde).unwrap().valide_du, "2026-12-24");
                assert_eq!(facts.get(ancien).unwrap().valide_du, "2026-12-20");
            }
            autre => panic!("attendu Fusionner, reçu {autre:?}"),
        }
    }

    #[test]
    fn ecarte_un_perime_et_le_journal_porte_le_soin() {
        let (j, _d) = journal_vide("perime");
        crate::arbitre::soumettre(&j, &NewFact {
            sujet: "s".into(), texte: "Un fait fini".into(), preuve: Preuve::Rapporte,
            source: "s:t".into(), ..Default::default()
        }).unwrap();
        let facts = Facts::from_events(&j.read_all().unwrap());
        let id = facts.facts[0].id.clone();
        let o = Ordonnance {
            id: "O1".into(), genre: "périmé".into(), constat: String::new(),
            soin: Soin::EcarterPerime { fait: id.clone() },
        };
        let ligne = appliquer(&j, &o, "2026-12-25").unwrap();
        assert!(ligne.contains("écarté"));
        let apres = Facts::from_events(&j.read_all().unwrap());
        assert_eq!(apres.get(&id).unwrap().statut, Statut::Ecartee);
    }
}
