#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anima_core::{acteurs, arbitre, facts, home, journal::Journal, sujets, wake};
use serde_json::{json, Value};
use std::path::PathBuf;

fn vault() -> PathBuf {
    std::env::var("ANIMA_VAULT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/Volumes/Stockage/Obsidian/vault/Hermes/Memory"))
}

/// Photographie complète en lecture seule : journal, faits, sujets du vault, acteurs, wake.
fn snapshot_value() -> Value {
    let t0 = std::time::Instant::now();
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    let evs = j.read_all().unwrap_or_default();
    let st = facts::Facts::from_events(&evs);
    let today = facts::today();
    let sujets_v = sujets::charger_sujets(&vault().join("2-Chantiers"));
    let identite = std::fs::read_to_string(h.join("identity.md")).ok();
    let w = wake::build_sujets(&st, &sujets_v, &today, 700, identite.as_deref());
    let reg = acteurs::charger(&h);
    let verif = j.verify();
    json!({
        "version": anima_core::VERSION,
        "today": today,
        "home": h.to_string_lossy(),
        "vault": vault().to_string_lossy(),
        "wake": { "text": w.text, "tokens": w.tokens, "refs": w.refs },
        "faits": st.facts,
        "sujets": sujets_v,
        "acteurs": reg.acteurs,
        "evenements": evs,
        "lint": facts::lint(&st),
        "gen_ms": t0.elapsed().as_millis() as u64,
        "journal_ok": verif.is_ok(),
        "journal_msg": match verif { Ok(n) => format!("{} événement(s), chaîne valide", n), Err(e) => e },
    })
}


/// Résultat d'une écriture : message + photographie fraîche (l'UI se redessine d'un bloc).
fn apres_ecriture(r: Result<(), String>, ok_msg: String) -> Value {
    match r {
        Ok(()) => json!({ "ok": true, "message": ok_msg, "snapshot": snapshot_value() }),
        Err(e) => json!({ "ok": false, "message": format!("erreur : {e}") }),
    }
}

#[tauri::command]
fn creer_fait(sujet: String, texte: String, preuve: String, source: String) -> Value {
    let h = home::anima_home();
    let _ = home::ensure_home(&h);
    let j = Journal::in_home(&h);
    let sujet = sujet.trim().to_string();
    let texte = texte.trim().to_string();
    if sujet.is_empty() || texte.is_empty() {
        return json!({ "ok": false, "message": "sujet et texte requis" });
    }
    let mut nf = facts::NewFact::default();
    nf.sujet = sujet;
    nf.texte = texte;
    nf.preuve = facts::Preuve::parse(&preuve).unwrap_or(facts::Preuve::Etabli);
    nf.source = source.trim().to_string();
    nf.acteur = "A-1".to_string();
    let (ok, message) = match arbitre::soumettre(&j, &nf) {
        Ok(arbitre::Issue::Cree(id)) => (true, format!("fait {id} créé")),
        Ok(arbitre::Issue::DejaPresent(id)) => (false, format!("déjà présent : {id}")),
        Ok(arbitre::Issue::Refuse(m)) => (false, format!("refusé — {m}")),
        Err(e) => (false, format!("erreur : {e}")),
    };
    let mut v = json!({ "ok": ok, "message": message });
    if ok {
        v["snapshot"] = snapshot_value();
    }
    v
}

#[tauri::command]
fn ecarter_fait(id: String, motif: String) -> Value {
    let j = Journal::in_home(&home::anima_home());
    apres_ecriture(facts::ecarter(&j, &id, &motif, "A-1"), format!("{id} écarté"))
}

#[tauri::command]
fn dormir_fait(id: String) -> Value {
    let j = Journal::in_home(&home::anima_home());
    apres_ecriture(facts::dormir(&j, &id, "A-1"), format!("{id} mis en sommeil"))
}

#[tauri::command]
fn ajouter_preuve(id: String, niveau: String, source: String) -> Value {
    let j = Journal::in_home(&home::anima_home());
    let p = facts::Preuve::parse(&niveau).unwrap_or(facts::Preuve::Etabli);
    apres_ecriture(facts::ajouter_preuve(&j, &id, p, &source, "A-1"), format!("preuve ajoutée à {id}"))
}

#[tauri::command]
fn snapshot() -> Value {
    snapshot_value()
}

#[tauri::command]
fn journal_verify() -> Value {
    let j = Journal::in_home(&home::anima_home());
    match j.verify() {
        Ok(n) => json!({ "ok": true, "n": n, "msg": format!("{n} événement(s), chaîne valide") }),
        Err(e) => json!({ "ok": false, "msg": e }),
    }
}

fn main() {
    if std::env::args().any(|a| a == "--dump") {
        println!("{}", serde_json::to_string(&snapshot_value()).unwrap_or_default());
        return;
    }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![snapshot, journal_verify, creer_fait, ecarter_fait, dormir_fait, ajouter_preuve])
        .run(tauri::generate_context!())
        .expect("erreur ANIMA Studio");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les écritures de l'app passent par l'arbitre et le journal chaîné — essayées sur une copie.
    #[test]
    fn ecritures_sur_home_temporaire() {
        let dir = std::env::temp_dir().join(format!("anima-studio-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let real = std::path::Path::new(&std::env::var("HOME").unwrap()).join(".anima");
        std::fs::copy(real.join("journal.jsonl"), dir.join("journal.jsonl")).unwrap();
        std::env::set_var("ANIMA_HOME", &dir);
        std::env::set_var("ANIMA_VAULT", "/nonexistent");

        let v = creer_fait("studio-test".into(), "Fait de test créé depuis ANIMA Studio.".into(), "etabli".into(), "".into());
        assert_eq!(v["ok"], true, "création : {v}");
        let msg = v["message"].as_str().unwrap();
        let id = msg.split_whitespace().nth(1).unwrap().to_string();
        assert!(id.starts_with("F-"), "id inattendu : {msg}");

        let v = ajouter_preuve(id.clone(), "demontre".into(), "".into());
        assert_eq!(v["ok"], true, "preuve : {v}");
        let v = ecarter_fait(id.clone(), "essai".into());
        assert_eq!(v["ok"], true, "écarter : {v}");

        // dormir ne s'applique qu'à un fait vive : second fait dédié
        let v2 = creer_fait("studio-test".into(), "Second fait de test, voué au sommeil.".into(), "rapporte".into(), "".into());
        assert_eq!(v2["ok"], true, "création 2 : {v2}");
        let id2 = v2["message"].as_str().unwrap().split_whitespace().nth(1).unwrap().to_string();
        let v = dormir_fait(id2.clone());
        assert_eq!(v["ok"], true, "dormir : {v}");

        let j = Journal::in_home(&dir);
        assert!(j.verify().is_ok(), "journal cassé après écritures");
        let st = facts::Facts::from_events(&j.read_all().unwrap());
        let f = st.get(&id).expect("fait introuvable");
        assert_eq!(f.statut, facts::Statut::Ecartee);
        assert_eq!(f.preuve, facts::Preuve::Demontre);
        assert_eq!(st.get(&id2).expect("fait 2 introuvable").statut, facts::Statut::Dormante);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
