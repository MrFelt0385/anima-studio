use std::env;

use anima_core::home;
use anima_core::journal::{fiche, is_known_kind, Journal};
use serde_json::{json, Value};

fn usage() {
    println!("anima {} — ANIMA Studio", anima_core::VERSION);
    println!("usage :");
    println!("  anima journal add <kind> [--objet REF] [--sujet S] [--acteur A-…] [--payload JSON]");
    println!("  anima journal verify");
    println!("  anima journal tail [N]");
    println!("  anima ref <REF>");
    println!("  anima --version");
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
}

fn journal_cmd(args: &[String]) {
    let h = home::anima_home();
    let _ = home::ensure_home(&h);
    let j = Journal::in_home(&h);
    match args.first().map(String::as_str) {
        Some("add") => {
            let kind = match args.get(1) {
                Some(k) => k.clone(),
                None => {
                    eprintln!("anima journal add : kind manquant");
                    std::process::exit(2);
                }
            };
            if !is_known_kind(&kind) {
                eprintln!("anima journal add : genre inconnu « {kind} »");
                std::process::exit(2);
            }
            let acteur = flag(args, "--acteur").unwrap_or_else(|| "A-2".to_string());
            let objet = flag(args, "--objet");
            let sujet = flag(args, "--sujet");
            let payload: Value = flag(args, "--payload")
                .and_then(|p| serde_json::from_str(&p).ok())
                .unwrap_or_else(|| json!({}));
            match j.add(&kind, &acteur, objet.as_deref(), sujet.as_deref(), None, payload) {
                Ok(ev) => println!("{} {} seq={} ts={}", ev.ref_, ev.kind, ev.seq, ev.ts),
                Err(e) => {
                    eprintln!("anima journal add : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("verify") => match j.verify() {
            Ok(n) => println!("journal ok — {n} événement(s), chaîne valide"),
            Err(e) => {
                eprintln!("journal invalide : {e}");
                std::process::exit(1);
            }
        },
        Some("tail") => {
            let n: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(10);
            match j.read_all() {
                Ok(evs) => {
                    for ev in evs.iter().rev().take(n).rev() {
                        println!("{} {} {} {} {}", ev.seq, ev.ts, ev.kind, ev.ref_, ev.objet.clone().unwrap_or_default());
                    }
                }
                Err(e) => {
                    eprintln!("anima journal tail : {e}");
                    std::process::exit(1);
                }
            }
        }
        _ => usage(),
    }
}

fn ref_cmd(args: &[String]) {
    let target = match args.first() {
        Some(t) => t,
        None => {
            eprintln!("anima ref : référence manquante");
            std::process::exit(2);
        }
    };
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    match j.read_all() {
        Ok(evs) => match fiche(&evs, target) {
            Some(f) => print!("{f}"),
            None => {
                eprintln!("anima ref : référence introuvable « {target} »");
                std::process::exit(1);
            }
        },
        Err(e) => {
            eprintln!("anima ref : {e}");
            std::process::exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version") | Some("-V") => println!("anima {}", anima_core::VERSION),
        Some("--help") | Some("-h") | None => usage(),
        Some("journal") => journal_cmd(&args[1..]),
        Some("ref") => ref_cmd(&args[1..]),
        Some(cmd) => {
            eprintln!("anima : commande inconnue « {cmd} » (voir anima --help)");
            std::process::exit(2);
        }
    }
}
