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
    /// Écarter un fait (périmé, ou conflit implicite proposé par le lecteur).
    Ecarter { fait: String, motif: String },
    /// Demander la main : rattacher l'orphelin à un sujet, alimenter un sujet vide,
    /// repousser une échéance, arbitrer un fait contesté.
    ALaMain { geste: String },
}

#[derive(Clone, Debug)]
pub struct Ordonnance {
    pub id: String,
    pub genre: String,
    pub constat: String,
    pub soin: Soin,
}

impl Ordonnance {
    pub fn applicable(&self) -> bool {
        matches!(self.soin, Soin::Fusionner { .. } | Soin::Ecarter { .. })
    }

    pub fn ligne(&self) -> String {
        let quoi = match &self.soin {
            Soin::Fusionner { garde, ancien } => {
                format!("supplanter {ancien} par {garde} (fusionner le doublon)")
            }
            Soin::Ecarter { fait, motif } => format!("écarter {fait} ({motif})"),
            Soin::ALaMain { geste } => format!("à la main : {geste}"),
        };
        format!(
            "  {} [{}{}] {}\n      soin : {}",
            self.id,
            self.genre,
            if self.applicable() {
                ""
            } else {
                ", à la main"
            },
            self.constat,
            quoi
        )
    }

    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id, "genre": self.genre, "constat": self.constat,
            "applicable": self.applicable(),
            "soin": match &self.soin {
                Soin::Fusionner { garde, ancien } => json!({"type": "fusionner", "garde": garde, "ancien": ancien}),
                Soin::Ecarter { fait, motif } => json!({"type": "ecarter", "fait": fait, "motif": motif}),
                Soin::ALaMain { geste } => json!({"type": "a_la_main", "geste": geste}),
            },
        })
    }
}

fn court(t: &str, n: usize) -> String {
    let s: String = t.chars().take(n).collect();
    if t.chars().count() > n {
        format!("{s}…")
    } else {
        s
    }
}

/// Construit les ordonnances, dans l'ordre de gravité : doublons, périmés, contestés,
/// orphelins, échéances dépassées, sujets sans fait.
pub fn diagnostiquer(s: &Sante, facts: &Facts, sujets: &[Sujet], today: &str) -> Vec<Ordonnance> {
    let mut out: Vec<Ordonnance> = Vec::new();
    let mut n = 0usize;
    let mut pousser = |genre: &str, constat: String, soin: Soin| {
        n += 1;
        out.push(Ordonnance {
            id: format!("O{n}"),
            genre: genre.to_string(),
            constat,
            soin,
        });
    };
    for (a, b) in &s.doublons {
        // on garde le plus récent ; à défaut, le premier cité
        let (fa, fb) = (facts.get(a), facts.get(b));
        let (garde, ancien) = match (fa, fb) {
            (Some(x), Some(y)) => {
                if y.valide_du > x.valide_du {
                    (b.clone(), a.clone())
                } else {
                    (a.clone(), b.clone())
                }
            }
            _ => (a.clone(), b.clone()),
        };
        let texte = fa.map(|f| f.texte.clone()).unwrap_or_default();
        pousser(
            "doublon",
            format!("{a} ≈ {b} — « {} »", court(&texte, 70)),
            Soin::Fusionner { garde, ancien },
        );
    }
    for id in &s.perimes {
        let texte = facts.get(id).map(|f| f.texte.clone()).unwrap_or_default();
        pousser(
            "périmé",
            format!("{id} — « {} »", court(&texte, 70)),
            Soin::Ecarter {
                fait: id.clone(),
                motif: "périmé (validité dépassée)".to_string(),
            },
        );
    }
    for id in &s.contestes {
        let texte = facts.get(id).map(|f| f.texte.clone()).unwrap_or_default();
        pousser(
            "contesté",
            format!("{id} — « {} »", court(&texte, 70)),
            Soin::ALaMain {
                geste: format!("arbitrer {id} : apporter une preuve ou écarter"),
            },
        );
    }
    for (id, sujet) in &s.orphelins {
        pousser(
            "orphelin",
            format!("{id} porte le sujet inconnu « {sujet} »"),
            Soin::ALaMain {
                geste: format!("rattacher {id} à un sujet existant ou créer « {sujet} »"),
            },
        );
    }
    for (topic, date) in &s.echeances_depassees {
        pousser(
            "échéance",
            format!("{topic} — échéance {date} dépassée"),
            Soin::ALaMain {
                geste: format!("repousser ou clore l'échéance de {topic}"),
            },
        );
    }
    for topic in &s.sans_fait {
        pousser(
            "sujet vide",
            format!("{topic} n'a aucun fait"),
            Soin::ALaMain {
                geste: format!("alimenter {topic} : ajouter un fait ou retirer le sujet"),
            },
        );
    }
    let _ = (today, Preuve::Etabli, Statut::Vive, sujets);
    out
}

