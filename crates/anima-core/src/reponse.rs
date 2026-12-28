//! Réponse — ce que le code répond lui-même à partir du registre des occurrences datées.
//!
//! Théorie « la mémoire répond, le modèle raconte » (docs/THEORY_BEYOND_CEILING.md) :
//! compter, sommer, ordonner se font par le code sur le registre typé ; le lecteur
//! reçoit le résultat calculé, pas la matière à recompter.

use std::sync::LazyLock;

use regex::Regex;

use crate::journal::Event;
use crate::registre::{Occurrence, Registre};

/// La classe de réponse que le code sait calculer lui-même.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Classe {
    /// Addition de montants en dollars ($N, N dollars, N USD).
    Somme,
    /// Nombre d'occurrences pertinentes (chacune listée).
    Comptage,
    /// Les occurrences pertinentes rangées par date.
    Ordre,
}

#[derive(Clone, Debug)]
pub struct Reponse {
    pub classe: Classe,
    /// La valeur prête à reprendre (ex. « 185 $ »).
    pub valeur: String,
    /// Les lignes qui la portent, dans l'ordre.
    pub justif: Vec<String>,
}

impl Reponse {
    /// Le bloc à écrire dans le contexte, avant les observations du lecteur.
    pub fn bloc(&self) -> String {
        let titre = match self.classe {
            Classe::Somme => "somme calculée sur le registre des occurrences",
            Classe::Comptage => "comptage calculé sur le registre des occurrences",
            Classe::Ordre => "ordre par date calculé sur le registre des occurrences",
        };
        let mut out = format!(
            "### REPONSE DU CODE — {titre} (à reprendre telle quelle)\n{}\n",
            self.valeur
        );
        for l in &self.justif {
            out.push_str(&format!("- {l}\n"));
        }
        out.push('\n');
        out
    }
}

/// Mots vides ignorés par la sélection lexicale.
const VIDES: &[&str] = &[
    "the", "a", "an", "did", "do", "does", "i", "my", "me", "of", "to", "in", "on", "for", "and",
    "how", "many", "much", "what", "which", "when", "where", "who", "have", "has", "had", "was",
    "were", "is", "are", "you", "your", "about", "with", "at", "from", "by", "that", "this", "it",
    "be", "been", "as", "or", "if", "not", "all", "total", "tot", "combien", "de", "des", "du",
    "la", "le", "les", "un", "une", "et", "en", "que", "qui", "je", "ai", "mon", "ma", "mes",
    "pour", "sur", "dans", "au", "aux", "est", "sont", "avec", "par", "over", "time", "times",
    "most", "more", "any", "some", "there", "their", "them", "they", "we",
];

static MONTANT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\$\s?(\d[\d,]*(?:\.\d+)?)|\b(\d[\d,]*(?:\.\d+)?)\s*(?:dollars?|usd|€)\b")
        .expect("regex montant constante")
});

fn mots_utiles(question: &str) -> Vec<String> {
    question
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|m| m.len() >= 3 && !VIDES.contains(m))
        .map(str::to_string)
        .collect()
}

fn score(o: &Occurrence, mots: &[String]) -> usize {
    let t = format!("{} {} {}", o.quoi, o.sujet, o.citation).to_lowercase();
    mots.iter().filter(|m| t.contains(m.as_str())).count()
}

/// Les occurrences pertinentes : au moins un mot de la question, les plus proches d'abord.
fn pertinents<'a>(reg: &'a Registre, mots: &[String]) -> Vec<&'a Occurrence> {
    let mut v: Vec<(&Occurrence, usize)> = reg
        .occurrences
        .iter()
        .filter_map(|o| {
            let s = score(o, mots);
            (s > 0).then_some((o, s))
        })
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.date.cmp(&b.0.date)));
    v.into_iter().take(30).map(|(o, _)| o).collect()
}

fn nombre(s: &str) -> Option<f64> {
    s.replace(',', "").parse::<f64>().ok()
}

fn fmt(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v:.2}")
    }
}

/// Classe la question et exécute le calcul ; `None` si le code n'a rien à répondre.
pub fn executer(evs: &[Event], question: &str) -> Option<Reponse> {
    executer_registre(&Registre::from_events(evs), question)
}

/// Idem, sur les lignes déjà construites (voie sans sessions de `lecture::contexte`).
pub fn executer_lignes(lignes: &[crate::lecture::Ligne], question: &str) -> Option<Reponse> {
    let occurrences: Vec<Occurrence> = lignes
        .iter()
        .map(|l| Occurrence {
            repere: l.repere.clone(),
            date: l.date.clone(),
            sujet: l.sujet.clone(),
            quoi: l.texte.clone(),
            statut: "fait".to_string(),
            citation: String::new(),
            source: "ligne".to_string(),
            espace: String::new(),
        })
        .collect();
    let reg = Registre {
        occurrences,
        problems: Vec::new(),
    };
    executer_registre(&reg, question)
}

