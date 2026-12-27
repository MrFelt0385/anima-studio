//! Entity index — deterministic, no LLM.
//!
//! An entity is a name found in the living facts: a person, a project, an object.
//! Nothing is stored: the index is derived from the facts at read time, so it stays
//! in sync with the journal. Aliases (« actually it's X, not Y ») are journal events
//! `entite_alias` {alias, vers} — no fact is ever edited.

use crate::facts::{verifier_autorite, Facts};
use crate::journal::{Event, Journal};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Common words that never open an entity when they open a sentence.
const DEBUT: &[&str] = &[
    "le",
    "la",
    "les",
    "un",
    "une",
    "des",
    "du",
    "de",
    "au",
    "aux",
    "et",
    "ou",
    "mais",
    "donc",
    "or",
    "ni",
    "car",
    "je",
    "tu",
    "il",
    "elle",
    "on",
    "nous",
    "vous",
    "ils",
    "elles",
    "ce",
    "cet",
    "cette",
    "ces",
    "ca",
    "cela",
    "mon",
    "ma",
    "mes",
    "ton",
    "ta",
    "tes",
    "son",
    "sa",
    "ses",
    "notre",
    "nos",
    "votre",
    "vos",
    "leur",
    "leurs",
    "qui",
    "que",
    "quoi",
    "dont",
    "ou",
    "quand",
    "si",
    "comme",
    "pour",
    "par",
    "avec",
    "sans",
    "dans",
    "sur",
    "sous",
    "entre",
    "chez",
    "vers",
    "apres",
    "avant",
    "depuis",
    "pendant",
    "tout",
    "tous",
    "toute",
    "toutes",
    "rien",
    "plus",
    "moins",
    "tres",
    "bien",
    "alors",
    "ensuite",
    "puis",
    "enfin",
    "oui",
    "non",
    "merci",
    "bonjour",
    "salut",
    "aujourdhui",
    "hier",
    "demain",
    "ici",
    "la",
    "chaque",
    "plusieurs",
    "lundi",
    "mardi",
    "mercredi",
    "jeudi",
    "vendredi",
    "samedi",
    "dimanche",
    "janvier",
    "fevrier",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "aout",
    "septembre",
    "octobre",
    "novembre",
    "decembre",
    // English function words — the bench is in English
    "the",
    "a",
    "an",
    "i",
    "you",
    "we",
    "they",
    "he",
    "she",
    "it",
    "my",
    "your",
    "our",
    "his",
    "her",
    "their",
    "this",
    "that",
    "these",
    "those",
    "yes",
    "no",
    "well",
    "so",
    "and",
    "but",
    "or",
    "if",
    "when",
    "what",
    "why",
    "how",
    "who",
    "which",
    "there",
    "here",
    "then",
    "now",
    "today",
    "yesterday",
    "tomorrow",
    "ok",
    "okay",
    "hi",
    "hello",
    "sure",
    "thanks",
    "thank",
    "please",
    "also",
    "just",
    "not",
    "do",
    "did",
    "does",
    "have",
    "has",
    "had",
    "was",
    "were",
    "are",
    "is",
    "be",
    "been",
    "will",
    "would",
    "can",
    "could",
    "should",
    "may",
    "might",
    "must",
    "let",
    "its",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
    "january",
    "february",
    "march",
    "april",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
    // French elisions: « J'ai » is not an entity
    "jai",
    "cest",
    "quil",
    "quelle",
    "quelles",
    "quels",
    "celui",
    "celle",
    "ceux",
    "celles",
    "ailleurs",
];

/// Normalised key: lowercase, accents dropped, alphanumerics only.
pub fn cle(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// Tokens of a text with, for each, whether it opens a sentence.
fn tokens(texte: &str) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut cur = String::new();
    let mut debut = true;
    for c in texte.chars() {
        if c.is_alphanumeric() || c == '\'' || c == '-' || c == '’' {
            cur.push(c);
        } else {
            if !cur.is_empty() {
                out.push((std::mem::take(&mut cur), debut));
                debut = false;
            }
            if matches!(c, '.' | '!' | '?' | '\n') {
                debut = true;
            }
        }
    }
    if !cur.is_empty() {
        out.push((cur, debut));
    }
    out
}