/// Applique une ordonnance : écrit l'événement du soin dans le journal. Retourne la ligne
/// à afficher. N'applique que les soins applicables.
pub fn appliquer(j: &Journal, o: &Ordonnance, today: &str) -> Result<String, String> {
    match &o.soin {
        Soin::Fusionner { garde, ancien } => {
            j.add(
                "fait_supplante",
                "A-2",
                Some(ancien),
                Some(garde),
                None,
                json!({"par": garde, "le": today}),
            )
            .map_err(|e| e.to_string())?;
            Ok(format!(
                "{} : {ancien} supplanté par {garde} (doublon fusionné)",
                o.id
            ))
        }
        Soin::Ecarter { fait, motif } => {
            crate::facts::ecarter(j, fait, motif, "A-2")?;
            Ok(format!("{} : {fait} écarté ({motif})", o.id))
        }
        Soin::ALaMain { geste } => Err(format!("{} : à la main — {geste}", o.id)),
    }
}

/// Le dossier à donner à un lecteur LLM (JSON) : les faits vivants et la carte des sujets.
/// Le moteur reste sans LLM : c'est un runner extérieur qui lit ce dossier, propose des
/// ordonnances JSON, et `anima docteur --propositions <fichier>` les affiche.
pub fn dossier(facts: &Facts, sujets: &[Sujet], today: &str) -> String {
    let mut faits = Vec::new();
    for f in &facts.facts {
        if f.statut != Statut::Vive {
            continue;
        }
        faits.push(json!({
            "id": f.id, "sujet": f.sujet, "date": f.valide_du,
            "source": f.source, "texte": f.texte,
        }));
    }
    let sujets: Vec<Value> = sujets
        .iter()
        .map(|s| {
            json!({
                "topic": s.topic, "title": s.title, "cible": s.cible,
                "prochain_pas": s.prochain_pas, "echeance": s.echeance,
                "last_touch": s.last_touch,
            })
        })
        .collect();
    serde_json::to_string_pretty(&json!({"today": today, "faits": faits, "sujets": sujets}))
        .unwrap_or_default()
}

