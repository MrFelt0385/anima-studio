//! Typed relations between facts — a small closed ontology, journal-first.
//!
//! A relation is a journal event `lien_cree` (objet = the source fact, payload:
//! {relation, cible}); the journal stays the truth, nothing is edited in place.
//! A `retracte` event on it removes it from the view (voided on replay).

use crate::facts::{verifier_autorite, Facts, Statut};
use crate::journal::{Event, Journal};
use serde_json::json;
use std::collections::HashSet;

/// The closed ontology: only these relations are accepted.
/// (No free-form relation — a schema is what makes it a graph and not a pile.)
pub const RELATIONS: [&str; 7] = [
    "depend_de",
    "fait_partie_de",
    "bloque",
    "decoule_de",
    "concerne",
    "contredit",
    "remplace",
];

/// One typed link, replayed from the journal.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Lien {
    pub source: String,
    pub relation: String,
    pub cible: String,
    pub le: String,
    pub par: String,
    #[serde(rename = "ref")]
    pub ref_: String,
}

pub fn relation_valide(r: &str) -> bool {
    RELATIONS.contains(&r)
}

/// The living links, replayed from the journal (retracted events are voided).
pub fn from_events(evs: &[Event]) -> Vec<Lien> {
    let retractees: HashSet<&str> = evs
        .iter()
        .filter(|e| e.kind == "retracte")
        .filter_map(|e| e.objet.as_deref())
        .collect();
    evs.iter()
        .filter(|e| e.kind == "lien_cree" && !retractees.contains(e.ref_.as_str()))
        .filter_map(|e| {
            let p = &e.payload;
            Some(Lien {
                source: e.objet.clone().unwrap_or_default(),
                relation: p.get("relation").and_then(|v| v.as_str())?.to_string(),
                cible: p.get("cible").and_then(|v| v.as_str())?.to_string(),
                le: p
                    .get("le")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                par: e.acteur.clone(),
                ref_: e.ref_.clone(),
            })
        })
        .collect()
}

/// Les liens visibles pour un lecteur : un lien n'existe que si ses deux bouts sont dans
/// la vue du lecteur (un fait privé d'un autre espace n'apparaît pas par un lien).
pub fn from_events_pour(evs: &[Event], reg: &crate::acteurs::Registre, lecteur: &str) -> Vec<Lien> {
    let st = Facts::from_events(evs).pour(reg, lecteur);
    let visibles: HashSet<&str> = st.facts.iter().map(|f| f.id.as_str()).collect();
    from_events(evs)
        .into_iter()
        .filter(|l| visibles.contains(l.source.as_str()) && visibles.contains(l.cible.as_str()))
        .collect()
}

/// Creates a typed link between two living facts. Returns the event ref.
pub fn creer(
    j: &Journal,
    source: &str,
    relation: &str,
    cible: &str,
    acteur: &str,
) -> Result<String, String> {
    if !relation_valide(relation) {
        return Err(format!(
            "relation inconnue : {relation} (connues : {})",
            RELATIONS.join(", ")
        ));
    }
    verifier_autorite(j, acteur, "ecriture")?;
    let evs = j.read_all().map_err(|e| e.to_string())?;
    let st = Facts::from_events(&evs);
    for id in [source, cible] {
        let f = st
            .get(id)
            .ok_or_else(|| format!("fait introuvable : {id}"))?;
        if f.statut != Statut::Vive {
            return Err(format!("{id} n'est pas vive ({})", f.statut.as_str()));
        }
    }
    if source == cible {
        return Err("une relation relie deux faits différents".into());
    }
    if from_events(&evs)
        .iter()
        .any(|l| l.source == source && l.relation == relation && l.cible == cible)
    {
        return Err("ce lien existe déjà".into());
    }
    let sujet = st.get(source).map(|f| f.sujet.clone());
    let ev = j
        .add(
            "lien_cree",
            acteur,
            Some(source),
            sujet.as_deref(),
            None,
            json!({"relation": relation, "cible": cible, "le": crate::facts::today()}),
        )
        .map_err(|e| e.to_string())?;
    Ok(ev.ref_)
}

/// The links touching `id` (as source or as target).
pub fn voisins(liens: &[Lien], id: &str) -> Vec<Lien> {
    liens
        .iter()
        .filter(|l| l.source == id || l.cible == id)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::{create, NewFact};
    use crate::journal::Journal;

    fn tmp_journal(tag: &str) -> Journal {
        let dir = std::env::temp_dir().join(format!(
            "anima-liens-{}-{}-{}",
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
            ..Default::default()
        }
    }

    #[test]
    fn un_lien_type_se_cree_et_se_relit() {
        let j = tmp_journal("creer");
        let (a, _) = create(&j, &nf("demo", "Le vélo est au garage.")).unwrap();
        let (b, _) = create(&j, &nf("demo", "La roue arrière est crevée.")).unwrap();
        let r = creer(&j, &a, "depend_de", &b, "A-2").unwrap();
        let evs = j.read_all().unwrap();
        let ls = from_events(&evs);
        assert_eq!(ls.len(), 1);
        assert_eq!(ls[0].source, a);
        assert_eq!(ls[0].relation, "depend_de");
        assert_eq!(ls[0].cible, b);
        assert_eq!(ls[0].ref_, r);
        // closed ontology
        assert!(creer(&j, &a, "aime_bien", &b, "A-2").is_err());
        // no duplicate
        assert!(creer(&j, &a, "depend_de", &b, "A-2").is_err());
        // both ends must exist and be alive
        assert!(creer(&j, &a, "depend_de", "F-ZZZZZZZZ", "A-2").is_err());
        // authority
        assert!(creer(&j, &a, "bloque", &b, "A-3").is_err());
        // voisins
        assert_eq!(voisins(&ls, &a).len(), 1);
        assert_eq!(voisins(&ls, &b).len(), 1);
        assert!(voisins(&ls, "F-AAAA").is_empty());
    }

    #[test]
    fn retracter_le_lien_le_retire_de_la_vue() {
        let j = tmp_journal("retracte");
        let (a, _) = create(&j, &nf("demo", "Le vélo est au garage.")).unwrap();
        let (b, _) = create(&j, &nf("demo", "La roue arrière est crevée.")).unwrap();
        let r = creer(&j, &a, "depend_de", &b, "A-2").unwrap();
        crate::facts::retracte(&j, &r, "lien erroné", "A-1").unwrap();
        let evs = j.read_all().unwrap();
        assert!(
            from_events(&evs).is_empty(),
            "le lien rétracté ne doit plus exister"
        );
    }
}
