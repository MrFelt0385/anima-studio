//! Veille du vault — la « vérité à deux têtes » (vague 2, V2.2).
//!
//! Une note de sujet (`2-Chantiers/*.md`) est la vérité de l'humain (cible, intention,
//! prochain pas, échéance, statut). Le journal est la vérité de ce que l'agent a appris
//! (les faits). Quand l'humain édite une note à la main, ANIMA le voit : au prochain
//! `anima veille`, chaque champ modifié devient un événement `sujet_maj` (avant → après,
//! daté, re-chaîné) — et un fichier ajouté un `sujet_cree`, un fichier disparu un `archivage`.
//!
//! Règle de conflit : la note gagne sur ses champs (le cockpit du sujet) ; le fait n'est
//! jamais réécrit par la note — il reste, avec sa preuve. Personne n'écrase personne.
//!
//! État : `~/.anima/vault_state.json` (par fichier : empreinte SHA-256 + champs du frontmatter).

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::journal::Journal;
use crate::sujets::charger_sujets;

pub const CHAMPS_SUIVIS: &[&str] = &[
    "topic",
    "title",
    "status",
    "horizon",
    "domaine",
    "last_touch",
    "prochain_pas",
    "cible",
    "intention",
    "echeance",
    "chaud",
];

#[derive(Debug)]
pub struct Change {
    pub fichier: String,
    pub topic: String,
    pub champ: String,
    pub avant: String,
    pub apres: String,
}

#[derive(Debug, Default)]
pub struct Rapport {
    pub baseline: bool,
    pub fichiers_scannes: usize,
    pub changes: Vec<Change>,
    pub nouveaux: Vec<String>,
    pub disparus: Vec<String>,
    pub events: Vec<String>,
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

pub fn etat_path(home: &Path) -> std::path::PathBuf {
    home.join("vault_state.json")
}

fn etat_lire(home: &Path) -> Value {
    std::fs::read_to_string(etat_path(home))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({ "files": {} }))
}

fn etat_ecrire(home: &Path, v: &Value) -> Result<(), String> {
    if let Some(p) = etat_path(home).parent() {
        let _ = std::fs::create_dir_all(p);
    }
    std::fs::write(
        etat_path(home),
        serde_json::to_string_pretty(v).unwrap_or_default(),
    )
    .map_err(|e| e.to_string())
}

/// Snapshot of the vault: file name → { sha, topic, champs: {champ: valeur} }.
pub fn scanner(dir: &Path) -> Value {
    let mut files = Map::new();
    for s in charger_sujets(dir) {
        let nom = Path::new(&s.fichier)
            .file_name()
            .map(|x| x.to_string_lossy().to_string())
            .unwrap_or_else(|| s.topic.clone());
        let brut = std::fs::read(&s.fichier).unwrap_or_default();
        let sha = hex(&Sha256::digest(&brut));
        let mut champs = Map::new();
        let v = serde_json::to_value(&s).unwrap_or(Value::Null);
        if let Some(obj) = v.as_object() {
            for c in CHAMPS_SUIVIS {
                let val = obj
                    .get(*c)
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                champs.insert((*c).to_string(), json!(val));
            }
        }
        files.insert(
            nom,
            json!({ "sha": sha, "topic": s.topic, "champs": champs }),
        );
    }
    json!({ "files": files })
}

