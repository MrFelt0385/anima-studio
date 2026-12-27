//! Actor registry (Q17 variant A): who speaks, who writes, who decides.
//!
//! Current actors: `A-1` François (human, all authorities), `A-2` Hermès anima-test
//! (main agent), `A-3` local sub-agent (ephemeral, outside the registry), `A-4` crons and
//! X monitoring, `A-5` other bots. The model changes, the actor stays: `modele` + `modele_depuis`.
//! Only `A-1` has the "cibles" and "validation" authority.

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
    /// Espaces où l'acteur peut écrire (`partage`, `perso:<acteur>`, `*`). Vide = la règle
    /// historique (l'autorité `ecriture` suffit, pas de restriction par espace).
    #[serde(default)]
    pub espaces: Vec<String>,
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

fn act(
    ref_: &str,
    nom: &str,
    role: &str,
    canal: &str,
    portee: &[&str],
    autorite: &[&str],
) -> Acteur {
    Acteur {
        ref_: ref_.to_string(),
        nom: nom.to_string(),
        role: role.to_string(),
        canal: canal.to_string(),
        modele: String::new(),
        modele_depuis: String::new(),
        portee: portee.iter().map(|s| s.to_string()).collect(),
        autorite: autorite.iter().map(|s| s.to_string()).collect(),
        espaces: Vec::new(),
        actif: true,
    }
}

impl Registre {
    /// Default registry (created on first launch, editable by hand).
    pub fn par_defaut() -> Registre {
        Registre {
            acteurs: vec![
                act(
                    "A-1",
                    "François",
                    "humain",
                    "hud",
                    &["global"],
                    &["cibles", "validation", "ecriture"],
                ),
                act(
                    "A-2",
                    "Hermès anima-test",
                    "agent_principal",
                    "hermes",
                    &["anima", "bf3", "chronolex"],
                    &["ecriture"],
                ),
                act("A-3", "sous-agent local", "sous_agent", "hermes", &[], &[]),
                act(
                    "A-4",
                    "crons et veille X",
                    "cron",
                    "cron",
                    &["veille-x"],
                    &["ecriture"],
                ),
                act("A-5", "autres bots", "bot_externe", "externe", &[], &[]),
            ],
        }
    }

    pub fn get(&self, r: &str) -> Option<&Acteur> {
        self.acteurs.iter().find(|a| a.ref_ == r)
    }

    pub fn a_autorite(&self, r: &str, quoi: &str) -> bool {
        self.get(r)
            .map(|a| a.autorite.iter().any(|x| x == quoi))
            .unwrap_or(false)
    }

    /// Only A-1 has authority over targets and intents.
    pub fn fait_autorite_cibles(&self, r: &str) -> bool {
        self.a_autorite(r, "cibles")
    }

    /// May this actor do this action? A `humain` actor always may; an inactive or unknown
    /// actor never may; anyone else needs the authority the action requires.
    pub fn peut(&self, acteur: &str, action: &str) -> Result<(), String> {
        let a = self
            .get(acteur)
            .ok_or_else(|| format!("acteur inconnu : {acteur}"))?;
        if a.role == "humain" {
            return Ok(());
        }
        if !a.actif {
            return Err(format!("acteur {acteur} inactif"));
        }
        let besoin = autorite_pour(action);
        if besoin.is_empty() {
            return Err(format!("action inconnue : {action}"));
        }
        if a.autorite.iter().any(|x| x == besoin) {
            Ok(())
        } else {
            Err(format!(
                "{acteur} n'a pas l'autorité « {besoin} » ({action})"
            ))
        }
    }
}

impl Registre {
    /// Peut-on écrire dans cet espace ? Un `humain` peut toujours ; un acteur sans
    /// `espaces` déclarés suit la règle historique (l'autorité `ecriture` décide) ; sinon
    /// l'espace demandé (vide = `partage`) doit figurer dans sa liste, ou `*`.
    /// Ce que `lecteur` a le droit de voir : un humain voit tout ; un espace vide ou
    /// `partage` est public ; `perso:<acteur>` n'appartient qu'à cet acteur.
    pub fn voit(&self, lecteur: &str, espace: &str) -> bool {
        let humain = self
            .get(lecteur)
            .map(|a| a.role == "humain")
            .unwrap_or(false);
        humain || espace.is_empty() || espace == "partage" || espace == format!("perso:{lecteur}")
    }

    pub fn peut_ecrire_dans(&self, acteur: &str, espace: &str) -> Result<(), String> {
        let a = self
            .get(acteur)
            .ok_or_else(|| format!("acteur inconnu : {acteur}"))?;
        if a.role == "humain" || a.espaces.is_empty() {
            return Ok(());
        }
        let e = if espace.is_empty() { "partage" } else { espace };
        if a.espaces.iter().any(|x| x == e || x == "*") {
            Ok(())
        } else {
            Err(format!(
                "{acteur} n'a pas le droit d'écrire dans l'espace « {e} » (espaces autorisés : {})",
                a.espaces.join(", ")
            ))
        }
    }
}

