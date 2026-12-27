//! Ingestion — l'instruction d'extraction que le cœur donne à l'agent.
//!
//! Le cœur n'a pas de LLM : c'est l'agent qui lit une session et écrit les occurrences.
//! Cette instruction est celle qui a été mesurée (v63 : une passe par session, l'assistant
//! inclus, 6 à 30 lignes) ; elle est servie par `anima ingestion` et l'outil MCP
//! `anima_ingestion`, puis les occurrences sont écrites avec `anima_occurrence`.

pub const GUIDE: &str = "\
INGESTION — transformer une session datée en occurrences

Tu reçois UNE session datée entre un utilisateur et un assistant. Extrais TOUTES les
occurrences concrètes qu'une question future pourrait demander :
- ce que l'UTILISATEUR a fait ou vécu (acheté, visité, assisté, terminé, déménagé,
  commencé...), ses états, faits, plans, préférences, nombres, dates, noms, titres ;
- ce que l'ASSISTANT a dit ou recommandé (conseils, explications, recommandations) —
  une question peut demander ce que l'assistant avait recommandé.

Rends UNIQUEMENT des lignes JSON, un objet par ligne, sans markdown, sans numérotation :
{\"date\":\"AAAA-MM-JJ\",\"sujet\":\"sujet court en minuscules (1-3 mots)\",\"quoi\":\"énoncé neutre court <= 15 mots\",\"statut\":\"fait ou plan\",\"citation\":\"citation exacte <= 25 mots copiée du texte\"}

Règles : date = la date de l'en-tête ### SESSION ; garde les nombres, noms et titres tels
quels ; n'invente jamais ; 6 lignes minimum, 30 maximum par session.

Écriture dans le cœur, une par occurrence :
  anima registre add AAAA-MM-JJ <sujet> <quoi> --statut fait|plan --citation \"…\" --source s:…
ou, en lot (une ligne JSON par occurrence) :
  anima registre import <fichier.jsonl>
ou, par l'agent : l'outil MCP `anima_occurrence` (avec --allow-write).

Lecture, ensuite : `anima contexte \"<question>\" --large` (12 sessions, 80 lignes, [jN]).
";

/// Le guide, prêt à être affiché ou servi par MCP.
pub fn guide() -> &'static str {
    GUIDE
}

use crate::conversations::Session;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Une occurrence telle que le modèle la rend (avant écriture au registre).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OccurrenceIngeree {
    pub date: String,
    pub sujet: String,
    pub quoi: String,
    pub statut: String,
    pub citation: String,
}

/// Le message envoyé au modèle pour une session : l'en-tête daté + le corps.
pub fn requete_session(s: &Session) -> String {
    format!(
        "### SESSION {} ({})\n{}",
        s.date,
        s.id,
        crate::conversations::texte(s)
    )
}

/// La première date AAAA-MM-JJ valable trouvée dans une chaîne.
fn date_iso_de(s: &str) -> Option<String> {
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i + 10 <= b.len() {
        let k = &b[i..i + 10];
        let forme = k.iter().enumerate().all(|(j, c)| match j {
            4 | 7 => *c == '-',
            _ => c.is_ascii_digit(),
        });
        if forme {
            let d: String = k.iter().collect();
            if crate::facts::date_ok(&d) {
                return Some(d);
            }
        }
        i += 1;
    }
    None
}

