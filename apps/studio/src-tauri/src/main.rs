#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anima_core::{acteurs, arbitre, entites, facts, home, journal::Journal, liens, sujets, wake};
use serde_json::{json, Value};
use std::path::PathBuf;

fn vault() -> PathBuf {
    std::env::var("ANIMA_VAULT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/Volumes/Stockage/Obsidian/vault/Hermes/Memory"))
}

/// Preferences live in the ANIMA home: `prefs.json`. Defaults when absent.
fn prefs_path() -> PathBuf {
    home::anima_home().join("prefs.json")
}
fn lire_prefs() -> Value {
    let d = json!({"lang": "fr", "wake_budget": 700});
    match std::fs::read_to_string(prefs_path()) {
        Ok(t) => serde_json::from_str(&t).unwrap_or(d),
        Err(_) => d,
    }
}

/// Is the MCP server declared in a known client config? (Claude Code, Cursor, Claude Desktop)
fn mcp_status() -> Value {
    let h = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let candidates: Vec<(&str, PathBuf)> = vec![
        ("Claude Code", h.join(".claude.json")),
        ("Cursor", h.join(".cursor").join("mcp.json")),
        (
            "Claude Desktop",
            h.join("Library/Application Support/Claude/claude_desktop_config.json"),
        ),
    ];
    let mut clients: Vec<String> = Vec::new();
    for (name, path) in &candidates {
        if let Ok(t) = std::fs::read_to_string(path) {
            if let Ok(v) = serde_json::from_str::<Value>(&t) {
                if v.get("mcpServers").and_then(|m| m.get("anima")).is_some() {
                    clients.push(name.to_string());
                }
            }
        }
    }
    let bin = std::process::Command::new("/usr/bin/which")
        .arg("anima")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    json!({"configured": !clients.is_empty(), "clients": clients, "binary": bin})
}

/// Full read-only snapshot: journal, facts, vault topics, actors, wake.
fn snapshot_value() -> Value {
    let t0 = std::time::Instant::now();
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    // Un journal illisible n'est JAMAIS une mémoire vide : on le dit (journal_ok false + message).
    let (evs, err_journal) = match j.read_all() {
        Ok(e) => (e, None),
        Err(e) => (Vec::new(), Some(format!("journal illisible : {e}"))),
    };
    let st = facts::Facts::from_events(&evs);
    let today = facts::today();
    let sujets_v = sujets::charger_sujets(&vault().join("2-Chantiers"));
    let identite = std::fs::read_to_string(h.join("identity.md")).ok();
    let prefs = lire_prefs();
    let budget = prefs
        .get("wake_budget")
        .and_then(|x| x.as_u64())
        .unwrap_or(700) as usize;
    let w = wake::build_sujets(&st, &sujets_v, &today, budget, identite.as_deref());
    let reg = acteurs::charger(&h);
    let verif = match &err_journal {
        Some(m) => Err(m.clone()),
        None => j.verify(),
    };
    let journal_msg = match &verif {
        Ok(n) => format!("{n} événement(s), chaîne valide"),
        Err(e) => e.clone(),
    };
    let cal = anima_core::calendrier::Calendrier::depuis(&evs);
    let jours_cal: Vec<Value> = cal
        .jours
        .values()
        .map(|x| json!({"date": x.date, "j": x.j, "faits": x.faits, "occurrences": x.occurrences, "sujets": x.sujets}))
        .collect();
    let sante = anima_core::sante::rapport(&st, &sujets_v, &today, 30);
    let ordonnances: Vec<Value> =
        anima_core::docteur::diagnostiquer(&sante, &st, &sujets_v, &today)
            .iter()
            .map(|o| o.to_json())
            .collect();
    json!({
        "version": anima_core::VERSION,
        "today": today,
        "home": h.to_string_lossy(),
        "vault": vault().to_string_lossy(),
        "wake": { "text": w.text, "tokens": w.tokens, "refs": w.refs },
        "faits": st.facts,
        "sujets": sujets_v,
        "acteurs": reg.acteurs,
        "liens": liens::from_events(&evs),
        "entites": entites::from_events(&evs),
        "evenements": evs,
        "lint": facts::lint(&st),
        "gen_ms": t0.elapsed().as_millis() as u64,
        "journal_ok": verif.is_ok(),
        "journal_msg": journal_msg.clone(),
        "sante": sante.to_json(30, &journal_msg),
        "calendrier": jours_cal,
        "ordonnances": ordonnances,
        "prefs": prefs,
        "mcp": mcp_status(),
    })
}

/// Result of a write: message + fresh snapshot (the UI redraws in one go).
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
    let nf = facts::NewFact {
        sujet,
        texte,
        preuve: facts::Preuve::parse(&preuve).unwrap_or(facts::Preuve::Etabli),
        source: source.trim().to_string(),
        acteur: "A-1".to_string(),
        ..Default::default()
    };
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
    apres_ecriture(
        facts::ecarter(&j, &id, &motif, "A-1"),
        format!("{id} écarté"),
    )
}

#[tauri::command]
fn dormir_fait(id: String) -> Value {
    let j = Journal::in_home(&home::anima_home());
    apres_ecriture(
        facts::dormir(&j, &id, "A-1"),
        format!("{id} mis en sommeil"),
    )
}

