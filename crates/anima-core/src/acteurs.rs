//! Registre des acteurs (Q17 variante A) : qui parle, qui écrit, qui décide.
//!
//! Acteurs actuels : `A-1` François (humain, toutes autorités), `A-2` Hermès anima-test
//! (agent principal), `A-3` sous-agent local (éphémère, hors registre), `A-4` crons et
//! veille X, `A-5` autres bots. Le modèle change, l'acteur reste : `modele` + `modele_depuis`.
//! Seul `A-1` a l'autorité « cibles » et « validation ».

use crate::refs;
use crate::RefKind;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Acteur {
    #[serde(rename = "ref")]
    pub ref_: String,
    pub nom: String,
    pub role: String,
    #[serde(default)]
    pub canal: String,
    #[serde(default)]
    pub modele: String,
    #[serde(default)]
    pub modele_depuis: String,
    #[serde(default)]
    pub portee: Vec<String>,
    #[serde(default)]
    pub autorite: Vec<String>,
    #[serde(default = "vrai")]
    pub actif: bool,
}

fn vrai() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Registre {
    pub acteurs: Vec<Acteur>,
}

fn act(ref_: &str, nom: &str, role: &str, canal: &str, portee: &[&str], autorite: &[&str]) -> Acteur {
    Acteur {
        ref_: ref_.to_string(),
        nom: nom.to_string(),
        role: role.to_string(),
        canal: canal.to_string(),
        modele: String::new(),
        modele_depuis: String::new(),
        portee: portee.iter().map(|s| s.to_string()).collect(),
        autorite: autorite.iter().map(|s| s.to_string()).collect(),
        actif: true,
    }
}

impl Registre {
    /// Registre par défaut (créé au premier lancement, éditable à la main).
    pub fn par_defaut() -> Registre {
        Registre {
            acteurs: vec![
                act("A-1", "François", "humain", "hud", &["global"], &["cibles", "validation", "ecriture"]),
                act("A-2", "Hermès anima-test", "agent_principal", "hermes", &["anima", "bf3", "chronolex"], &["ecriture"]),
                act("A-3", "sous-agent local", "sous_agent", "hermes", &[], &[]),
                act("A-4", "crons et veille X", "cron", "cron", &["veille-x"], &["ecriture"]),
                act("A-5", "autres bots", "bot_externe", "externe", &[], &[]),
            ],
        }
    }

    pub fn get(&self, r: &str) -> Option<&Acteur> {
        self.acteurs.iter().find(|a| a.ref_ == r)
    }

    pub fn a_autorite(&self, r: &str, quoi: &str) -> bool {
        self.get(r).map(|a| a.autorite.iter().any(|x| x == quoi)).unwrap_or(false)
    }

    /// Seul A-1 fait autorité pour les cibles et les intentions.
    pub fn fait_autorite_cibles(&self, r: &str) -> bool {
        self.a_autorite(r, "cibles")
    }
}

pub fn chemin(home: &Path) -> PathBuf {
    home.join("acteurs.json")
}

/// Charge le registre (s'il n'existe pas : registre par défaut, rien n'est écrit).
pub fn charger(home: &Path) -> Registre {
    match std::fs::read_to_string(chemin(home)) {
        Ok(s) => serde_json::from_str(&s).unwrap_or_else(|_| Registre::par_defaut()),
        Err(_) => Registre::par_defaut(),
    }
}

pub fn ecrire(home: &Path, reg: &Registre) -> std::io::Result<()> {
    std::fs::create_dir_all(home)?;
    let s = serde_json::to_string_pretty(reg).unwrap_or_default();
    std::fs::write(chemin(home), s)
}

/// Écrit le registre sur disque s'il n'y est pas encore.
pub fn init(home: &Path) -> Result<Registre, String> {
    if chemin(home).exists() {
        return Ok(charger(home));
    }
    let reg = Registre::par_defaut();
    ecrire(home, &reg).map_err(|e| e.to_string())?;
    Ok(reg)
}

/// Change le modèle d'un acteur (l'acteur reste le même, daté).
pub fn changer_modele(home: &Path, r: &str, modele: &str, date: &str) -> Result<Acteur, String> {
    let mut reg = charger(home);
    let a = reg.acteurs.iter_mut().find(|a| a.ref_ == r).ok_or_else(|| format!("acteur inconnu : {r}"))?;
    a.modele = modele.to_string();
    a.modele_depuis = date.to_string();
    let out = a.clone();
    ecrire(home, &reg).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Tire une référence d'acteur (hors registre, ex. sous-agent éphémère).
pub fn nouvel_acteur_ephemere() -> String {
    refs::gen_ref(RefKind::Acteur)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_home(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "anima-act-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn default_registry_and_authority() {
        let r = Registre::par_defaut();
        assert_eq!(r.acteurs.len(), 5);
        assert!(r.fait_autorite_cibles("A-1"));
        assert!(!r.fait_autorite_cibles("A-2"));
        assert!(r.a_autorite("A-2", "ecriture"));
        assert_eq!(r.get("A-1").unwrap().role, "humain");
        assert_eq!(r.get("A-4").unwrap().role, "cron");
    }

    #[test]
    fn init_writes_and_charger_reads() {
        let h = tmp_home("init");
        assert!(!chemin(&h).exists());
        let reg = init(&h).unwrap();
        assert!(chemin(&h).exists());
        let reg2 = charger(&h);
        assert_eq!(reg.acteurs.len(), reg2.acteurs.len());
        assert_eq!(reg2.get("A-2").unwrap().nom, "Hermès anima-test");
    }

    #[test]
    fn model_change_keeps_same_actor() {
        let h = tmp_home("modele");
        init(&h).unwrap();
        let a = changer_modele(&h, "A-2", "deepseek-v4.1-flash", "2026-12-22").unwrap();
        assert_eq!(a.ref_, "A-2");
        assert_eq!(a.modele, "deepseek-v4.1-flash");
        assert_eq!(changer_modele(&h, "A-9", "x", "2026-12-22").unwrap_err().contains("inconnu"), true);
    }

    #[test]
    fn ephemeral_actor_has_actor_shape() {
        let e = nouvel_acteur_ephemere();
        assert!(e.starts_with("A-"));
        assert!(refs::is_valid_ref(&e));
    }
}