/// Les occurrences valides que porte la réponse du modèle : une ligne JSON par
/// occurrence (tolère backticks, puces « - », texte avant l'accolade).
pub fn occurrences_de(reponse: &str) -> Vec<OccurrenceIngeree> {
    let mut out = Vec::new();
    let mut vus: std::collections::HashSet<(String, String)> = std::collections::HashSet::new();
    for ligne in reponse.lines() {
        let l = ligne.trim().trim_matches('`').trim();
        let l = l.strip_prefix("- ").unwrap_or(l).trim();
        let i = match l.find('{') {
            Some(i) => i,
            None => continue,
        };
        let v: Value = match serde_json::from_str(&l[i..]) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let date = match v.get("date").and_then(|x| x.as_str()).and_then(date_iso_de) {
            Some(d) => d,
            None => continue,
        };
        let quoi = v
            .get("quoi")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if quoi.is_empty() {
            continue;
        }
        let quoi: String = quoi.chars().take(160).collect();
        let sujet = v
            .get("sujet")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let sujet: String = if sujet.is_empty() {
            "general".into()
        } else {
            sujet.chars().take(40).collect()
        };
        let statut = if v
            .get("statut")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_lowercase()
            .starts_with("plan")
        {
            "plan"
        } else {
            "fait"
        }
        .to_string();
        let citation: String = v
            .get("citation")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim()
            .chars()
            .take(300)
            .collect();
        if !vus.insert((date.clone(), quoi.to_lowercase())) {
            continue;
        }
        out.push(OccurrenceIngeree {
            date,
            sujet,
            quoi,
            statut,
            citation,
        });
    }
    out
}

/// Écrit les occurrences d'une session, source `s:<id>` — à la fin de la session, en lot.
/// Tout est écrit ou rien : une session coupée reste en attente et sera reprise.
pub fn ecrire_session(
    j: &crate::journal::Journal,
    s: &Session,
    occ: &[OccurrenceIngeree],
) -> Result<usize, String> {
    let source = format!("s:{}", s.id);
    let mut n = 0;
    for o in occ {
        if o.date.is_empty() || o.quoi.is_empty() {
            continue;
        }
        crate::registre::ajouter(
            j,
            &o.date,
            &o.sujet,
            &o.quoi,
            &o.statut,
            &o.citation,
            &source,
        )?;
        n += 1;
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversations::{ajouter, Tour};
    use crate::journal::Journal;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!(
            "anima-ing-{}-{}",
            name,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn les_occurrences_se_lisent_meme_dans_une_reponse_bruitee() {
        let rep = "\
```json
{\"date\":\"2023-05-20\",\"sujet\":\"jardin\",\"quoi\":\"bought a snake plant\",\"statut\":\"fait\",\"citation\":\"I got a snake plant\"}
```
- {\"date\":\"2023-05-20\",\"sujet\":\"jardin\",\"quoi\":\"bought a snake plant\",\"statut\":\"fait\",\"citation\":\"I got a snake plant\"}
Voici : {\"date\":\"2023-05-21\",\"sujet\":\"jardin\",\"quoi\":\"watering plan\",\"statut\":\"plan\",\"citation\":\"water weekly\"}
blabla sans json
{\"date\":\"pas une date\",\"quoi\":\"x\"}";
        let o = occurrences_de(rep);
        assert_eq!(o.len(), 2, "{o:?}");
        assert_eq!(o[0].date, "2023-05-20");
        assert_eq!(o[1].statut, "plan");
        assert_eq!(o[0].quoi, "bought a snake plant");
    }

    #[test]
    fn ecrire_session_met_les_occurrences_au_registre_et_la_file_se_vide() {
        let d = tmp("file");
        let j = Journal::in_home(&d);
        let tours = vec![Tour {
            role: "user".into(),
            texte: "I bought a snake plant.".into(),
        }];
        ajouter(&j, "2023-05-20", "s1", "jardin", &tours, "s:test").unwrap();
        let evs = j.read_all().unwrap();
        let att = crate::conversations::a_ingerer(&evs);
        assert_eq!(att.len(), 1);
        let occ = vec![OccurrenceIngeree {
            date: "2023-05-20".into(),
            sujet: "jardin".into(),
            quoi: "bought a snake plant".into(),
            statut: "fait".into(),
            citation: "I got a snake plant".into(),
        }];
        let n = ecrire_session(&j, &att[0], &occ).unwrap();
        assert_eq!(n, 1);
        let evs = j.read_all().unwrap();
        assert!(
            crate::conversations::a_ingerer(&evs).is_empty(),
            "la file se vide"
        );
    }
}