#[tauri::command]
fn ajouter_preuve(id: String, niveau: String, source: String) -> Value {
    let j = Journal::in_home(&home::anima_home());
    let p = facts::Preuve::parse(&niveau).unwrap_or(facts::Preuve::Etabli);
    apres_ecriture(
        facts::ajouter_preuve(&j, &id, p, &source, "A-1"),
        format!("preuve ajoutée à {id}"),
    )
}

#[tauri::command]
fn prefs() -> Value {
    json!({ "prefs": lire_prefs(), "mcp": mcp_status() })
}

#[tauri::command]
fn ecrire_prefs(lang: String, wake_budget: Option<u64>) -> Value {
    let mut p = lire_prefs();
    if lang == "fr" || lang == "en" {
        p["lang"] = json!(lang);
    }
    if let Some(b) = wake_budget {
        p["wake_budget"] = json!(b.clamp(200, 4000));
    }
    let path = prefs_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match std::fs::write(&path, serde_json::to_string_pretty(&p).unwrap_or_default()) {
        Ok(_) => json!({ "ok": true, "message": "", "prefs": p, "snapshot": snapshot_value() }),
        Err(e) => json!({ "ok": false, "message": format!("erreur : {e}") }),
    }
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

/// La lecture datée du journal : ce que le cœur donne à l'agent pour une question.
#[tauri::command]
fn contexte_large(question: String) -> Value {
    let j = Journal::in_home(&home::anima_home());
    let evs = match j.read_all() {
        Ok(e) => e,
        Err(e) => return json!({ "ok": false, "message": format!("journal illisible : {e}") }),
    };
    if question.trim().is_empty() {
        return json!({ "ok": false, "message": "question vide" });
    }
    let ctx = anima_core::lecture::contexte_large(&evs, &question, &facts::today(), 20, 80);
    json!({ "ok": true, "contexte": ctx })
}

/// File d'ingestion : les sessions qui n'ont encore aucune occurrence.
#[tauri::command]
fn ingestion_a_faire() -> Value {
    let j = Journal::in_home(&home::anima_home());
    let evs = match j.read_all() {
        Ok(e) => e,
        Err(e) => {
            return json!({ "ok": false, "message": format!("journal illisible : {e}"), "sessions": [] })
        }
    };
    let p = anima_core::conversations::a_ingerer(&evs);
    json!({ "ok": true, "sessions": p.iter().map(|s| json!({
        "id": s.id, "date": s.date, "titre": s.titre, "tours": s.tours.len()
    })).collect::<Vec<_>>() })
}

fn main() {
    if std::env::args().any(|a| a == "--dump") {
        println!(
            "{}",
            serde_json::to_string(&snapshot_value()).unwrap_or_default()
        );
        return;
    }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            snapshot,
            journal_verify,
            creer_fait,
            ecarter_fait,
            dormir_fait,
            ajouter_preuve,
            prefs,
            ecrire_prefs,
            contexte_large,
            ingestion_a_faire
        ])
        .run(tauri::generate_context!())
        .expect("erreur ANIMA Studio");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The app's writes go through the arbiter and the chained journal — exercised on a copy.
    #[test]
    fn ecritures_sur_home_temporaire() {
        let dir = std::env::temp_dir().join(format!("anima-studio-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let real = std::path::Path::new(&std::env::var("HOME").unwrap()).join(".anima");
        std::fs::copy(real.join("journal.jsonl"), dir.join("journal.jsonl")).unwrap();
        std::env::set_var("ANIMA_HOME", &dir);
        std::env::set_var("ANIMA_VAULT", "/nonexistent");

        let v = creer_fait(
            "studio-test".into(),
            "Fait de test créé depuis ANIMA Studio.".into(),
            "etabli".into(),
            "".into(),
        );
        assert_eq!(v["ok"], true, "création : {v}");
        let msg = v["message"].as_str().unwrap();
        let id = msg.split_whitespace().nth(1).unwrap().to_string();
        assert!(id.starts_with("F-"), "id inattendu : {msg}");

        let v = ajouter_preuve(id.clone(), "demontre".into(), "".into());
        assert_eq!(v["ok"], true, "preuve : {v}");
        let v = ecarter_fait(id.clone(), "essai".into());
        assert_eq!(v["ok"], true, "écarter : {v}");

        // dormir only applies to a live fact: dedicated second fact
        let v2 = creer_fait(
            "studio-test".into(),
            "Second fait de test, voué au sommeil.".into(),
            "rapporte".into(),
            "".into(),
        );
        assert_eq!(v2["ok"], true, "création 2 : {v2}");
        let id2 = v2["message"]
            .as_str()
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
            .to_string();
        let v = dormir_fait(id2.clone());
        assert_eq!(v["ok"], true, "dormir : {v}");

        let j = Journal::in_home(&dir);
        assert!(j.verify().is_ok(), "journal cassé après écritures");
        let st = facts::Facts::from_events(&j.read_all().unwrap());
        let f = st.get(&id).expect("fait introuvable");
        assert_eq!(f.statut, facts::Statut::Ecartee);
        assert_eq!(f.preuve, facts::Preuve::Demontre);
        assert_eq!(
            st.get(&id2).expect("fait 2 introuvable").statut,
            facts::Statut::Dormante
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