fn executer_registre(reg: &Registre, question: &str) -> Option<Reponse> {
    if reg.occurrences.is_empty() {
        return None;
    }
    let q = question.to_lowercase();
    let mots = mots_utiles(question);
    if mots.is_empty() {
        return None;
    }
    let p = pertinents(reg, &mots);
    if p.is_empty() {
        return None;
    }

    let veut_somme = q.contains("how much") || q.contains("total") || q.contains("combien");
    let veut_comptage = q.contains("how many") || q.contains("number of") || q.contains("combien");
    let veut_ordre = q.contains("first")
        || q.contains("order")
        || q.contains("earliest")
        || q.contains("latest")
        || q.contains("before")
        || q.contains("after");

    if veut_somme {
        let mut total = 0.0f64;
        let mut justif = Vec::new();
        for o in &p {
            let texte = format!("{} {}", o.quoi, o.citation);
            let mut vus: Vec<f64> = Vec::new();
            for c in MONTANT.captures_iter(&texte) {
                let brut = c
                    .get(1)
                    .or_else(|| c.get(2))
                    .map(|m| m.as_str())
                    .unwrap_or("");
                if let Some(v) = nombre(brut) {
                    if !vus.iter().any(|x| (x - v).abs() < 1e-9) {
                        vus.push(v);
                    }
                }
            }
            if !vus.is_empty() {
                for v in &vus {
                    total += v;
                }
                justif.push(format!(
                    "[{}] {} — {} $",
                    o.date,
                    o.quoi,
                    vus.iter().map(|v| fmt(*v)).collect::<Vec<_>>().join(" + ")
                ));
            }
        }
        if total > 0.0 {
            return Some(Reponse {
                classe: Classe::Somme,
                valeur: format!("{} $ au total", fmt(total)),
                justif,
            });
        }
    }

    if veut_comptage {
        let justif: Vec<String> = p
            .iter()
            .take(25)
            .map(|o| format!("[{}] {}", o.date, o.quoi))
            .collect();
        return Some(Reponse {
            classe: Classe::Comptage,
            valeur: format!("{} occurrence(s) pertinente(s)", p.len()),
            justif,
        });
    }

    if veut_ordre {
        let mut tri: Vec<&Occurrence> = p.clone();
        tri.sort_by(|a, b| a.date.cmp(&b.date));
        let justif: Vec<String> = tri
            .iter()
            .take(25)
            .map(|o| format!("[{}] {}", o.date, o.quoi))
            .collect();
        return Some(Reponse {
            classe: Classe::Ordre,
            valeur: format!("du plus ancien au plus récent ({} occurrences)", tri.len()),
            justif,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Journal;

    fn tmp(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!(
            "anima-reponse-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn occ(j: &Journal, date: &str, sujet: &str, quoi: &str) {
        crate::registre::ajouter(j, date, sujet, quoi, "fait", "", "t").unwrap();
    }

    #[test]
    fn la_somme_additionne_les_montants_des_occurrences() {
        let d = tmp("somme");
        let j = Journal::in_home(&d);
        occ(&j, "2023-05-01", "bike", "bought bike lights for $40");
        occ(&j, "2023-05-02", "bike", "bought a helmet for $120");
        occ(&j, "2023-05-03", "bike", "replaced the chain for $25");
        let evs = j.read_all().unwrap();
        let r = executer(&evs, "How much did I spend on my bike in total?").unwrap();
        assert_eq!(r.classe, Classe::Somme);
        assert_eq!(r.valeur, "185 $ au total");
        assert!(r.bloc().contains("REPONSE DU CODE"));
    }

    #[test]
    fn le_comptage_liste_et_compte() {
        let d = tmp("compte");
        let j = Journal::in_home(&d);
        occ(&j, "2023-04-01", "jardin", "planted a tomato");
        occ(&j, "2023-04-02", "jardin", "planted another tomato");
        occ(&j, "2023-04-03", "bike", "bought a bike");
        let evs = j.read_all().unwrap();
        let r = executer(&evs, "How many tomato plants did I plant?").unwrap();
        assert_eq!(r.classe, Classe::Comptage);
        assert!(r.valeur.starts_with("2 "));
    }

    #[test]
    fn l_ordre_trie_par_date() {
        let d = tmp("ordre");
        let j = Journal::in_home(&d);
        occ(&j, "2023-05-20", "trip", "camping at Yosemite");
        occ(&j, "2023-03-10", "trip", "hike at Muir Woods");
        occ(&j, "2023-04-20", "trip", "road trip Big Sur");
        let evs = j.read_all().unwrap();
        let r = executer(
            &evs,
            "Which trip did I plan first: Muir Woods, Big Sur or Yosemite?",
        )
        .unwrap();
        assert_eq!(r.classe, Classe::Ordre);
        let i_muir = r.justif.iter().position(|l| l.contains("Muir")).unwrap();
        let i_big = r.justif.iter().position(|l| l.contains("Big Sur")).unwrap();
        let i_yos = r
            .justif
            .iter()
            .position(|l| l.contains("Yosemite"))
            .unwrap();
        assert!(i_muir < i_big && i_big < i_yos);
    }
}
