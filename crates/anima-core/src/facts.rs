//! Temporal facts — the in-memory view rebuilt from the journal, and the write operations.
//!
//! A fact = a `fait_cree` event (object = F-…). It is never erased: it is supplanted
//! (`fait_supplante`), set aside (`fait_ecarte`) or left to sleep (`fait_dormant`).
//! Truth fields (Q14 A): `preuve`, `contestations`, `origines`, `reserves`, `type` (fait|recit).
//! `valide_jusqu_a` is the date from which the fact no longer holds (excluded from "true at").

use crate::journal::{Event, Journal};
use crate::refs;
use crate::RefKind;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum Preuve {
    Demontre,
    #[default]
    Etabli,
    Rapporte,
    Conteste,
}

impl Preuve {
    pub fn parse(s: &str) -> Option<Preuve> {
        match s.trim().to_lowercase().as_str() {
            "demontre" | "démontré" => Some(Preuve::Demontre),
            "etabli" | "établi" => Some(Preuve::Etabli),
            "rapporte" | "rapporté" => Some(Preuve::Rapporte),
            "conteste" | "contesté" => Some(Preuve::Conteste),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Preuve::Demontre => "demontre",
            Preuve::Etabli => "etabli",
            Preuve::Rapporte => "rapporte",
            Preuve::Conteste => "conteste",
        }
    }
    pub fn libelle(self) -> &'static str {
        match self {
            Preuve::Demontre => "démontré",
            Preuve::Etabli => "établi",
            Preuve::Rapporte => "rapporté",
            Preuve::Conteste => "contesté",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum Statut {
    #[default]
    Vive,
    Supplantee,
    Dormante,
    Ecartee,
}
impl Statut {
    pub fn as_str(self) -> &'static str {
        match self {
            Statut::Vive => "vive",
            Statut::Supplantee => "supplantee",
            Statut::Dormante => "dormante",
            Statut::Ecartee => "ecartee",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum TypeFait {
    #[default]
    Fait,
    Recit,
    Etat,
    Evenement,
    Preference,
    Plan,
    Assistant,
}
impl TypeFait {
    pub fn parse(s: &str) -> Option<TypeFait> {
        match s.trim().to_lowercase().as_str() {
            "fait" => Some(TypeFait::Fait),
            "recit" | "récit" => Some(TypeFait::Recit),
            "etat" | "état" => Some(TypeFait::Etat),
            "evenement" | "événement" | "évènement" => Some(TypeFait::Evenement),
            "preference" | "préférence" => Some(TypeFait::Preference),
            "plan" => Some(TypeFait::Plan),
            "assistant" => Some(TypeFait::Assistant),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            TypeFait::Fait => "fait",
            TypeFait::Recit => "recit",
            TypeFait::Etat => "etat",
            TypeFait::Evenement => "evenement",
            TypeFait::Preference => "preference",
            TypeFait::Plan => "plan",
            TypeFait::Assistant => "assistant",
        }
    }
    /// Un evenement ne se supplante jamais : il reste, c'est l'etat qui change.
    pub fn supplante(self) -> bool {
        !matches!(self, TypeFait::Evenement)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Contestation {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub par: String,
    #[serde(default)]
    pub texte: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fact {
    pub id: String,
    pub sujet: String,
    pub texte: String,
    #[serde(default)]
    pub statut: Statut,
    #[serde(default)]
    pub preuve: Preuve,
    #[serde(default)]
    pub r#type: TypeFait,
    #[serde(default)]
    pub valide_du: String,
    #[serde(default)]
    pub valide_jusqu_a: String,
    #[serde(default)]
    pub contestations: Vec<Contestation>,
    #[serde(default)]
    pub origines: Vec<String>,
    #[serde(default)]
    pub reserves: Vec<String>,
    #[serde(default)]
    pub remplace: String,
    #[serde(default)]
    pub remplace_par: String,
    #[serde(default)]
    pub acteur: String,
    #[serde(default)]
    pub pour_le_compte_de: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub vu: bool,
    /// Contrat de preuve : un fait « non négociable » est toujours servi dans le wake.
    #[serde(default)]
    pub contractuel: bool,
    /// Espace d'appartenance : "" (ou "partage") = partagé ; "perso:<acteur>" = privé.
    #[serde(default)]
    pub espace: String,
}

/// Real ISO date `YYYY-MM-DD`.
pub fn date_ok(s: &str) -> bool {
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
}

pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Normalisation for dedup: lowercase, collapsed spaces, trailing punctuation stripped.
pub fn norm(s: &str) -> String {
    let l = s.trim().to_lowercase();
    let collapsed: String = l.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed
        .trim_end_matches([' ', '.', ';', ':', '!'])
        .to_string()
}

pub struct Facts {
    pub facts: Vec<Fact>,
    pub problems: Vec<String>,
}

impl Facts {
    /// Rebuilds the facts state by replaying the journal.
    pub fn from_events(evs: &[Event]) -> Facts {
        let mut out = Facts {
            facts: Vec::new(),
            problems: Vec::new(),
        };
        let mut idx: HashMap<String, usize> = HashMap::new();
        // Rétractations : a `retracte` event (objet = the ref of an event) voids that event.
        let retractees: std::collections::HashSet<String> = evs
            .iter()
            .filter(|e| e.kind == "retracte")
            .filter_map(|e| e.objet.clone())
            .collect();
        for ev in evs {
            if retractees.contains(&ev.ref_) {
                continue;
            }
            let p = &ev.payload;
            match ev.kind.as_str() {
                "fait_cree" => {
                    let id = match ev.objet.clone() {
                        Some(o) if !o.is_empty() => o,
                        _ => {
                            out.problems
                                .push(format!("{} : fait_cree sans objet", ev.ref_));
                            continue;
                        }
                    };
                    if idx.contains_key(&id) {
                        out.problems
                            .push(format!("{} : fait déjà créé {}", ev.ref_, id));
                        continue;
                    }
                    let sujet = ev
                        .sujet
                        .clone()
                        .or_else(|| p.get("sujet").and_then(Value::as_str).map(String::from))
                        .unwrap_or_default();
                    let f = Fact {
                        id: id.clone(),
                        sujet,
                        texte: p
                            .get("texte")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        statut: Statut::Vive,
                        preuve: p
                            .get("preuve")
                            .and_then(Value::as_str)
                            .and_then(Preuve::parse)
                            .unwrap_or(Preuve::Etabli),
                        r#type: p
                            .get("type")
                            .and_then(Value::as_str)
                            .and_then(TypeFait::parse)
                            .unwrap_or(TypeFait::Fait),
                        valide_du: p
                            .get("valide_du")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        valide_jusqu_a: String::new(),
                        contestations: p
                            .get("contestations")
                            .and_then(|v| {
                                serde_json::from_value::<Vec<Contestation>>(v.clone()).ok()
                            })
                            .unwrap_or_default(),
                        origines: str_list(p.get("origines")),
                        reserves: str_list(p.get("reserves")),
                        remplace: p
                            .get("remplace")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        remplace_par: String::new(),
                        acteur: ev.acteur.clone(),
                        pour_le_compte_de: p
                            .get("pour_le_compte_de")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        source: p
                            .get("source")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        tags: str_list(p.get("tags")),
                        vu: p.get("vu").and_then(Value::as_bool).unwrap_or(true),
                        contractuel: p
                            .get("contractuel")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                        espace: p
                            .get("espace")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    };
                    idx.insert(id, out.facts.len());
                    out.facts.push(f);
                }
                "fait_supplante" => {
                    let old_id = ev.objet.clone().unwrap_or_default();
                    let par = p
                        .get("par")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let le = p
                        .get("le")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    match idx.get(&old_id).copied() {
                        Some(i) => {
                            out.facts[i].statut = Statut::Supplantee;
                            out.facts[i].valide_jusqu_a = le;
                            out.facts[i].remplace_par = par.clone();
                        }
                        None => out
                            .problems
                            .push(format!("{} : supplante {} inconnu", ev.ref_, old_id)),
                    }
                    match idx.get(&par).copied() {
                        Some(j) => out.facts[j].remplace = old_id,
                        None => out
                            .problems
                            .push(format!("{} : remplaçant {} inconnu", ev.ref_, par)),
                    }
                }
                "conteste" => {
                    let id = ev.objet.clone().unwrap_or_default();
                    let par = p
                        .get("par")
                        .and_then(Value::as_str)
                        .unwrap_or(&ev.acteur)
                        .to_string();
                    let le = p
                        .get("le")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let texte = p
                        .get("texte")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    match idx.get(&id).copied() {
                        Some(i) => out.facts[i].contestations.push(Contestation {
                            date: le,
                            par,
                            texte,
                        }),
                        None => out
                            .problems
                            .push(format!("{} : conteste {} inconnu", ev.ref_, id)),
                    }
                }
                "fait_promu" => {
                    let id = ev.objet.clone().unwrap_or_default();
                    match idx.get(&id).copied() {
                        Some(i) => out.facts[i].espace = String::new(),
                        None => out
                            .problems
                            .push(format!("{} : promu {} inconnu", ev.ref_, id)),
                    }
                }
                "fait_ecarte" => {
                    let id = ev.objet.clone().unwrap_or_default();
                    let le = p
                        .get("le")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    if let Some(&i) = idx.get(&id) {
                        out.facts[i].statut = Statut::Ecartee;
                        if out.facts[i].valide_jusqu_a.is_empty() {
                            out.facts[i].valide_jusqu_a = le;
                        }
                    } else {
                        out.problems
                            .push(format!("{} : écarte {} inconnu", ev.ref_, id));
                    }
                }
                "fait_dormant" => {
                    let id = ev.objet.clone().unwrap_or_default();
                    if let Some(&i) = idx.get(&id) {
                        out.facts[i].statut = Statut::Dormante;
                    } else {
                        out.problems
                            .push(format!("{} : endort {} inconnu", ev.ref_, id));
                    }
                }
                "fait_reveille" => {
                    let id = ev.objet.clone().unwrap_or_default();
                    if let Some(&i) = idx.get(&id) {
                        if out.facts[i].statut == Statut::Dormante {
                            out.facts[i].statut = Statut::Vive;
                        }
                    } else {
                        out.problems
                            .push(format!("{} : réveille {} inconnu", ev.ref_, id));
                    }
                }
                "preuve_apportee" => {
                    let id = ev.objet.clone().unwrap_or_default();
                    if let Some(&i) = idx.get(&id) {
                        if let Some(pr) = p
                            .get("preuve")
                            .and_then(Value::as_str)
                            .and_then(Preuve::parse)
                        {
                            out.facts[i].preuve = pr;
                        }
                    } else {
                        out.problems
                            .push(format!("{} : preuve pour {} inconnu", ev.ref_, id));
                    }
                }
                "fait_contrat" => {
                    let id = ev.objet.clone().unwrap_or_default();
                    let on = p
                        .get("contractuel")
                        .and_then(Value::as_bool)
                        .unwrap_or(true);
                    if let Some(&i) = idx.get(&id) {
                        out.facts[i].contractuel = on;
                    } else {
                        out.problems
                            .push(format!("{} : contrat pour {} inconnu", ev.ref_, id));
                    }
                }
                _ => {}
            }
        }
        out
    }

    pub fn get(&self, id: &str) -> Option<&Fact> {
        self.facts.iter().find(|f| f.id == id)
    }

    pub fn vivants(&self) -> Vec<&Fact> {
        self.facts
            .iter()
            .filter(|f| f.statut == Statut::Vive)
            .collect()
    }

    /// The facts visible to `lecteur`: the shared space ("") plus its own private space
    /// (`perso:<lecteur>`); a `humain` actor sees everything.
    pub fn pour(&self, reg: &crate::acteurs::Registre, lecteur: &str) -> Facts {
        Facts {
            facts: self
                .facts
                .iter()
                .filter(|f| reg.voit(lecteur, &f.espace))
                .cloned()
                .collect(),
            problems: self.problems.clone(),
        }
    }

    pub fn par_sujet(&self, sujet: &str, tous: bool) -> Vec<&Fact> {
        self.facts
            .iter()
            .filter(|f| f.sujet == sujet && (tous || f.statut == Statut::Vive))
            .collect()
    }

    /// True at that date: born at the latest that day, and not yet past its end.
    pub fn valide_a(f: &Fact, date: &str) -> bool {
        if f.valide_du.is_empty() || f.valide_du.as_str() > date {
            return false;
        }
        f.valide_jusqu_a.is_empty() || date < f.valide_jusqu_a.as_str()
    }

    /// "What was true at <date>?" — facts valid at that date (all topics, or one topic).
    pub fn vrai_au(&self, date: &str, sujet: Option<&str>) -> Vec<&Fact> {
        self.facts
            .iter()
            .filter(|f| Self::valide_a(f, date) && sujet.map(|s| f.sujet == s).unwrap_or(true))
            .collect()
    }

    /// Facts learned that day (valide_du == date).
    pub fn appris_le(&self, date: &str) -> Vec<&Fact> {
        self.facts.iter().filter(|f| f.valide_du == date).collect()
    }
}

fn str_list(v: Option<&Value>) -> Vec<String> {
    v.and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|i| i.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// Sheet for a topic: living facts (newest to oldest), then the history.
pub fn fiche_sujet(st: &Facts, sujet: &str) -> Option<String> {
    let mut fs: Vec<&Fact> = st.facts.iter().filter(|f| f.sujet == sujet).collect();
    if fs.is_empty() {
        return None;
    }
    fs.sort_by(|a, b| {
        (b.valide_du.as_str(), b.id.as_str()).cmp(&(a.valide_du.as_str(), a.id.as_str()))
    });
    let vivants = fs.iter().filter(|f| f.statut == Statut::Vive).count();
    let mut out = format!("{sujet} — {vivants} fait(s) vivant(s) sur {}\n", fs.len());
    out.push_str("## Faits vivants\n");
    for f in fs.iter().filter(|f| f.statut == Statut::Vive) {
        out.push_str(&format!(
            "- [{}] {} {} [{}]{}\n",
            f.valide_du,
            f.preuve.libelle(),
            f.texte,
            f.id,
            if f.remplace.is_empty() {
                String::new()
            } else {
                format!(" (remplace {})", f.remplace)
            }
        ));
    }
    let hist: Vec<&&Fact> = fs.iter().filter(|f| f.statut != Statut::Vive).collect();
    if !hist.is_empty() {
        out.push_str("## Historique\n");
        for f in hist {
            out.push_str(&format!(
                "- [{}] [{}] {} [{}]{}\n",
                f.valide_du,
                f.statut.as_str(),
                f.texte,
                f.id,
                if f.remplace_par.is_empty() {
                    String::new()
                } else {
                    format!(" → {}", f.remplace_par)
                }
            ));
        }
    }
    Some(out)
}

/// Living facts of the same topic that are nearly identical (word Jaccard ≥ 0.85) — parity with `find_similar`.
pub fn similaires(st: &Facts, sujet: &str, texte: &str) -> Vec<String> {
    fn tokens(s: &str) -> std::collections::HashSet<String> {
        let mut out = String::with_capacity(s.len());
        for c in s.to_lowercase().chars() {
            let c2 = match c {
                'à' | 'â' | 'ä' => 'a',
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'î' | 'ï' => 'i',
                'ô' | 'ö' => 'o',
                'ù' | 'û' | 'ü' => 'u',
                'ç' => 'c',
                'œ' => 'o',
                _ => c,
            };
            out.push(c2);
        }
        out.split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.chars().count() >= 3)
            .map(String::from)
            .collect()
    }
    let tw = tokens(texte);
    if tw.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<(f64, String)> = Vec::new();
    for f in st
        .facts
        .iter()
        .filter(|f| f.sujet == sujet && f.statut == Statut::Vive)
    {
        let fw = tokens(&f.texte);
        if fw.is_empty() {
            continue;
        }
        let inter = fw.intersection(&tw).count() as f64;
        let union = fw.union(&tw).count() as f64;
        let j = inter / union.max(1.0);
        if j >= 0.85 {
            out.push((j, f.id.clone()));
        }
    }
    out.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    out.into_iter().map(|(_, id)| id).collect()
}

/// Fields of a fact to create.
#[derive(Clone, Debug)]
pub struct NewFact {
    pub sujet: String,
    pub texte: String,
    pub valide_du: String,
    pub preuve: Preuve,
    pub r#type: TypeFait,
    pub origines: Vec<String>,
    pub reserves: Vec<String>,
    pub source: String,
    pub tags: Vec<String>,
    pub vu: bool,
    pub remplace: String,
    pub acteur: String,
    pub pour_le_compte_de: String,
    pub espace: String,
}

impl Default for NewFact {
    fn default() -> Self {
        NewFact {
            sujet: String::new(),
            texte: String::new(),
            valide_du: String::new(),
            preuve: Preuve::Etabli,
            r#type: TypeFait::Fait,
            origines: Vec::new(),
            reserves: Vec::new(),
            source: String::new(),
            tags: Vec::new(),
            vu: true,
            remplace: String::new(),
            acteur: "A-2".to_string(),
            pour_le_compte_de: String::new(),
            espace: String::new(),
        }
    }
}

/// Checks an actor's authority against the registry in the journal's home
/// (`~/.anima/acteurs.json`; the default registry when the file does not exist).
pub fn verifier_autorite(j: &Journal, acteur: &str, action: &str) -> Result<(), String> {
    let home = j.path.parent().unwrap_or_else(|| std::path::Path::new("."));
    crate::acteurs::charger(home).peut(acteur, action)
}

/// Creates a fact (or returns the existing one if the same text is already there).
/// Returns (id, created). With `remplace`, the new one supplants the old one (same topic required).
/// Contrôles d'avant écriture : autorité, espace demandé, politique d'espaces, champs.
fn garde_creation(j: &Journal, nf: &NewFact) -> Result<(String, String), String> {
    match verifier_autorite(j, &nf.acteur, "ecriture") {
        Ok(()) => {}
        Err(e) => {
            // An actor without the authority may still write for the account of one who has it.
            if nf.pour_le_compte_de.is_empty() {
                return Err(e);
            }
            verifier_autorite(j, &nf.pour_le_compte_de, "ecriture")?;
        }
    }
    if !nf.espace.is_empty() && nf.espace != "partage" {
        let attendu = format!("perso:{}", nf.acteur);
        if nf.espace != attendu {
            return Err(format!(
                "espace invalide : {} (attendu « partage » ou « perso:{} »)",
                nf.espace, nf.acteur
            ));
        }
    }
    // Politique par espace : un acteur qui a déclaré ses espaces ne peut écrire que là
    // (l'espace vide vaut « partage »). Sans déclaration : la règle historique s'applique.
    {
        let home = j.path.parent().unwrap_or_else(|| std::path::Path::new("."));
        let reg = crate::acteurs::charger(home);
        let ecrivain = if nf.pour_le_compte_de.is_empty() {
            nf.acteur.as_str()
        } else {
            nf.pour_le_compte_de.as_str()
        };
        reg.peut_ecrire_dans(ecrivain, &nf.espace)?;
    }
    let sujet = nf.sujet.trim().to_string();
    let texte = nf.texte.trim().to_string();
    if sujet.is_empty() || texte.is_empty() {
        return Err("sujet et texte obligatoires".into());
    }
    Ok((sujet, texte))
}

pub fn create(j: &Journal, nf: &NewFact) -> Result<(String, bool), String> {
    let mut evs = j.read_all().map_err(|e| e.to_string())?;
    let state = Facts::from_events(&evs);
    create_sur(j, nf, &mut evs, &state)
}

/// Même chose que `create`, mais sur un tampon d'événements déjà relu : le journal n'est
/// pas relu (rebuilds en lot : une seule lecture au lieu d'une par fait). Le tampon reçoit
/// les événements écrits, pour que l'appelant tienne son état à jour.
pub fn create_sur(
    j: &Journal,
    nf: &NewFact,
    evs: &mut Vec<Event>,
    state: &Facts,
) -> Result<(String, bool), String> {
    let (sujet_s, texte_s) = garde_creation(j, nf)?;
    let sujet: &str = &sujet_s;
    let texte: &str = &texte_s;
    for f in &state.facts {
        if f.sujet == sujet && norm(&f.texte) == norm(texte) {
            return Ok((f.id.clone(), false));
        }
    }
    if !nf.remplace.is_empty() {
        match state.get(&nf.remplace) {
            None => return Err(format!("fait remplaçant introuvable : {}", nf.remplace)),
            Some(old) => {
                if old.sujet != sujet {
                    return Err(format!(
                        "sujets différents : {} ≠ {} (un fait ne supplante que dans son sujet)",
                        old.sujet, sujet
                    ));
                }
                if !old.r#type.supplante() {
                    return Err(format!(
                        "un événement ne se supplante pas : {} est un événement (le fait reste ; c'est l'état qui change)",
                        old.id
                    ));
                }
            }
        }
    }
    let valide_du = if nf.valide_du.trim().is_empty() {
        today()
    } else {
        nf.valide_du.trim().to_string()
    };
    if !date_ok(&valide_du) {
        return Err(format!("date invalide : {valide_du}"));
    }
    for o in &nf.origines {
        if !refs::is_valid_ref(o) || !o.starts_with("R-") {
            return Err(format!("origine invalide (attendu R-…) : {o}"));
        }
    }
    let mut id = refs::gen_ref(RefKind::Fait);
    while evs
        .iter()
        .any(|e| e.ref_ == id || e.objet.as_deref() == Some(id.as_str()))
    {
        id = refs::gen_ref(RefKind::Fait);
    }
    let payload = json!({
        "texte": texte,
        "preuve": nf.preuve.as_str(),
        "type": nf.r#type.as_str(),
        "valide_du": valide_du,
        "origines": nf.origines,
        "reserves": nf.reserves,
        "source": nf.source,
        "tags": nf.tags,
        "vu": nf.vu,
        "remplace": nf.remplace,
        "pour_le_compte_de": nf.pour_le_compte_de,
        "espace": nf.espace,
    });
    let ev = j
        .add(
            "fait_cree",
            &nf.acteur,
            Some(&id),
            Some(sujet),
            None,
            payload,
        )
        .map_err(|e| e.to_string())?;
    evs.push(ev);
    if !nf.remplace.is_empty() {
        let ev = j
            .add(
                "fait_supplante",
                &nf.acteur,
                Some(&nf.remplace),
                Some(sujet),
                None,
                json!({"par": id, "le": valide_du}),
            )
            .map_err(|e| e.to_string())?;
        evs.push(ev);
    }
    Ok((id, true))
}
/// Sets a fact aside (removed, not replaced). Never erases it.
pub fn ecarter(j: &Journal, id: &str, motif: &str, acteur: &str) -> Result<(), String> {
    verifier_autorite(j, acteur, "ecriture")?;
    let evs = j.read_all().map_err(|e| e.to_string())?;
    let state = Facts::from_events(&evs);
    let f = state
        .get(id)
        .ok_or_else(|| format!("fait introuvable : {id}"))?;
    if f.statut != Statut::Vive {
        return Err(format!(
            "{id} n'est pas vive (statut {})",
            f.statut.as_str()
        ));
    }
    let sujet = f.sujet.clone();
    j.add(
        "fait_ecarte",
        acteur,
        Some(id),
        Some(&sujet),
        None,
        json!({"le": today(), "motif": motif}),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Puts a fact to sleep (out of wake, without erasing it).
pub fn dormir(j: &Journal, id: &str, acteur: &str) -> Result<(), String> {
    verifier_autorite(j, acteur, "ecriture")?;
    let evs = j.read_all().map_err(|e| e.to_string())?;
    let state = Facts::from_events(&evs);
    let f = state
        .get(id)
        .ok_or_else(|| format!("fait introuvable : {id}"))?;
    let sujet = f.sujet.clone();
    j.add(
        "fait_dormant",
        acteur,
        Some(id),
        Some(&sujet),
        None,
        json!({"le": today()}),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Réveille un fait dormant : il redevient servi par le contexte par défaut.
pub fn reveiller(j: &Journal, id: &str, acteur: &str) -> Result<(), String> {
    verifier_autorite(j, acteur, "ecriture")?;
    let evs = j.read_all().map_err(|e| e.to_string())?;
    let state = Facts::from_events(&evs);
    let f = state
        .get(id)
        .ok_or_else(|| format!("fait introuvable : {id}"))?;
    if f.statut != Statut::Dormante {
        return Err(format!("{id} n'est pas dormant"));
    }
    let sujet = f.sujet.clone();
    j.add(
        "fait_reveille",
        acteur,
        Some(id),
        Some(&sujet),
        None,
        json!({"le": today()}),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// A contestation: another actor disputes a living fact. The fact stays alive, flagged.
pub fn contester(j: &Journal, id: &str, texte: &str, acteur: &str) -> Result<(), String> {
    verifier_autorite(j, acteur, "ecriture")?;
    let evs = j.read_all().map_err(|e| e.to_string())?;
    let state = Facts::from_events(&evs);
    let f = state
        .get(id)
        .ok_or_else(|| format!("fait introuvable : {id}"))?;
    let sujet = f.sujet.clone();
    j.add(
        "conteste",
        acteur,
        Some(id),
        Some(&sujet),
        None,
        json!({"le": today(), "par": acteur, "texte": texte}),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Retracts one journal event (by its ref `R-…`): it is voided on replay — never deleted
/// — and what it displaced (a supplanted fact, a proof) comes back as it was.
pub fn retracte(j: &Journal, ref_event: &str, motif: &str, acteur: &str) -> Result<(), String> {
    verifier_autorite(j, acteur, "retracter")?;
    let evs = j.read_all().map_err(|e| e.to_string())?;
    let cible = evs
        .iter()
        .find(|e| e.ref_ == ref_event)
        .ok_or_else(|| format!("événement introuvable : {ref_event}"))?;
    if evs
        .iter()
        .any(|e| e.kind == "retracte" && e.objet.as_deref() == Some(ref_event))
    {
        return Err(format!("{ref_event} est déjà rétracté"));
    }
    j.add(
        "retracte",
        acteur,
        Some(ref_event),
        cible.sujet.as_deref(),
        None,
        json!({"le": today(), "motif": motif}),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Promotes a fact from a private space to the shared one (validation authority only).
pub fn promouvoir(j: &Journal, id: &str, acteur: &str) -> Result<(), String> {
    verifier_autorite(j, acteur, "promouvoir")?;
    let evs = j.read_all().map_err(|e| e.to_string())?;
    let state = Facts::from_events(&evs);
    let f = state
        .get(id)
        .ok_or_else(|| format!("fait introuvable : {id}"))?;
    if f.espace.is_empty() || f.espace == "partage" {
        return Err(format!("{id} est déjà dans l'espace partagé"));
    }
    let sujet = f.sujet.clone();
    j.add(
        "fait_promu",
        acteur,
        Some(id),
        Some(&sujet),
        None,
        json!({"le": today()}),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Adds a proof (raises the proof level; dated by the event).
pub fn ajouter_preuve(
    j: &Journal,
    id: &str,
    preuve: Preuve,
    ref_source: &str,
    acteur: &str,
) -> Result<(), String> {
    verifier_autorite(j, acteur, "ecriture")?;
    let evs = j.read_all().map_err(|e| e.to_string())?;
    let state = Facts::from_events(&evs);
    let f = state
        .get(id)
        .ok_or_else(|| format!("fait introuvable : {id}"))?;
    let sujet = f.sujet.clone();
    j.add(
        "preuve_apportee",
        acteur,
        Some(id),
        Some(&sujet),
        None,
        json!({"preuve": preuve.as_str(), "ref": ref_source}),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Facts lint: zero anomalies.
pub fn lint(facts: &Facts) -> Vec<String> {
    let mut out = Vec::new();
    out.extend(facts.problems.iter().cloned());
    let ids: HashSet<&str> = facts.facts.iter().map(|f| f.id.as_str()).collect();
    if ids.len() != facts.facts.len() {
        out.push("identifiants de faits dupliqués".to_string());
    }
    for f in &facts.facts {
        if f.sujet.trim().is_empty() {
            out.push(format!("{} : sujet vide", f.id));
        }
        if f.texte.trim().is_empty() {
            out.push(format!("{} : texte vide", f.id));
        }
        if !f.valide_du.is_empty() && !date_ok(&f.valide_du) {
            out.push(format!("{} : valide_du invalide ({})", f.id, f.valide_du));
        }
        if !f.valide_jusqu_a.is_empty() && !date_ok(&f.valide_jusqu_a) {
            out.push(format!(
                "{} : valide_jusqu_a invalide ({})",
                f.id, f.valide_jusqu_a
            ));
        }
        if !f.valide_jusqu_a.is_empty() && f.valide_jusqu_a.as_str() < f.valide_du.as_str() {
            out.push(format!("{} : valide_jusqu_a < valide_du", f.id));
        }
        match f.statut {
            Statut::Supplantee => {
                if f.remplace_par.is_empty() {
                    out.push(format!("{} : supplée sans remplaçant", f.id));
                } else if !ids.contains(f.remplace_par.as_str()) {
                    out.push(format!(
                        "{} : remplace_par inconnu ({})",
                        f.id, f.remplace_par
                    ));
                }
                if f.valide_jusqu_a.is_empty() {
                    out.push(format!("{} : supplée sans date de fin", f.id));
                }
            }
            Statut::Ecartee => {
                if f.remplace_par.is_empty() && f.valide_jusqu_a.is_empty() {
                    out.push(format!("{} : écartée sans date de fin", f.id));
                }
            }
            Statut::Vive => {
                if !f.valide_jusqu_a.is_empty() {
                    out.push(format!("{} : vive avec une date de fin", f.id));
                }
            }
            Statut::Dormante => {}
        }
        if !f.remplace.is_empty() && !ids.contains(f.remplace.as_str()) {
            out.push(format!("{} : remplace inconnu ({})", f.id, f.remplace));
        }
        if !f.remplace_par.is_empty() {
            if let Some(n) = facts.get(&f.remplace_par) {
                if n.remplace != f.id {
                    out.push(format!(
                        "{} : {}.remplace ne pointe pas vers lui",
                        f.id, n.id
                    ));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tmp_journal(tag: &str) -> Journal {
        let dir = std::env::temp_dir().join(format!(
            "anima-facts-{}-{}-{}",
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
    fn create_and_read() {
        let j = tmp_journal("create");
        let (id, created) = create(
            &j,
            &nf("demo", "Le déploiement est fixé au 15 janvier 2027."),
        )
        .unwrap();
        assert!(created);
        assert!(id.starts_with("F-"));
        assert!(refs::is_valid_ref(&id));
        let st = Facts::from_events(&j.read_all().unwrap());
        let f = st.get(&id).unwrap();
        assert_eq!(f.statut, Statut::Vive);
        assert_eq!(f.preuve, Preuve::Etabli);
        assert_eq!(f.sujet, "demo");
    }

    #[test]
    fn dedup_ignores_case_and_trailing_punct() {
        let j = tmp_journal("dedup");
        let (id1, _) = create(
            &j,
            &nf("demo", "Le déploiement est fixé au 15 janvier 2027."),
        )
        .unwrap();
        let (id2, created2) = create(
            &j,
            &nf("demo", "  le déploiement est fixé au 15 janvier 2027. "),
        )
        .unwrap();
        assert_eq!(id1, id2);
        assert!(!created2);
        assert_eq!(j.read_all().unwrap().len(), 1);
    }

    #[test]
    fn supplante_keeps_old_with_dates() {
        let j = tmp_journal("suppl");
        let (id1, _) = create(
            &j,
            &nf("demo", "Le déploiement est fixé au 15 janvier 2027."),
        )
        .unwrap();
        let mut n2 = nf("demo", "Le déploiement est reporté au 22 janvier 2027.");
        n2.remplace = id1.clone();
        let (id2, _) = create(&j, &n2).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let old = st.get(&id1).unwrap();
        let new = st.get(&id2).unwrap();
        assert_eq!(old.statut, Statut::Supplantee);
        assert_eq!(old.remplace_par, id2);
        assert!(!old.valide_jusqu_a.is_empty());
        assert_eq!(new.statut, Statut::Vive);
        assert_eq!(new.remplace, id1);
        assert!(lint(&st).is_empty());
    }

    #[test]
    fn refuses_cross_subject_supplant() {
        let j = tmp_journal("cross");
        let (id1, _) = create(&j, &nf("demo", "Un fait.")).unwrap();
        let mut n2 = nf("autre", "Un autre fait.");
        n2.remplace = id1.clone();
        let e = create(&j, &n2).unwrap_err();
        assert!(e.contains("sujets différents"));
        assert_eq!(j.read_all().unwrap().len(), 1);
    }

    #[test]
    fn un_evenement_ne_se_supplante_pas() {
        let j = tmp_journal("evt");
        let mut n1 = nf("demo", "Réunion le 3 mai à Lyon.");
        n1.r#type = TypeFait::Evenement;
        let (id1, _) = create(&j, &n1).unwrap();
        let mut n2 = nf("demo", "Réunion reportée au 10 mai à Lyon.");
        n2.remplace = id1.clone();
        let e = create(&j, &n2).unwrap_err();
        assert!(e.contains("événement"), "{}", e);
        assert_eq!(j.read_all().unwrap().len(), 1);
        // l'état, lui, se supplante
        let mut e1 = nf("demo", "L'atelier est à Lyon.");
        e1.r#type = TypeFait::Etat;
        let (ide1, _) = create(&j, &e1).unwrap();
        let mut e2 = nf("demo", "L'atelier est à Paris.");
        e2.r#type = TypeFait::Etat;
        e2.remplace = ide1.clone();
        assert!(create(&j, &e2).is_ok());
    }

    #[test]
    fn type_riche_parse_et_ecrit() {
        for (t, s) in [
            (TypeFait::Etat, "etat"),
            (TypeFait::Evenement, "evenement"),
            (TypeFait::Preference, "preference"),
            (TypeFait::Plan, "plan"),
            (TypeFait::Assistant, "assistant"),
        ] {
            assert_eq!(TypeFait::parse(s), Some(t));
            assert_eq!(t.as_str(), s);
        }
        assert_eq!(TypeFait::parse("état"), Some(TypeFait::Etat));
    }

    #[test]
    fn refuses_unknown_replacement_and_bad_date() {
        let j = tmp_journal("bad");
        let mut n2 = nf("demo", "Un fait.");
        n2.remplace = "F-00000000".into();
        assert!(create(&j, &n2).unwrap_err().contains("introuvable"));
        let mut n3 = nf("demo", "Un fait mal daté.");
        n3.valide_du = "2026-13-99".into();
        assert!(create(&j, &n3).unwrap_err().contains("date invalide"));
    }

    #[test]
    fn deduit_sets_vu_false() {
        let j = tmp_journal("deduit");
        let mut n = nf("demo", "Texte déduit.");
        n.vu = false;
        let (id, _) = create(&j, &n).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        assert!(!st.get(&id).unwrap().vu);
    }

    #[test]
    fn ecarte_and_dormir_keep_facts() {
        let j = tmp_journal("ecarte");
        let (id1, _) = create(&j, &nf("demo", "Ce fait-là est abandonné.")).unwrap();
        ecarter(&j, &id1, "abandon", "A-2").unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        assert_eq!(st.get(&id1).unwrap().statut, Statut::Ecartee);
        assert!(st.vivants().is_empty());
        let (id2, _) = create(&j, &nf("demo", "Un fait qui dort.")).unwrap();
        dormir(&j, &id2, "A-2").unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        assert_eq!(st.get(&id2).unwrap().statut, Statut::Dormante);
        assert_eq!(st.facts.len(), 2);
    }

    #[test]
    fn vrai_au_gives_old_and_new_with_dates() {
        let j = tmp_journal("vrai");
        let mut n1 = nf("demo", "Le déploiement est fixé au 15 janvier 2027.");
        n1.valide_du = "2026-12-01".into();
        let (id1, _) = create(&j, &n1).unwrap();
        let mut n2 = nf("demo", "Le déploiement est reporté au 22 janvier 2027.");
        n2.valide_du = "2026-12-22".into();
        n2.remplace = id1.clone();
        let (id2, _) = create(&j, &n2).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let nov = st.vrai_au("2026-11-15", Some("demo"));
        assert!(nov.is_empty());
        let dec = st.vrai_au("2026-12-10", Some("demo"));
        assert_eq!(dec.len(), 1);
        assert_eq!(dec[0].id, id1);
        let now = st.vrai_au("2026-12-22", Some("demo"));
        assert_eq!(now.len(), 1);
        assert_eq!(now[0].id, id2);
        assert_eq!(st.appris_le("2026-12-22").len(), 1);
    }

    #[test]
    fn lint_detects_orphan_link() {
        let j = tmp_journal("lint");
        let (id1, _) = create(&j, &nf("demo", "Un fait.")).unwrap();
        // forged event: supplants towards a non-existent replacement
        j.add(
            "fait_supplante",
            "A-2",
            Some(&id1),
            Some("demo"),
            None,
            json!({"par": "F-ZZZZZZZZ", "le": "2026-12-22"}),
        )
        .unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let l = lint(&st);
        assert!(
            l.iter().any(|m| m.contains("remplace_par inconnu")),
            "{l:?}"
        );
    }

    #[test]
    fn preuve_levels_written_and_raised() {
        let j = tmp_journal("preuve");
        let mut n = nf("demo", "L'amiante provoque le mésothéliome.");
        n.preuve = Preuve::Rapporte;
        let (id, _) = create(&j, &n).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        assert_eq!(st.get(&id).unwrap().preuve, Preuve::Rapporte);
        ajouter_preuve(&j, &id, Preuve::Demontre, "R-AAAAAAAA", "A-2").unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        assert_eq!(st.get(&id).unwrap().preuve, Preuve::Demontre);
    }

    #[test]
    fn fiche_sujet_lists_living_and_history() {
        let j = tmp_journal("fiche_sujet");
        let (old, _) = create(&j, &nf("demo", "Le déploiement est fixé au 15 janvier.")).unwrap();
        let mut n = nf("demo", "Le déploiement est reporté au 22 janvier.");
        n.remplace = old.clone();
        let (new, _) = create(&j, &n).unwrap();
        create(&j, &nf("autre", "Ailleurs.")).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let f = fiche_sujet(&st, "demo").unwrap();
        assert!(f.contains("1 fait(s) vivant(s) sur 2"));
        assert!(f.contains(&new) && f.contains("reporté"));
        assert!(f.contains("## Historique") && f.contains(&old));
        assert!(fiche_sujet(&st, "inconnu").is_none());
    }

    #[test]
    fn acteur_and_pour_compte_de_are_stored() {
        let j = tmp_journal("acteur");
        let mut n = nf("demo", "Le sous-agent a écrit pour A-2.");
        n.acteur = "A-3".into();
        n.pour_le_compte_de = "A-2".into();
        n.source = "s:test".into();
        let (id, _) = create(&j, &n).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let f = st.get(&id).unwrap();
        assert_eq!(f.acteur, "A-3");
        assert_eq!(f.pour_le_compte_de, "A-2");
    }

    #[test]
    fn contester_flags_a_living_fact() {
        let j = tmp_journal("conteste");
        let (id, _) = create(&j, &nf("demo", "Le délai de livraison est de 3 jours.")).unwrap();
        contester(&j, &id, "le fournisseur annonce 7 jours", "A-2").unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let f = st.get(&id).unwrap();
        assert_eq!(f.statut, Statut::Vive);
        assert_eq!(f.contestations.len(), 1);
        assert!(f.contestations[0].texte.contains("7 jours"));
    }

    #[test]
    fn retracte_voids_an_event_and_restores_what_it_displaced() {
        let j = tmp_journal("retracte");
        let (old, _) = create(&j, &nf("demo", "Le déploiement est fixé au 15 janvier.")).unwrap();
        let mut n = nf("demo", "Le déploiement est reporté au 22 janvier.");
        n.remplace = old.clone();
        let (new, _) = create(&j, &n).unwrap();
        let evs = j.read_all().unwrap();
        let supplante = evs
            .iter()
            .find(|e| e.kind == "fait_supplante")
            .expect("événement fait_supplante")
            .ref_
            .clone();
        assert!(
            retracte(&j, &supplante, "erreur d'écriture", "A-2").is_err(),
            "l'humain seul rétracte"
        );
        retracte(&j, &supplante, "erreur d'écriture", "A-1").unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        assert_eq!(st.get(&old).unwrap().statut, Statut::Vive, "l'ancien revit");
        assert_eq!(st.get(&new).unwrap().statut, Statut::Vive);
        assert!(retracte(&j, &supplante, "déjà", "A-1").is_err());
        assert!(retracte(&j, "R-ZZZZZZZZ", "x", "A-1").is_err());
    }

    #[test]
    fn la_promotion_exige_la_validation() {
        let j = tmp_journal("promu");
        let mut n = nf("demo", "Note privée à promouvoir.");
        n.espace = "perso:A-2".into();
        let (id, _) = create(&j, &n).unwrap();
        assert!(
            promouvoir(&j, &id, "A-2").is_err(),
            "A-2 ne peut pas promouvoir"
        );
        promouvoir(&j, &id, "A-1").unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        assert_eq!(st.get(&id).unwrap().espace, "");
        assert!(promouvoir(&j, &id, "A-1").is_err(), "déjà partagé");
    }

    #[test]
    fn les_espaces_ne_fuient_pas() {
        let j = tmp_journal("espace");
        let mut n = nf("demo", "Note privée de A-2.");
        n.espace = "perso:A-2".into();
        let (perso, _) = create(&j, &n).unwrap();
        let (partage, _) = create(&j, &nf("demo", "Note partagée.")).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let reg = crate::acteurs::Registre::par_defaut();
        let vu2 = st.pour(&reg, "A-2");
        assert!(
            vu2.facts.iter().any(|f| f.id == perso) && vu2.facts.iter().any(|f| f.id == partage)
        );
        let vu3 = st.pour(&reg, "A-3");
        assert!(
            vu3.facts.iter().all(|f| f.id != perso),
            "A-3 ne voit pas le privé de A-2"
        );
        assert!(vu3.facts.iter().any(|f| f.id == partage));
        let vu1 = st.pour(&reg, "A-1");
        assert!(
            vu1.facts.iter().any(|f| f.id == perso),
            "l'humain voit tout"
        );
        // un acteur n'écrit pas dans le privé d'un autre
        let mut m = nf("demo", "Tentative d'écriture chez A-3.");
        m.espace = "perso:A-3".into();
        assert!(create(&j, &m).is_err());
    }

    #[test]
    fn un_acteur_sans_autorite_ne_cree_pas_de_fait() {
        let j = tmp_journal("autorite");
        let mut n = nf("demo", "Un sous-agent sans mandat tente d'écrire.");
        n.acteur = "A-3".into();
        let e = create(&j, &n).unwrap_err();
        assert!(e.contains("autorité"), "{e}");
        let mut m = nf("demo", "Le sous-agent écrit pour A-2.");
        m.acteur = "A-3".into();
        m.pour_le_compte_de = "A-2".into();
        assert!(create(&j, &m).is_ok(), "pour le compte de A-2 doit passer");
    }

    #[test]
    fn recit_type_and_origines() {
        let j = tmp_journal("recit");
        let mut n = nf(
            "demo",
            "« L'amiante inerte ne tue pas » (argument industriel).",
        );
        n.r#type = TypeFait::Recit;
        n.origines = vec!["R-BBBBBBBB".into()];
        n.reserves = vec!["le tabac est un co-facteur".into()];
        let (id, _) = create(&j, &n).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let f = st.get(&id).unwrap();
        assert_eq!(f.r#type, TypeFait::Recit);
        assert_eq!(f.origines, vec!["R-BBBBBBBB".to_string()]);
        assert_eq!(f.reserves.len(), 1);
        assert!(lint(&st).is_empty());
    }
}