/// Entity candidates of a text: capitalised words (or acronyms), never a common word
/// that opens a sentence; consecutive capitalised words are one name (« Camille Dufour »).
pub fn candidats(texte: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut groupe: Vec<String> = Vec::new();
    let flush = |g: &mut Vec<String>, out: &mut Vec<String>| {
        if !g.is_empty() {
            out.push(g.join(" "));
            g.clear();
        }
    };
    for (w, debut) in tokens(texte) {
        let k = cle(&w);
        let cap = w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false);
        // an entity name needs letters: « 24 », « 22122026 », « 1M » are numbers, not names
        let lettres = w.chars().filter(|c| c.is_alphabetic()).count();
        let acronyme = w.chars().count() >= 2
            && lettres >= 2
            && w.chars().all(|c| c.is_uppercase() || !c.is_alphabetic());
        let stop = debut && DEBUT.contains(&k.as_str());
        let ok =
            !k.is_empty() && lettres >= 2 && (acronyme || (cap && k.chars().count() >= 3)) && !stop;
        if ok {
            groupe.push(w);
        } else {
            flush(&mut groupe, &mut out);
        }
    }
    flush(&mut groupe, &mut out);
    out
}

/// One entity and the living facts that mention it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entite {
    pub cle: String,
    /// Surface forms seen (including aliases).
    pub noms: Vec<String>,
    /// Living fact ids that mention it, in journal order.
    pub faits: Vec<String>,
    pub sujets: Vec<String>,
}

impl Entite {
    pub fn nom(&self) -> String {
        self.noms
            .first()
            .cloned()
            .unwrap_or_else(|| self.cle.clone())
    }
}

/// The alias table: normalised alias → normalised canonical name.
pub fn alias(evs: &[Event]) -> HashMap<String, String> {
    let retractees: HashSet<&str> = evs
        .iter()
        .filter(|e| e.kind == "retracte")
        .filter_map(|e| e.objet.as_deref())
        .collect();
    let mut out: HashMap<String, String> = HashMap::new();
    for e in evs {
        if e.kind == "entite_alias" && !retractees.contains(e.ref_.as_str()) {
            if let (Some(a), Some(v)) = (
                e.payload.get("alias").and_then(|x| x.as_str()),
                e.payload.get("vers").and_then(|x| x.as_str()),
            ) {
                out.insert(cle(a), cle(v));
            }
        }
    }
    out
}

/// The entity index, derived from the living facts of the journal.
pub fn from_events(evs: &[Event]) -> Vec<Entite> {
    from_events_avec(evs, Facts::from_events(evs))
}

/// Les entités visibles pour un lecteur : dérivées de sa seule vue (partagé + son privé).
pub fn from_events_pour(
    evs: &[Event],
    reg: &crate::acteurs::Registre,
    lecteur: &str,
) -> Vec<Entite> {
    from_events_avec(evs, Facts::from_events(evs).pour(reg, lecteur))
}

/// The entity index over an already-filtered fact state.
fn from_events_avec(evs: &[Event], facts: Facts) -> Vec<Entite> {
    let al = alias(evs);
    let mut map: BTreeMap<String, Entite> = BTreeMap::new();
    for f in facts.vivants() {
        for c in candidats(&f.texte) {
            let mut k = cle(&c);
            for _ in 0..8 {
                match al.get(&k) {
                    Some(next) if next != &k => k = next.clone(),
                    _ => break,
                }
            }
            let e = map.entry(k.clone()).or_insert_with(|| Entite {
                cle: k.clone(),
                noms: Vec::new(),
                faits: Vec::new(),
                sujets: Vec::new(),
            });
            if !e.noms.iter().any(|n| cle(n) == cle(&c)) {
                e.noms.push(c);
            }
            if e.faits.last().map(|x| x.as_str()) != Some(f.id.as_str()) && !e.faits.contains(&f.id)
            {
                e.faits.push(f.id.clone());
            }
            if !e.sujets.contains(&f.sujet) {
                e.sujets.push(f.sujet.clone());
            }
        }
    }
    // A declared alias is a name of the entity, even when no fact writes it.
    let retractees: HashSet<&str> = evs
        .iter()
        .filter(|e| e.kind == "retracte")
        .filter_map(|e| e.objet.as_deref())
        .collect();
    for e in evs {
        if e.kind != "entite_alias" || retractees.contains(e.ref_.as_str()) {
            continue;
        }
        if let (Some(a), Some(v)) = (
            e.payload.get("alias").and_then(|x| x.as_str()),
            e.payload.get("vers").and_then(|x| x.as_str()),
        ) {
            if let Some(ent) = map.get_mut(&cle(v)) {
                if !ent.noms.iter().any(|n| cle(n) == cle(a)) {
                    ent.noms.push(a.to_string());
                }
            }
        }
    }
    let mut v: Vec<Entite> = map.into_values().collect();
    v.sort_by(|a, b| b.faits.len().cmp(&a.faits.len()).then(a.cle.cmp(&b.cle)));
    v
}