/// Lit les propositions d'un lecteur LLM : `{"ordonnances": [{"genre", "constat",
/// "soin": {"type": "fusionner"|"ecarter"|"a_la_main", ...}}]}`. Numérotées L1, L2…
/// Rien n'est appliqué ici : le CLI les montre et n'écrit que sur `--appliquer L1`.
pub fn lire_propositions(txt: &str) -> Result<Vec<Ordonnance>, String> {
    let debut = txt
        .find('{')
        .ok_or_else(|| "aucun JSON dans les propositions".to_string())?;
    let fin = txt.rfind('}').ok_or_else(|| "JSON incomplet".to_string())?;
    let v: Value =
        serde_json::from_str(&txt[debut..=fin]).map_err(|e| format!("JSON invalide : {e}"))?;
    let arr = v
        .get("ordonnances")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    for (i, o) in arr.iter().enumerate() {
        let genre = o
            .get("genre")
            .and_then(|x| x.as_str())
            .unwrap_or("lecteur")
            .to_string();
        let constat = o
            .get("constat")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let s = o.get("soin").cloned().unwrap_or(Value::Null);
        let ty = s.get("type").and_then(|x| x.as_str()).unwrap_or("");
        let soin = match ty {
            "fusionner" => Soin::Fusionner {
                garde: s
                    .get("garde")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                ancien: s
                    .get("ancien")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
            },
            "ecarter" => Soin::Ecarter {
                fait: s
                    .get("fait")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                motif: s
                    .get("motif")
                    .and_then(|x| x.as_str())
                    .unwrap_or("conflit proposé")
                    .to_string(),
            },
            _ => Soin::ALaMain {
                geste: s
                    .get("geste")
                    .and_then(|x| x.as_str())
                    .unwrap_or("à préciser")
                    .to_string(),
            },
        };
        out.push(Ordonnance {
            id: format!("L{}", i + 1),
            genre,
            constat,
            soin,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::NewFact;

    fn journal_vide(tag: &str) -> (Journal, std::path::PathBuf) {
        let d = std::env::temp_dir().join(format!(
            "anima-docteur-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        (Journal::in_home(&d), d)
    }

    #[test]
    fn prefixe_du_plus_recent_est_garde() {
        let (j, _d) = journal_vide("garde");
        for (t, v) in [
            (
                "Le vélo Barnabé dort dans l'atelier près du mur",
                "2026-12-20",
            ),
            (
                "Le vélo Barnabé dort dans l'atelier près du mur rouge",
                "2026-12-24",
            ),
        ] {
            crate::arbitre::soumettre(
                &j,
                &NewFact {
                    sujet: "velo".into(),
                    texte: t.into(),
                    preuve: Preuve::Rapporte,
                    source: "s:t".into(),
                    valide_du: v.into(),
                    ..Default::default()
                },
            )
            .unwrap();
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
        crate::arbitre::soumettre(
            &j,
            &NewFact {
                sujet: "s".into(),
                texte: "Un fait fini".into(),
                preuve: Preuve::Rapporte,
                source: "s:t".into(),
                ..Default::default()
            },
        )
        .unwrap();
        let facts = Facts::from_events(&j.read_all().unwrap());
        let id = facts.facts[0].id.clone();
        let o = Ordonnance {
            id: "O1".into(),
            genre: "périmé".into(),
            constat: String::new(),
            soin: Soin::Ecarter {
                fait: id.clone(),
                motif: "périmé (validité dépassée)".into(),
            },
        };
        let ligne = appliquer(&j, &o, "2026-12-25").unwrap();
        assert!(ligne.contains("écarté"));
        let apres = Facts::from_events(&j.read_all().unwrap());
        assert_eq!(apres.get(&id).unwrap().statut, Statut::Ecartee);
    }
    #[test]
    fn lit_les_propositions_du_lecteur() {
        let txt = r#"bla {"ordonnances":[
            {"genre":"conflit","constat":"F-2 rend F-1 faux","soin":{"type":"ecarter","fait":"F-1","motif":"remplace par F-2"}},
            {"genre":"doublon","constat":"F-3 = F-4","soin":{"type":"fusionner","garde":"F-4","ancien":"F-3"}}
        ]} fin"#;
        let os = lire_propositions(txt).unwrap();
        assert_eq!(os.len(), 2);
        assert_eq!(os[0].id, "L1");
        assert!(os[0].applicable());
        assert_eq!(os[1].id, "L2");
        match &os[1].soin {
            Soin::Fusionner { garde, ancien } => {
                assert_eq!(garde, "F-4");
                assert_eq!(ancien, "F-3");
            }
            autre => panic!("attendu Fusionner, reçu {autre:?}"),
        }
    }
}
