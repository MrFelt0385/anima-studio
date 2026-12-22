#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anima_core::{acteurs, facts, home, journal::Journal, sujets, wake};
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
        .invoke_handler(tauri::generate_handler![snapshot, journal_verify])
        .run(tauri::generate_context!())
        .expect("erreur ANIMA Studio");
}