/// The facts that mention the same entity as `id` (co-mention), at most `max`.
/// Returns (fact id, entity name).
pub fn co_mentions(evs: &[Event], id: &str, max: usize) -> Vec<(String, String)> {
    let facts = Facts::from_events(evs);
    let Some(f) = facts.get(id) else {
        return Vec::new();
    };
    let cles: Vec<String> = candidats(&f.texte).iter().map(|c| cle(c)).collect();
    if cles.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<(String, String)> = Vec::new();
    let mut vus: HashSet<String> = HashSet::new();
    for e in from_events(evs) {
        if !cles.contains(&e.cle) {
            continue;
        }
        for fid in &e.faits {
            if fid != id && vus.insert(fid.clone()) {
                out.push((fid.clone(), e.nom()));
                if out.len() >= max {
                    return out;
                }
            }
        }
    }
    out
}

/// Declares that `alias` names the same entity as `vers` (« actually it's X, not Y »).
pub fn creer_alias(j: &Journal, alias_nom: &str, vers: &str, acteur: &str) -> Result<(), String> {
    verifier_autorite(j, acteur, "ecriture")?;
    if cle(alias_nom).is_empty() || cle(vers).is_empty() {
        return Err("alias et nom canonique obligatoires".into());
    }
    if cle(alias_nom) == cle(vers) {
        return Err("alias identique au nom canonique".into());
    }
    let evs = j.read_all().map_err(|e| e.to_string())?;
    if alias(&evs).get(&cle(alias_nom)) == Some(&cle(vers)) {
        return Err("cet alias existe déjà".into());
    }
    j.add(
        "entite_alias",
        acteur,
        Some(&cle(alias_nom)),
        None,
        None,
        json!({"alias": alias_nom, "vers": vers, "le": crate::facts::today()}),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::{create, NewFact};
    use crate::journal::Journal;

    fn tmp(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "anima-entites-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn candidats_et_debut_de_phrase() {
        assert_eq!(
            candidats("Le déploiement est prévu mardi."),
            Vec::<String>::new()
        );
        assert_eq!(
            candidats("Camille part en congé le 5 janvier."),
            vec!["Camille"]
        );
        assert_eq!(
            candidats("Le projet Alpha dépend du module Beta."),
            vec!["Alpha", "Beta"]
        );
        assert_eq!(candidats("Camille Dufour a signé."), vec!["Camille Dufour"]);
        assert_eq!(candidats("Le serveur s'appelle Zagros."), vec!["Zagros"]);
        // numbers, dates and hour ranges are not entities
        assert_eq!(candidats("le 22 12 2026 et 24."), Vec::<String>::new());
        assert_eq!(
            candidats("Rappel : 10 h, 1M et Q4.")
                .iter()
                .filter(|c| c.as_str() == "10" || c.as_str() == "1M" || c.as_str() == "Q4")
                .count(),
            0
        );
        // « J'ai » is not an entity
        assert_eq!(candidats("J'ai relancé Zagros."), vec!["Zagros"]);
    }

    #[test]
    fn index_des_entites_et_alias() {
        let d = tmp("index");
        let j = Journal::in_home(&d);
        let n = NewFact {
            sujet: "demo".into(),
            texte: "Camille part en congé le 5 janvier.".into(),
            ..Default::default()
        };
        let (f1, _) = create(&j, &n).unwrap();
        let m = NewFact {
            sujet: "demo".into(),
            texte: "Le serveur de recette s'appelle Zagros.".into(),
            ..Default::default()
        };
        let (f2, _) = create(&j, &m).unwrap();
        let p = NewFact {
            sujet: "demo".into(),
            texte: "Camille a relancé Zagros.".into(),
            ..Default::default()
        };
        let (f3, _) = create(&j, &p).unwrap();
        let evs = j.read_all().unwrap();
        let es = from_events(&evs);
        let camel = es.iter().find(|e| e.cle == "camille").expect("Camille");
        assert_eq!(camel.faits.len(), 2);
        // alias: « Camille » is « Camille Dufour »
        creer_alias(&j, "Camille Dufour", "Camille", "A-2").unwrap();
        let evs = j.read_all().unwrap();
        let es = from_events(&evs);
        let c = es.iter().find(|e| e.cle == "camille").unwrap();
        assert!(c.noms.iter().any(|x| x == "Camille Dufour"), "{:?}", c.noms);
        let co = co_mentions(&evs, &f3, 5);
        assert!(
            co.iter().any(|(x, _)| x == &f1),
            "Camille co-mentionnée : {co:?}"
        );
        assert!(
            co.iter().any(|(x, _)| x == &f2),
            "Zagros co-mentionné : {co:?}"
        );
    }
}