fn champ_str(v: &Value, c: &str) -> String {
    v.get("champs")
        .and_then(|x| x.get(c))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

/// Compare the vault against the stored state. Does not write anything.
pub fn diff(ancien: &Value, nouveau: &Value) -> (Vec<Change>, Vec<String>, Vec<String>) {
    let mut changes = Vec::new();
    let mut nouveaux = Vec::new();
    let mut disparus = Vec::new();
    let vides = Map::new();
    let a = ancien
        .get("files")
        .and_then(Value::as_object)
        .unwrap_or(&vides);
    let n = nouveau
        .get("files")
        .and_then(Value::as_object)
        .unwrap_or(&vides);

    for (fichier, nv) in n {
        match a.get(fichier) {
            None => nouveaux.push(fichier.clone()),
            Some(av) => {
                let topic = nv
                    .get("topic")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                for c in CHAMPS_SUIVIS {
                    let avant = champ_str(av, c);
                    let apres = champ_str(nv, c);
                    if avant != apres {
                        changes.push(Change {
                            fichier: fichier.clone(),
                            topic: topic.clone(),
                            champ: (*c).to_string(),
                            avant,
                            apres,
                        });
                    }
                }
            }
        }
    }
    for fichier in a.keys() {
        if !n.contains_key(fichier) {
            disparus.push(fichier.clone());
        }
    }
    (changes, nouveaux, disparus)
}

/// Runs the watch: writes one event per detected change, then stores the new state.
pub fn veille(j: &Journal, home: &Path, dir: &Path, acteur: &str) -> Result<Rapport, String> {
    if !dir.exists() {
        return Err(format!("dossier de sujets introuvable : {}", dir.display()));
    }
    let nouveau = scanner(dir);
    let nb = nouveau
        .get("files")
        .and_then(Value::as_object)
        .map(|m| m.len())
        .unwrap_or(0);
    let mut rap = Rapport {
        fichiers_scannes: nb,
        ..Rapport::default()
    };

    if !etat_path(home).exists() {
        etat_ecrire(home, &nouveau)?;
        rap.baseline = true;
        rap.changes.clear();
        return Ok(rap);
    }
    let ancien = etat_lire(home);
    let (changes, nouveaux, disparus) = diff(&ancien, &nouveau);

    for c in &changes {
        let payload = json!({
            "fichier": c.fichier, "champ": c.champ, "avant": c.avant, "apres": c.apres,
        });
        let ev = j
            .add(
                "sujet_maj",
                acteur,
                Some(&c.topic),
                Some(&c.topic),
                None,
                payload,
            )
            .map_err(|e| e.to_string())?;
        rap.events.push(ev.ref_);
    }
    for fichier in &nouveaux {
        let topic = nouveau
            .pointer(&format!("/files/{}/topic", fichier.replace('/', "~1")))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let ev = j
            .add(
                "sujet_cree",
                acteur,
                Some(&topic),
                Some(&topic),
                None,
                json!({ "fichier": fichier }),
            )
            .map_err(|e| e.to_string())?;
        rap.events.push(ev.ref_);
    }
    for fichier in &disparus {
        let ev = j
            .add(
                "archivage",
                acteur,
                None,
                None,
                None,
                json!({ "fichier": fichier, "mot": "absent du vault" }),
            )
            .map_err(|e| e.to_string())?;
        rap.events.push(ev.ref_);
    }
    rap.changes = changes;
    rap.nouveaux = nouveaux;
    rap.disparus = disparus;
    etat_ecrire(home, &nouveau)?;
    Ok(rap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!(
            "anima-veille-{}-{}-{}",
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

    fn note(dir: &Path, nom: &str, topic: &str, echeance: &str, pas: &str) {
        let txt = format!(
            "---\ntopic: {topic}\ntitle: {topic}\nstatus: actif\necheance: {echeance}\nprochain_pas: {pas}\n---\n\ncorps\n"
        );
        fs::write(dir.join(nom), txt).unwrap();
    }

    #[test]
    fn premiere_veille_est_une_base_sans_evenement() {
        let d = tmp("base");
        let sujets = d.join("2-Chantiers");
        fs::create_dir_all(&sujets).unwrap();
        note(&sujets, "a.md", "alpha", "2026-12-31", "faire A");
        let j = Journal::in_home(&d);
        let r = veille(&j, &d, &sujets, "A-1").unwrap();
        assert!(r.baseline);
        assert_eq!(r.fichiers_scannes, 1);
        assert!(j.read_all().unwrap().is_empty());
    }

    #[test]
    fn edition_manuelle_devient_un_evenement() {
        let d = tmp("edit");
        let sujets = d.join("2-Chantiers");
        fs::create_dir_all(&sujets).unwrap();
        note(&sujets, "a.md", "alpha", "2026-12-31", "faire A");
        let j = Journal::in_home(&d);
        veille(&j, &d, &sujets, "A-1").unwrap(); // baseline
        note(&sujets, "a.md", "alpha", "2026-12-28", "faire B");
        let r = veille(&j, &d, &sujets, "A-1").unwrap();
        assert!(!r.baseline);
        assert_eq!(r.changes.len(), 2, "echeance + prochain_pas");
        let ch: Vec<_> = r.changes.iter().map(|c| c.champ.as_str()).collect();
        assert!(ch.contains(&"echeance"));
        assert!(ch.contains(&"prochain_pas"));
        let evs = j.read_all().unwrap();
        assert_eq!(evs.len(), 2);
        assert!(evs.iter().all(|e| e.kind == "sujet_maj"));
        assert!(j.verify().unwrap() == 2);
        // rien de neuf au coup suivant
        let r2 = veille(&j, &d, &sujets, "A-1").unwrap();
        assert!(r2.changes.is_empty());
        assert!(r2.events.is_empty());
    }

    #[test]
    fn nouveau_et_disparu_sont_des_evenements() {
        let d = tmp("nd");
        let sujets = d.join("2-Chantiers");
        fs::create_dir_all(&sujets).unwrap();
        note(&sujets, "a.md", "alpha", "2026-12-31", "faire A");
        let j = Journal::in_home(&d);
        veille(&j, &d, &sujets, "A-1").unwrap();
        note(&sujets, "b.md", "beta", "2027-01-15", "faire B");
        fs::remove_file(sujets.join("a.md")).unwrap();
        let r = veille(&j, &d, &sujets, "A-1").unwrap();
        assert_eq!(r.nouveaux, vec!["b.md".to_string()]);
        assert_eq!(r.disparus, vec!["a.md".to_string()]);
        let kinds: Vec<String> = j.read_all().unwrap().into_iter().map(|e| e.kind).collect();
        assert!(kinds.contains(&"sujet_cree".to_string()));
        assert!(kinds.contains(&"archivage".to_string()));
    }

    #[test]
    fn la_note_gagne_sur_ses_champs_et_le_fait_reste() {
        // Règle de conflit : une note dit l'échéance (elle gagne), un fait dit autre chose.
        let d = tmp("conflit");
        let sujets = d.join("2-Chantiers");
        fs::create_dir_all(&sujets).unwrap();
        note(&sujets, "a.md", "alpha", "2026-12-31", "faire A");
        let j = Journal::in_home(&d);
        let ev = j
            .add(
                "fait_cree",
                "A-2",
                Some("F-CONFLIT1"),
                Some("alpha"),
                None,
                json!({"texte": "échéance prévue le 2027-02-01", "preuve": "etabli"}),
            )
            .unwrap();
        assert!(ev.objet.as_deref() == Some("F-CONFLIT1"));
        // la note porte la vérité du champ
        let ss = charger_sujets(&sujets);
        assert_eq!(ss[0].echeance, "2026-12-31");
        // le fait n'a pas été réécrit
        let facts = crate::facts::Facts::from_events(&j.read_all().unwrap());
        assert!(facts.get("F-CONFLIT1").is_some());
        assert!(facts.get("F-CONFLIT1").unwrap().statut == crate::facts::Statut::Vive);
    }
}