/// Fixe la liste des espaces autorisés pour un acteur (remplace l'ancienne). Une liste
/// vide retire la restriction. Renvoie l'acteur mis à jour.
pub fn regler_espaces(home: &Path, ref_: &str, espaces: &[String]) -> Result<Acteur, String> {
    let mut reg = charger(home);
    let a = reg
        .acteurs
        .iter_mut()
        .find(|a| a.ref_ == ref_)
        .ok_or_else(|| format!("acteur inconnu : {ref_}"))?;
    a.espaces = espaces.to_vec();
    let out = a.clone();
    ecrire(home, &reg).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Which authority an action requires (empty = no such action).
pub fn autorite_pour(action: &str) -> &'static str {
    match action {
        "ecriture" | "supplanter" | "ecarter" | "dormir" | "preuve" => "ecriture",
        "effacer" | "promouvoir" | "validation" | "retracter" => "validation",
        "cibles" | "intention" => "cibles",
        _ => "",
    }
}

pub fn chemin(home: &Path) -> PathBuf {
    home.join("acteurs.json")
}

/// Loads the registry (if it does not exist: default registry, nothing is written).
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

/// Writes the registry to disk if it is not there yet.
pub fn init(home: &Path) -> Result<Registre, String> {
    if chemin(home).exists() {
        return Ok(charger(home));
    }
    let reg = Registre::par_defaut();
    ecrire(home, &reg).map_err(|e| e.to_string())?;
    Ok(reg)
}

/// Changes an actor's model (the actor stays the same, dated).
pub fn changer_modele(home: &Path, r: &str, modele: &str, date: &str) -> Result<Acteur, String> {
    let mut reg = charger(home);
    let a = reg
        .acteurs
        .iter_mut()
        .find(|a| a.ref_ == r)
        .ok_or_else(|| format!("acteur inconnu : {r}"))?;
    a.modele = modele.to_string();
    a.modele_depuis = date.to_string();
    let out = a.clone();
    ecrire(home, &reg).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Draws an actor reference (outside the registry, e.g. ephemeral sub-agent).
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
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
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
        assert_eq!(
            changer_modele(&h, "A-9", "x", "2026-12-22")
                .unwrap_err()
                .contains("inconnu"),
            true
        );
    }

    #[test]
    fn ephemeral_actor_has_actor_shape() {
        let e = nouvel_acteur_ephemere();
        assert!(e.starts_with("A-"));
        assert!(refs::is_valid_ref(&e));
    }

    #[test]
    fn les_droits_par_defaut() {
        let r = Registre::par_defaut();
        assert!(r.peut("A-1", "ecriture").is_ok());
        assert!(r.peut("A-2", "ecriture").is_ok());
        assert!(
            r.peut("A-3", "ecriture").is_err(),
            "un sous-agent sans autorité n'écrit pas"
        );
        assert!(r.peut("A-5", "ecriture").is_err());
        assert!(r.peut("A-2", "validation").is_err(), "seul l'humain valide");
        assert!(r.peut("A-1", "cibles").is_ok());
        assert!(r.peut("A-2", "cibles").is_err());
        assert!(r.peut("A-ZZZZZZZZ", "ecriture").is_err());
    }

    #[test]
    fn espaces_par_acteur() {
        let reg = Registre::par_defaut();
        // aucun acteur par défaut n'est restreint : la règle historique tient
        assert!(reg.peut_ecrire_dans("A-2", "partage").is_ok());
        assert!(reg.peut_ecrire_dans("A-1", "perso:A-3").is_ok());
        let mut r2 = reg.clone();
        r2.acteurs
            .iter_mut()
            .find(|a| a.ref_ == "A-3")
            .unwrap()
            .espaces = vec!["perso:A-3".into()];
        assert!(r2.peut_ecrire_dans("A-3", "perso:A-3").is_ok());
        assert!(r2.peut_ecrire_dans("A-3", "partage").is_err());
        assert!(r2.peut_ecrire_dans("A-3", "").is_err());
        // un humain n'est jamais restreint
        let mut r3 = r2.clone();
        r3.acteurs
            .iter_mut()
            .find(|a| a.ref_ == "A-1")
            .unwrap()
            .espaces = vec!["perso:A-1".into()];
        assert!(r3.peut_ecrire_dans("A-1", "partage").is_ok());
        // « * » ouvre tous les espaces
        let mut r4 = reg.clone();
        r4.acteurs
            .iter_mut()
            .find(|a| a.ref_ == "A-5")
            .unwrap()
            .espaces = vec!["*".into()];
        assert!(r4.peut_ecrire_dans("A-5", "partage").is_ok());
        assert!(r4.peut_ecrire_dans("A-5", "perso:A-2").is_ok());
    }
}
