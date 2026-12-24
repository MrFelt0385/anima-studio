use std::env;

use anima_core::facts::{self, Facts, NewFact, Preuve, TypeFait};
use anima_core::home;
use anima_core::index;
use anima_core::journal::{fiche, is_known_kind, Journal};
use serde_json::{json, Value};

fn usage() {
    println!("anima {} — ANIMA Studio", anima_core::VERSION);
    println!("usage :");
    println!("  anima journal add <kind> [--objet REF] [--sujet S] [--acteur A-…] [--payload JSON]");
    println!("  anima journal verify | tail [N]");
    println!("  anima fait new <sujet> <texte> [--preuve etabli|demontre|rapporte|conteste] [--type fait|recit]");
    println!("               [--valide YYYY-MM-DD] [--source S] [--origines R-…,R-…] [--reserves a|b]");
    println!("               [--tags a,b] [--deduit] [--remplace F-…] [--acteur A-…] [--pour A-…]");
    println!("  anima fait list [sujet] [--tous] [--acteur A-…] [--pour A-…]");
    println!("  anima fait show <F-…>");
    println!("  anima fait ecarte <F-…> [--motif texte]");
    println!("  anima fait dormir <F-…>");
    println!("  anima fait preuve <F-…> <niveau> [--ref R-…]");
    println!("  anima fait vrai-au <date> [sujet]");
    println!("  anima fait appris-le <date>");
    println!("  anima index rebuild | search <mots…>");
    println!("  anima lint | compteur | acteurs [init | modele A-2 <modele>]");
    println!("  anima wake | brief [--budget N] [--vault <vault>] · resume <sujet>");
    println!("  anima sujet <touch|next|echeance|absence> <sujet> <texte|date> [--ref] [--deduit] [--vault <vault>]");
    println!("  anima mini <sujet> [\"<question>\"] [--vault] · rappel [--vault]");
    println!("  anima hot | tiers | echeances [--horizon N] [--today] · voyant <sujet>  [--vault]");
    println!("  anima nuit [--vault <vault>] [--today DATE] [--sans-journal] [--sans-copie]   (répare, trie, échéances — aucun fait écrit)");
    println!("  anima reve [--n 5] [--max-df 3] [--json]   (carnet de la nuit : paires de faits croisées par 4-grammes rares)");
    println!("  anima source <s:sess/m:id|sujet> [--needle] [--db] · verifier \"<question>\" [--sujet] [--vault]");
    println!("  anima last <session_id> [sujet]   (dernier sujet touché, état par session)");
    println!("  anima pull <sujet> · search <mots> · stats · export [--format md|json] [--out fichier]");
    println!("  anima sujets <dossier 2-Chantiers> · sessions <dossier Sessions>");
    println!("  anima session note <etat.json> <dossier Sessions> [--vault <vault>]");
    println!("  anima capturer \"<texte>\" [--vault <vault>]");
    println!("  anima projeter <dossier>   (Markdown : Faits/, Sujets/, MOC — n'écrit que dans ce dossier)");
    println!("  anima ref <REF>");
    println!("  anima --version");
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

/// Positional arguments: skips the listed `--flag value` pairs and boolean `--flag`s.
fn positionals(args: &[String], avec_valeur: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a.starts_with("--") {
            if avec_valeur.contains(&a.as_str()) {
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        out.push(a.clone());
        i += 1;
    }
    out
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

fn etat(h: &std::path::Path) -> (Journal, Facts) {
    let j = Journal::in_home(h);
    let evs = j.read_all().unwrap_or_default();
    let st = Facts::from_events(&evs);
    (j, st)
}

fn print_fact(f: &anima_core::facts::Fact) {
    println!("{} [{}] {}", f.id, f.statut.as_str(), f.sujet);
    println!(
        "  preuve : {} · type : {} · valide_du : {} · valide_jusqu_a : {}",
        f.preuve.libelle(),
        f.r#type.as_str(),
        f.valide_du,
        f.valide_jusqu_a
    );
    if !f.remplace.is_empty() || !f.remplace_par.is_empty() {
        println!("  remplace : {} · remplacé par : {}", f.remplace, f.remplace_par);
    }
    println!("  texte : {}", f.texte);
    println!(
        "  acteur : {}{}",
        f.acteur,
        if f.pour_le_compte_de.is_empty() { String::new() } else { format!(" (pour le compte de {})", f.pour_le_compte_de) }
    );
    if !f.origines.is_empty() {
        println!("  origines : {}", f.origines.join(", "));
    }
    if !f.reserves.is_empty() {
        println!("  réserves : {}", f.reserves.join(" ; "));
    }
}

fn fait_cmd(args: &[String]) {
    let h = home::anima_home();
    let _ = home::ensure_home(&h);
    let (j, st) = etat(&h);
    match args.first().map(String::as_str) {
        Some("similaire") => {
            let pos = positionals(&args[1..], &[]);
            if pos.len() < 2 {
                eprintln!("anima fait similaire : <sujet> <texte> attendus");
                std::process::exit(2);
            }
            let res = anima_core::facts::similaires(&st, &pos[0], &pos[1]);
            if let Some(id) = res.first() {
                println!("{id}");
            }
        }
        Some("new") => {
            let pos = positionals(
                &args[1..],
                &["--preuve", "--type", "--valide", "--source", "--origines", "--reserves", "--tags", "--remplace", "--acteur", "--pour"],
            );
            if pos.len() < 2 {
                eprintln!("anima fait new : <sujet> <texte> attendus");
                std::process::exit(2);
            }
            let mut nf = NewFact::default();
            nf.sujet = pos[0].clone();
            nf.texte = pos[1].clone();
            nf.preuve = flag(args, "--preuve").and_then(|s| Preuve::parse(&s)).unwrap_or(Preuve::Etabli);
            nf.r#type = flag(args, "--type").and_then(|s| TypeFait::parse(&s)).unwrap_or(TypeFait::Fait);
            nf.valide_du = flag(args, "--valide").unwrap_or_default();
            nf.source = flag(args, "--source").unwrap_or_default();
            nf.origines = flag(args, "--origines")
                .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
                .unwrap_or_default();
            nf.reserves = flag(args, "--reserves")
                .map(|s| s.split('|').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
                .unwrap_or_default();
            nf.tags = flag(args, "--tags")
                .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
                .unwrap_or_default();
            nf.vu = !has_flag(args, "--deduit");
            nf.remplace = flag(args, "--remplace").unwrap_or_default();
            nf.acteur = flag(args, "--acteur").unwrap_or_else(|| "A-2".to_string());
            nf.pour_le_compte_de = flag(args, "--pour").unwrap_or_default();
            match anima_core::arbitre::soumettre(&j, &nf) {
                Ok(anima_core::arbitre::Issue::Cree(id)) => println!(
                    "fait {id} créé{}",
                    if nf.remplace.is_empty() { String::new() } else { format!(" (supplante {})", nf.remplace) }
                ),
                Ok(anima_core::arbitre::Issue::DejaPresent(id)) => println!("déjà présent : {id}"),
                Ok(anima_core::arbitre::Issue::Refuse(msg)) => {
                    eprintln!("REFUSÉ — {msg}");
                    std::process::exit(1);
                }
                Err(e) => {
                    eprintln!("anima fait new : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("list") => {
            let sujet = args.get(1).filter(|s| !s.starts_with("--")).cloned();
            let tous = has_flag(args, "--tous");
            let acteur = flag(args, "--acteur");
            let pour = flag(args, "--pour");
            for f in st
                .facts
                .iter()
                .filter(|f| sujet.as_deref().map(|s| f.sujet == s).unwrap_or(true) && (tous || f.statut == anima_core::facts::Statut::Vive))
                .filter(|f| acteur.as_deref().map(|a| f.acteur == a).unwrap_or(true))
                .filter(|f| pour.as_deref().map(|a| f.pour_le_compte_de == a).unwrap_or(true))
            {
                println!(
                    "- {} {} [{}] {} — {}",
                    f.id,
                    f.preuve.libelle(),
                    f.statut.as_str(),
                    if f.vu { "" } else { "[déduit]" },
                    f.texte
                );
            }
        }
        Some("show") => match args.get(1).and_then(|id| st.get(id)) {
            Some(f) => print_fact(f),
            None => {
                eprintln!("anima fait show : fait introuvable");
                std::process::exit(1);
            }
        },
        Some("ecarte") => {
            let id = args.get(1).cloned().unwrap_or_default();
            let motif = flag(args, "--motif").unwrap_or_default();
            match facts::ecarter(&j, &id, &motif, "A-2") {
                Ok(()) => println!("{id} écarté"),
                Err(e) => {
                    eprintln!("anima fait ecarte : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("dormir") => {
            let id = args.get(1).cloned().unwrap_or_default();
            match facts::dormir(&j, &id, "A-2") {
                Ok(()) => println!("{id} endormi"),
                Err(e) => {
                    eprintln!("anima fait dormir : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("preuve") => {
            let id = args.get(1).cloned().unwrap_or_default();
            let niv = flag(args, "--niveau").or_else(|| args.get(2).cloned()).unwrap_or_default();
            let pr = Preuve::parse(&niv).unwrap_or_else(|| {
                eprintln!("anima fait preuve : niveau invalide « {niv} »");
                std::process::exit(2);
            });
            let r = flag(args, "--ref").unwrap_or_default();
            match facts::ajouter_preuve(&j, &id, pr, &r, "A-2") {
                Ok(()) => println!("{id} : preuve → {}", pr.libelle()),
                Err(e) => {
                    eprintln!("anima fait preuve : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("vrai-au") => {
            let date = args.get(1).cloned().unwrap_or_default();
            if !facts::date_ok(&date) {
                eprintln!("anima fait vrai-au : date invalide (YYYY-MM-DD)");
                std::process::exit(2);
            }
            let sujet = args.get(2).cloned();
            for f in st.vrai_au(&date, sujet.as_deref()) {
                println!("- {} [{}] {} — {}", f.id, f.preuve.libelle(), f.sujet, f.texte);
            }
        }
        Some("appris-le") => {
            let date = args.get(1).cloned().unwrap_or_default();
            for f in st.appris_le(&date) {
                println!("- {} {} — {}", f.id, f.sujet, f.texte);
            }
        }
        _ => usage(),
    }
}

fn index_cmd(args: &[String]) {
    let h = home::anima_home();
    let _ = home::ensure_home(&h);
    match args.first().map(String::as_str) {
        Some("rebuild") => {
            let (_, st) = etat(&h);
            match index::rebuild(&h, &st) {
                Ok(n) => println!("index reconstruit — {n} fait(s)"),
                Err(e) => {
                    eprintln!("anima index rebuild : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("search") => {
            let q = args[1..].join(" ");
            match index::search(&h, &q, 10) {
                Ok(rows) => {
                    for (id, sujet, preuve, texte) in rows {
                        println!("- {id} [{preuve}] {sujet} — {}", texte.chars().take(140).collect::<String>());
                    }
                }
                Err(e) => {
                    eprintln!("anima index search : {e}");
                    std::process::exit(1);
                }
            }
        }
        _ => usage(),
    }
}

fn lint_cmd() {
    let h = home::anima_home();
    let (_, st) = etat(&h);
    let mut probs = facts::lint(&st);
    probs.extend(anima_core::arbitre::refs_mortes(&st));
    if probs.is_empty() {
        println!("lint ok — {} fait(s), 0 anomalie", st.facts.len());
    } else {
        println!("lint : {} anomalie(s)", probs.len());
        for p in probs {
            println!("  - {p}");
        }
        std::process::exit(1);
    }
}

/// One line in the wake for the night's illuminated dreams (read-only, best-effort).
/// Source: ~/.anima/eclairages.json (accumulated across the night's lots).
fn ligne_carnet(h: &std::path::Path, today: &str) -> Option<String> {
    let txt = std::fs::read_to_string(h.join("eclairages.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&txt).ok()?;
    let date = v.get("date").and_then(|d| d.as_str()).unwrap_or("");
    if !date.is_empty() && date != today {
        return None;
    }
    let lum = v.get("lumieres")?.as_array()?;
    let lum: Vec<&serde_json::Value> = lum
        .iter()
        .filter(|l| l.get("tri").and_then(|t| t.as_str()) != Some("écarter"))
        .collect();
    if lum.is_empty() {
        return None;
    }
    let mut lignes = vec![format!("🌙 Éclairé cette nuit : {} rêve(s)", lum.len())];
    for l in lum.iter().take(3) {
        let terme = l.get("terme").and_then(|x| x.as_str()).unwrap_or("");
        let comp = l
            .get("eclairage")
            .and_then(|e| e.get("comprendre"))
            .and_then(|x| x.as_str())
            .unwrap_or("");
        let comp: String = comp.chars().take(140).collect();
        lignes.push(format!("  · {terme} — {comp}"));
    }
    Some(lignes.join("\n"))
}

fn wake_cmd(args: &[String]) {
    let h = home::anima_home();
    let (j, st) = etat(&h);
    let palier = flag(args, "--palier")
        .and_then(|s| match s.trim().to_uppercase().as_str() {
            "S" => Some(anima_core::wake::Palier::S),
            "M" => Some(anima_core::wake::Palier::M),
            "L" => Some(anima_core::wake::Palier::L),
            _ => None,
        })
        .unwrap_or(anima_core::wake::Palier::S);
    let budget = flag(args, "--budget").and_then(|s| s.parse().ok()).unwrap_or_else(|| anima_core::wake::budget_de(palier));
    let identite_path = h.join("identity.md");
    let identite = std::fs::read_to_string(&identite_path).ok();
    let today = flag(args, "--today").unwrap_or_else(anima_core::facts::today);
    let vault = flag(args, "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok());
    let sujets = vault
        .map(|v| anima_core::sujets::charger_sujets(&std::path::Path::new(&v).join("2-Chantiers")))
        .unwrap_or_default();
    let w = anima_core::wake::build_sujets(&st, &sujets, &today, budget, identite.as_deref());
    let evs = j.read_all().unwrap_or_default();
    let mut texte = w.text.clone();
    if let Some(n) = anima_core::journal::nuit_ligne(&evs, &today) {
        texte = format!("{texte}\n\n{n}");
    }
    if let Some(l) = ligne_carnet(&h, &today) {
        texte = format!("{texte}\n\n{l}");
    }
    println!("{texte}");
    eprintln!("— {} tokens (budget {}), {} fait(s) référencé(s)", w.tokens, budget, w.refs.len());
}


/// Full JSON snapshot (read-only) — used by the Studio app and visual tests.
fn snapshot_cmd(args: &[String]) {
    let h = home::anima_home();
    let (_, st) = etat(&h);
    let j = Journal::in_home(&h);
    let evs = j.read_all().unwrap_or_default();
    let today = flag(args, "--today").unwrap_or_else(anima_core::facts::today);
    let vault = flag(args, "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok());
    let sujets = vault
        .as_ref()
        .map(|v| anima_core::sujets::charger_sujets(&std::path::Path::new(v).join("2-Chantiers")))
        .unwrap_or_default();
    let identite = std::fs::read_to_string(h.join("identity.md")).ok();
    let w = anima_core::wake::build_sujets(&st, &sujets, &today, 700, identite.as_deref());
    let reg = anima_core::acteurs::charger(&h);
    let verif = j.verify();
    let out = json!({
        "version": anima_core::VERSION,
        "today": today,
        "home": h.to_string_lossy(),
        "vault": vault.unwrap_or_default(),
        "wake": {"text": w.text, "tokens": w.tokens, "refs": w.refs},
        "faits": st.facts,
        "sujets": sujets,
        "acteurs": reg.acteurs,
        "evenements": evs,
        "lint": anima_core::facts::lint(&st),
        "journal_ok": verif.is_ok(),
        "journal_msg": match verif { Ok(n) => format!("{n} événement(s), chaîne valide"), Err(e) => e },
    });
    println!("{}", serde_json::to_string(&out).unwrap_or_else(|_| "{}".to_string()));
}

fn acteurs_cmd(args: &[String]) {
    let h = home::anima_home();
    let _ = home::ensure_home(&h);
    match args.first().map(String::as_str) {
        Some("init") => match anima_core::acteurs::init(&h) {
            Ok(r) => println!("registre écrit — {} acteur(s) → {}", r.acteurs.len(), anima_core::acteurs::chemin(&h).display()),
            Err(e) => {
                eprintln!("anima acteurs init : {e}");
                std::process::exit(1);
            }
        },
        Some("modele") => {
            let r = args.get(1).cloned().unwrap_or_default();
            let m = args.get(2).cloned().unwrap_or_default();
            let d = flag(args, "--date").unwrap_or_else(anima_core::facts::today);
            match anima_core::acteurs::changer_modele(&h, &r, &m, &d) {
                Ok(a) => println!("{} : modèle {} depuis le {}", a.ref_, a.modele, a.modele_depuis),
                Err(e) => {
                    eprintln!("anima acteurs modele : {e}");
                    std::process::exit(1);
                }
            }
        }
        _ => {
            let reg = anima_core::acteurs::charger(&h);
            for a in &reg.acteurs {
                println!(
                    "{} {} — {} — autorité: {}{}",
                    a.ref_,
                    a.nom,
                    a.role,
                    if a.autorite.is_empty() { "—".to_string() } else { a.autorite.join(", ") },
                    if a.modele.is_empty() { String::new() } else { format!(" — modèle: {} ({})", a.modele, a.modele_depuis) }
                );
            }
        }
    }
}

fn capturer_cmd(args: &[String]) {
    let texte = match args.first() {
        Some(x) => x.clone(),
        None => {
            eprintln!("anima capturer : texte attendu");
            std::process::exit(2);
        }
    };
    let vault = flag(&args[1..], "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok());
    let sujets = vault
        .map(|v| anima_core::sujets::charger_sujets(&std::path::Path::new(&v).join("2-Chantiers")))
        .unwrap_or_default();
    let (topic, methode) = anima_core::capture::route_capture(&sujets, &texte, 2.0);
    if topic.is_empty() {
        println!("sujet : (aucun)");
    } else {
        println!("sujet : {topic} ({methode})");
    }
    let assertions = anima_core::capture::extract_assertions(&texte, 2);
    if assertions.is_empty() {
        println!("assertions : (aucune)");
    }
    for a in assertions {
        println!("- [{} p{}] {}", a.genre, a.priorite, a.texte);
    }
    if anima_core::capture::a_secret(&texte) {
        println!("⚠ secret détecté — rien à capturer");
    }
}

fn session_cmd(args: &[String]) {
    if args.first().map(String::as_str) != Some("note") {
        eprintln!("anima session note <etat.json> <dossier Sessions> [--vault <vault>]");
        std::process::exit(2);
    }
    let etat_p = match args.get(1) {
        Some(p) => p.clone(),
        None => {
            eprintln!("anima session note : fichier d'état attendu");
            std::process::exit(2);
        }
    };
    let dir = match args.get(2) {
        Some(d) => d.clone(),
        None => {
            eprintln!("anima session note : dossier Sessions attendu");
            std::process::exit(2);
        }
    };
    let brut = match std::fs::read_to_string(&etat_p) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("anima session note : {e}");
            std::process::exit(1);
        }
    };
    let etat_s: anima_core::session::SessionState = match serde_json::from_str(&brut) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("anima session note : état illisible — {e}");
            std::process::exit(1);
        }
    };
    let h = home::anima_home();
    let (_, st) = etat(&h);
    let vault = flag(&args[2..], "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok());
    let sujets = vault
        .map(|v| anima_core::sujets::charger_sujets(&std::path::Path::new(&v).join("2-Chantiers")))
        .unwrap_or_default();
    match anima_core::session::observation_session(&st, &sujets, &etat_s, std::path::Path::new(&dir)) {
        Ok(n) => {
            if has_flag(&args[2..], "--json") {
                println!(
                    "{}",
                    json!({"path": n.path, "texte": n.texte, "lignes": n.lignes, "chars": n.chars, "wrote": n.wrote})
                );
            } else {
                println!(
                    "{}{} — {} ligne(s), {} car. → {}",
                    if n.wrote { "note écrite" } else { "note inchangée" },
                    "",
                    n.lignes,
                    n.chars,
                    n.path
                )
            }
        }
        Err(e) => {
            eprintln!("anima session note : {e}");
            std::process::exit(1);
        }
    }
}

fn faits_cmd(args: &[String]) {
    let h = home::anima_home();
    let (_, st) = etat(&h);
    let sujet = flag(args, "--sujet");
    let tous = has_flag(args, "--tous");
    let rows: Vec<serde_json::Value> = st
        .facts
        .iter()
        .filter(|f| sujet.as_deref().map(|s| f.sujet == s).unwrap_or(true))
        .filter(|f| tous || f.statut == anima_core::facts::Statut::Vive)
        .map(|f| {
            serde_json::json!({
                "id": f.id,
                "sujet": f.sujet,
                "text": f.texte,
                "texte": f.texte,
                "status": f.statut.as_str(),
                "preuve": f.preuve.as_str(),
                "valide_du": f.valide_du,
                "remplace": f.remplace,
                "remplace_par": f.remplace_par,
            })
        })
        .collect();
    println!("{}", serde_json::to_string(&rows).unwrap_or_else(|_| "[]".to_string()));
}

fn sujets_cmd(args: &[String]) {
    let dir = match args.first() {
        Some(d) => d.clone(),
        None => {
            eprintln!("anima sujets : dossier 2-Chantiers attendu");
            std::process::exit(2);
        }
    };
    let sujets = anima_core::sujets::charger_sujets(std::path::Path::new(&dir));
    if has_flag(args, "--json") {
        let today = flag(args, "--today").unwrap_or_else(anima_core::facts::today);
        let arr: Vec<serde_json::Value> = sujets
            .iter()
            .map(|s| {
                let body = anima_core::sujets::lire_note(std::path::Path::new(&s.fichier)).map(|n| n.body).unwrap_or_default();
                let absences: Vec<String> = {
                    let mut out = Vec::new();
                    let mut dedans = false;
                    for l in body.lines() {
                        let tr = l.trim();
                        if tr.starts_with('#') {
                            dedans = tr.to_lowercase().contains("absence");
                            continue;
                        }
                        if dedans && tr.starts_with("- ") {
                            out.push(tr[2..].trim().to_string());
                        }
                    }
                    out
                };
                serde_json::json!({
                    "tier": anima_core::chaleur::tier_of(&s.last_touch, &today),
                    "heat": anima_core::chaleur::chaleur_sujet(s, &today),
                    "age": anima_core::chaleur::age_days(&s.last_touch, &today).unwrap_or(0),
                    "slug": s.topic,
                    "topic": s.topic,
                    "title": s.title,
                    "status": s.status,
                    "last_touch": s.last_touch,
                    "prochain_pas": s.prochain_pas,
                    "nxt": s.prochain_pas,
                    "cible": s.cible,
                    "intention": s.intention,
                    "echeance": s.echeance,
                    "sous_cibles": s.sous_cibles,
                    "body": body,
                    "absences": absences,
                    "meta": {},
                    "full": format!("{} {} {} {}", s.title, s.cible, s.intention, s.prochain_pas),
                })
            })
            .collect();
        println!("{}", serde_json::to_string(&arr).unwrap_or_else(|_| "[]".to_string()));
        return;
    }
    for s in &sujets {
        println!("{} · {} · {} — cible : {} · prochain pas : {}", s.topic, s.title, s.status, s.cible, s.prochain_pas);
    }
    eprintln!("— {} sujet(s)", sujets.len());
}

fn sessions_cmd(args: &[String]) {
    let dir = match args.first() {
        Some(d) => d.clone(),
        None => {
            eprintln!("anima sessions : dossier Sessions attendu");
            std::process::exit(2);
        }
    };
    let sessions = anima_core::sessions::charger_sessions(std::path::Path::new(&dir));
    for s in &sessions {
        println!("{} · {} · {} · sujets : {}", s.id, s.date, s.status, s.sujets.join(", "));
    }
    eprintln!("— {} session(s)", sessions.len());
}

fn mini_cmd(args: &[String]) {
    let topic = match args.first() {
        Some(x) => x.clone(),
        None => {
            eprintln!("anima mini <sujet> [\"<question>\"] [--vault <vault>] [--budget N]");
            std::process::exit(2);
        }
    };
    let query = args.get(1).filter(|s| !s.starts_with("--")).cloned().unwrap_or_default();
    let h = home::anima_home();
    let (_, st) = etat(&h);
    let vault = flag(&args[1..], "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok()).unwrap_or_else(|| {
        eprintln!("anima mini : --vault (ou ANIMA_VAULT) attendu");
        std::process::exit(2);
    });
    let sujets = anima_core::sujets::charger_sujets(&std::path::Path::new(&vault).join("2-Chantiers"));
    let budget: usize = flag(&args[1..], "--budget").and_then(|b| b.parse().ok()).unwrap_or(160);
    match anima_core::mini::mini_paquet(&sujets, &st, &topic, &query, budget) {
        Some(p) => println!("{p}"),
        None => {
            eprintln!("anima mini : sujet inconnu « {topic} »");
            std::process::exit(1);
        }
    }
}

fn rappel_cmd(args: &[String]) {
    let vault = flag(args, "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok()).unwrap_or_else(|| {
        eprintln!("anima rappel : --vault (ou ANIMA_VAULT) attendu");
        std::process::exit(2);
    });
    let today = flag(args, "--today").unwrap_or_else(anima_core::facts::today);
    let sujets = anima_core::sujets::charger_sujets(&std::path::Path::new(&vault).join("2-Chantiers"));
    println!("{}", anima_core::mini::micro_rappel(&sujets, &today, 4));
}

fn source_cmd(args: &[String]) {
    let rref = match args.first() {
        Some(x) => x.clone(),
        None => {
            eprintln!("anima source <ref|sujet> [--needle texte] [--db fichier] [--vault <vault>]");
            std::process::exit(2);
        }
    };
    let db = anima_core::source::trouver_state_db(&flag(args, "--db").unwrap_or_default()).unwrap_or_else(|| {
        eprintln!("anima source : state.db introuvable (--db ou HERMES_STATE_DB)");
        std::process::exit(1);
    });
    let vault = flag(args, "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok()).unwrap_or_default();
    let dir = std::path::Path::new(&vault).join("2-Chantiers");
    match anima_core::source::cmd_source(&db, &dir, &rref, &flag(args, "--needle").unwrap_or_default()) {
        Ok(s) => println!("{s}"),
        Err(e) => {
            eprintln!("anima source : {e}");
            std::process::exit(1);
        }
    }
}

fn verifier_cmd(args: &[String]) {
    let question = match args.first() {
        Some(x) => x.clone(),
        None => {
            eprintln!("anima verifier \"<question>\" [--sujet X] [--vault <vault>] [--date AAAA-MM-JJ]");
            std::process::exit(2);
        }
    };
    let vault = flag(&args[1..], "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok()).unwrap_or_else(|| {
        eprintln!("anima verifier : --vault (ou ANIMA_VAULT) attendu");
        std::process::exit(2);
    });
    let dir = std::path::Path::new(&vault).join("2-Chantiers");
    let date = flag(&args[1..], "--date").unwrap_or_else(anima_core::facts::today);
    match anima_core::source::verifier(&dir, &question, &flag(&args[1..], "--sujet").unwrap_or_default(), &date) {
        Ok(s) => println!("{s}"),
        Err(e) => {
            eprintln!("anima verifier : {e}");
            std::process::exit(1);
        }
    }
}

fn chaleur_cmd(quoi: &str, args: &[String]) {
    let vault = flag(args, "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok()).unwrap_or_else(|| {
        eprintln!("anima {quoi} : --vault (ou ANIMA_VAULT) attendu");
        std::process::exit(2);
    });
    let today = flag(args, "--today").unwrap_or_else(anima_core::facts::today);
    let sujets = anima_core::sujets::charger_sujets(&std::path::Path::new(&vault).join("2-Chantiers"));
    match quoi {
        "hot" => {
            let mut v: Vec<(f64, &anima_core::sujets::Sujet)> = sujets.iter().map(|s| (anima_core::chaleur::chaleur_sujet(s, &today), s)).collect();
            v.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
            for (h, s) in v.iter().take(12) {
                let t = anima_core::chaleur::tier_of(&s.last_touch, &today);
                let age = anima_core::chaleur::age_days(&s.last_touch, &today).unwrap_or(0) as f64;
                let contacts = anima_core::sujets::lire_note(std::path::Path::new(&s.fichier))
                    .map(|n| anima_core::mini::lignes_journal(&n.body).len())
                    .unwrap_or(0);
                println!(
                    "{} {}  ({} · {} contacts · chaleur {:.3})",
                    anima_core::chaleur::tier_icone(t),
                    s.title,
                    anima_core::chaleur::age_label(age),
                    contacts,
                    h
                );
            }
        }
        "tiers" => {
            for tier in ["chaud", "frais", "actif", "dormant", "froid"] {
                let g: Vec<&anima_core::sujets::Sujet> = sujets.iter().filter(|s| anima_core::chaleur::tier_of(&s.last_touch, &today) == tier).collect();
                if g.is_empty() {
                    continue;
                }
                println!("{} {}", anima_core::chaleur::tier_icone(tier), tier.to_uppercase());
                for s in g {
                    let age = anima_core::chaleur::age_days(&s.last_touch, &today).unwrap_or(0) as f64;
                    println!("  {}", format!("{} ({})", s.title, anima_core::chaleur::age_label(age)));
                }
            }
        }
        "echeances" => {
            let horizon: i64 = flag(args, "--horizon").and_then(|h| h.parse().ok()).unwrap_or(7);
            for (slug, title, ech, days) in anima_core::chaleur::echeances_dues(&sujets, &today, horizon) {
                let etat = if days < 0 { format!("dépassée depuis {} j", -days) } else { format!("dans {} j", days) };
                println!("{} ({}) — {} ({})", title, slug, ech, etat);
            }
        }
        "voyant" => {
            let topic = args.first().cloned().unwrap_or_default();
            let (c, r) = anima_core::chaleur::voyant(&sujets, &topic, &today);
            println!("{topic} : {c} — {r}");
        }
        _ => {}
    }
}

/// Night pass, v0: repair (chain check, index rebuild, journal backup) and
/// read-only triage (heat tiers, due deadlines). It never writes a fact and
/// never applies decay: it only appends one `nuit` event carrying the counts.
fn reve_cmd(args: &[String]) {
    let h = home::anima_home();
    let (_, st) = etat(&h);
    let n: usize = flag(args, "--n").and_then(|x| x.parse().ok()).unwrap_or(5);
    let max_df: usize = flag(args, "--max-df").and_then(|x| x.parse().ok()).unwrap_or(3);
    let today = flag(args, "--today").unwrap_or_else(anima_core::facts::today);
    let vault = flag(args, "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok());
    let sujets = vault
        .as_ref()
        .map(|v| anima_core::sujets::charger_sujets(&std::path::Path::new(v).join("2-Chantiers")))
        .unwrap_or_default();
    // Incubation: topics touched today; fallback to the most recently touched one.
    let mut jour: Vec<String> = sujets.iter().filter(|s| s.last_touch == today).map(|s| s.topic.clone()).collect();
    if jour.is_empty() {
        if let Some(s) = sujets.iter().filter(|s| !s.last_touch.is_empty()).max_by(|a, b| a.last_touch.cmp(&b.last_touch)) {
            jour.push(s.topic.clone());
        }
    }
    let lot: usize = flag(args, "--lot").and_then(|x| x.parse().ok()).unwrap_or(0);
    let lots: usize = flag(args, "--lots").and_then(|x| x.parse().ok()).unwrap_or(1);
    let cands = anima_core::reve::candidats_v2(&st, &today, &jour, 30, n, max_df, lot);
    let contexte: Vec<serde_json::Value> = sujets
        .iter()
        .filter(|s| {
            jour.contains(&s.topic)
                || cands.iter().any(|c| c.sujet_a == s.topic || c.sujet_b == s.topic)
        })
        .map(|s| {
            serde_json::json!({
                "topic": s.topic,
                "cible": s.cible,
                "prochain_pas": s.prochain_pas,
                "intention": s.intention
            })
        })
        .collect();
    let carnet = serde_json::json!({"date": today, "lot": lot, "lots": lots, "pairs": cands, "contexte": contexte});
    let path = h.join("carnet_nuit.json");
    let _ = std::fs::write(&path, serde_json::to_string_pretty(&carnet).unwrap_or_default());
    if has_flag(args, "--json") {
        println!("{}", serde_json::to_string_pretty(&cands).unwrap_or_default());
        return;
    }
    println!("🌙 Carnet de la nuit — lot {}/{} — {} rapprochement(s) — incubation : {}", lot + 1, lots, cands.len(), if jour.is_empty() { "—".to_string() } else { jour.join(", ") });
    for (i, r) in cands.iter().enumerate() {
        let quoi = if r.raisons.is_empty() { String::new() } else { format!(" [{}]", r.raisons.join(" · ")) };
        println!(
            "{}. {} ({}) × {} ({}) — score {:.1}{} — communs : {}",
            i + 1, r.a, r.sujet_a, r.b, r.sujet_b, r.score, quoi, r.communs.join(" ")
        );
        println!("   A : {}", r.texte_a.chars().take(160).collect::<String>());
        println!("   B : {}", r.texte_b.chars().take(160).collect::<String>());
    }
    if cands.is_empty() {
        println!("  (aucune coïncidence rare ce soir)");
    }
}

fn nuit_cmd(args: &[String]) {
    let h = home::anima_home();
    let (j, st) = etat(&h);
    let today = flag(args, "--today").unwrap_or_else(anima_core::facts::today);
    let vault = flag(args, "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok());
    let sujets = vault
        .as_ref()
        .map(|v| anima_core::sujets::charger_sujets(&std::path::Path::new(v).join("2-Chantiers")))
        .unwrap_or_default();

    // 1) repair: hash chain, index, backup copy
    let chaine_ok = j.verify().is_ok();
    let chaine = match j.verify() {
        Ok(n) => format!("{n} événements, chaîne valide"),
        Err(e) => format!("CHAÎNE INVALIDE — {e}"),
    };
    let idx_n = anima_core::index::rebuild(&h, &st).unwrap_or(0);
    let mut copie = String::from("—");
    if !has_flag(args, "--sans-copie") && j.path.exists() {
        let dir = h.join("backups");
        let dest = dir.join(format!("journal-{today}.jsonl"));
        let _ = std::fs::create_dir_all(&dir);
        if dest.exists() {
            copie = format!("{} (déjà là)", dest.file_name().unwrap_or_default().to_string_lossy());
        } else if std::fs::copy(&j.path, &dest).is_ok() {
            copie = dest.file_name().unwrap_or_default().to_string_lossy().to_string();
        } else {
            copie = "échec".to_string();
        }
    }

    // 2) triage: heat tiers and due deadlines (read-only)
    let (mut chaud, mut frais, mut actif, mut dormant, mut froid) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for s in &sujets {
        match anima_core::chaleur::tier_of(&s.last_touch, &today) {
            "chaud" => chaud += 1,
            "frais" => frais += 1,
            "actif" => actif += 1,
            "dormant" => dormant += 1,
            "froid" => froid += 1,
            _ => {}
        }
    }
    let dues = anima_core::chaleur::echeances_dues(&sujets, &today, 0);
    let vivants = st.vivants().len();

    println!("🌙 nuit — {today}");
    println!("  réparé   : {chaine} · index reconstruit ({idx_n} faits) · copie {copie}");
    if sujets.is_empty() {
        println!("  trié     : — (aucun sujet lu ; --vault ou ANIMA_VAULT attendu)");
    } else {
        println!(
            "  trié     : {} sujet(s) — {chaud} chaud · {frais} frais · {actif} actif · {dormant} dormant · {froid} froid",
            sujets.len()
        );
    }
    if dues.is_empty() {
        println!("  à voir   : aucune échéance due · {vivants} fait(s) vivant(s)");
    } else {
        println!("  à voir   : {} échéance(s) due(s) · {vivants} fait(s) vivant(s)", dues.len());
        for (slug, title, ech, days) in &dues {
            let etat = if *days < 0 { format!("dépassée depuis {} j", -days) } else { format!("dans {} j", days) };
            println!("      – {title} ({slug}) — {ech} ({etat})");
        }
    }

    // 3) one journal line — the night's only footprint; no fact is touched
    if !has_flag(args, "--sans-journal") {
        let payload = json!({
            "today": today,
            "chaine_ok": chaine_ok,
            "index": idx_n,
            "copie": copie,
            "sujets": sujets.len(),
            "chaud": chaud,
            "frais": frais,
            "actif": actif,
            "dormant": dormant,
            "froid": froid,
            "echeances_dues": dues.len(),
            "vivants": vivants,
        });
        let acteur = flag(args, "--acteur").unwrap_or_else(|| "A-2".to_string());
        match j.add("nuit", &acteur, None, None, None, payload) {
            Ok(ev) => println!("  journal  : {} (nuit)", ev.ref_),
            Err(e) => {
                eprintln!("anima nuit : journal — {e}");
                std::process::exit(1);
            }
        }
    }
}

fn last_cmd(args: &[String]) {
    let h = home::anima_home();
    let sid = match args.first() {
        Some(x) => x.clone(),
        None => {
            eprintln!("anima last <session_id> [sujet]");
            std::process::exit(2);
        }
    };
    match args.get(1) {
        Some(slug) => match anima_core::session::set_last_topic(&h, &sid, slug) {
            Ok(()) => println!("✓ dernier sujet de {sid} : {slug}"),
            Err(e) => {
                eprintln!("anima last : {e}");
                std::process::exit(1);
            }
        },
        None => println!("{}", anima_core::session::get_last_topic(&h, &sid)),
    }
}

fn sujet_cmd(args: &[String]) {
    let sous = args.first().cloned().unwrap_or_default();
    let topic = args.get(1).cloned().unwrap_or_default();
    let texte = args.get(2).cloned().unwrap_or_default();
    if sous.is_empty() || topic.is_empty() || texte.is_empty() {
        eprintln!("anima sujet <touch|next|echeance> <sujet> <texte|date> [--ref s:…] [--deduit] [--vault <vault>] [--date AAAA-MM-JJ]");
        std::process::exit(2);
    }
    let vault = flag(&args[3..], "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok()).unwrap_or_else(|| {
        eprintln!("anima sujet : --vault (ou ANIMA_VAULT) attendu");
        std::process::exit(2);
    });
    let dir = std::path::Path::new(&vault).join("2-Chantiers");
    let date = flag(&args[3..], "--date").unwrap_or_else(anima_core::facts::today);
    let r = match sous.as_str() {
        "touch" => anima_core::sujets::touch(&dir, &topic, &texte, &flag(&args[3..], "--ref").unwrap_or_default(), has_flag(&args[3..], "--deduit"), &date),
        "next" => anima_core::sujets::next(&dir, &topic, &texte, &date),
        "echeance" => anima_core::sujets::echeance(&dir, &topic, &texte),
        "absence" => anima_core::sujets::absence(&dir, &topic, &texte, &date),
        _ => Err(format!("sous-commande inconnue : {sous}")),
    };
    match r {
        Ok(m) => println!("{m}"),
        Err(e) => {
            eprintln!("anima sujet : {e}");
            std::process::exit(1);
        }
    }
}

fn resume_cmd(args: &[String]) {
    let topic = match args.first() {
        Some(x) => x.clone(),
        None => {
            eprintln!("anima resume : sujet attendu");
            std::process::exit(2);
        }
    };
    let h = home::anima_home();
    let (_, st) = etat(&h);
    let vault = flag(args, "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok());
    let sujets = vault
        .map(|v| anima_core::sujets::charger_sujets(&std::path::Path::new(&v).join("2-Chantiers")))
        .unwrap_or_default();
    if let Some(s) = anima_core::sujets::get(&sujets, &topic) {
        println!("{} — {} · {}", s.topic, s.title, s.status);
        if !s.cible.is_empty() {
            println!("cible : {}", s.cible);
        }
        if !s.intention.is_empty() {
            println!("intention : {}", s.intention);
        }
        if !s.prochain_pas.is_empty() {
            println!("prochain pas : {}", s.prochain_pas);
        }
        if !s.echeance.is_empty() {
            println!("échéance : {}", s.echeance);
        }
        if !s.last_touch.is_empty() {
            println!("dernier contact : {}", s.last_touch);
        }
    }
    if let Some(f) = facts::fiche_sujet(&st, &topic) {
        print!("{f}");
    } else if anima_core::sujets::get(&sujets, &topic).is_none() {
        eprintln!("anima resume : sujet inconnu « {topic} »");
        std::process::exit(1);
    }
}

fn brief_cmd(args: &[String]) {
    let h = home::anima_home();
    let (_, st) = etat(&h);
    let budget: usize = flag(args, "--budget").and_then(|b| b.parse().ok()).unwrap_or(1400);
    let identite = std::fs::read_to_string(h.join("identity.md")).ok();
    let today = flag(args, "--today").unwrap_or_else(anima_core::facts::today);
    let vault = flag(args, "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok());
    let sujets = vault
        .map(|v| anima_core::sujets::charger_sujets(&std::path::Path::new(&v).join("2-Chantiers")))
        .unwrap_or_default();
    let w = anima_core::wake::build_sujets(&st, &sujets, &today, budget, identite.as_deref());
    println!("{}", w.text);
    eprintln!("— {} tokens (budget {budget}), {} fait(s) référencé(s)", w.tokens, w.refs.len());
}

fn pull_cmd(args: &[String]) {
    let sujet = match args.first() {
        Some(s) => s,
        None => {
            eprintln!("anima pull : sujet attendu");
            std::process::exit(2);
        }
    };
    let h = home::anima_home();
    let (_, st) = etat(&h);
    match facts::fiche_sujet(&st, sujet) {
        Some(f) => print!("{f}"),
        None => {
            eprintln!("anima pull : sujet inconnu « {sujet} »");
            std::process::exit(1);
        }
    }
}

fn search_cmd(args: &[String]) {
    let h = home::anima_home();
    let q = args.join(" ");
    match index::search(&h, &q, 10) {
        Ok(rows) => {
            for (id, sujet, preuve, texte) in rows {
                println!("- {id} [{preuve}] {sujet} — {}", texte.chars().take(140).collect::<String>());
            }
        }
        Err(e) => {
            eprintln!("anima search : {e}");
            std::process::exit(1);
        }
    }
}

fn stats_cmd() {
    let h = home::anima_home();
    let (_, st) = etat(&h);
    let mut sujets: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for f in &st.facts {
        sujets.insert(f.sujet.as_str());
    }
    let n = |p: fn(&anima_core::facts::Fact) -> bool| st.facts.iter().filter(|f| p(f)).count();
    use anima_core::facts::Statut::*;
    println!(
        "stats — {} faits · {} vivants · {} supplantés · {} écartés · {} dormants · {} sujets",
        st.facts.len(),
        n(|f| f.statut == Vive),
        n(|f| f.statut == Supplantee),
        n(|f| f.statut == Ecartee),
        n(|f| f.statut == Dormante),
        sujets.len()
    );
}

fn export_cmd(args: &[String]) {
    let h = home::anima_home();
    let (_, st) = etat(&h);
    let format = flag(args, "--format").unwrap_or_else(|| "md".to_string());
    let contenu = match format.as_str() {
        "json" => serde_json::to_string_pretty(&st.facts).unwrap_or_default(),
        _ => {
            let mut sujets: Vec<String> = st.facts.iter().map(|f| f.sujet.clone()).collect();
            sujets.sort();
            sujets.dedup();
            let mut out = String::new();
            for s in sujets {
                if let Some(f) = facts::fiche_sujet(&st, &s) {
                    out.push_str(&f);
                    out.push('\n');
                }
            }
            out
        }
    };
    match flag(args, "--out") {
        Some(path) => {
            if let Err(e) = std::fs::write(&path, &contenu) {
                eprintln!("anima export : {e}");
                std::process::exit(1);
            }
            println!("export → {path} ({} faits, format {format})", st.facts.len());
        }
        None => print!("{contenu}"),
    }
}

fn projeter_cmd(args: &[String]) {
    let dest = match args.first() {
        Some(d) => d.clone(),
        None => {
            eprintln!("anima projeter : dossier de destination attendu");
            std::process::exit(2);
        }
    };
    let h = home::anima_home();
    let (_, st) = etat(&h);
    match anima_core::projection::projeter(&st, std::path::Path::new(&dest)) {
        Ok(n) => println!("projection écrite — {n} fichier(s) → {dest}"),
        Err(e) => {
            eprintln!("anima projeter : {e}");
            std::process::exit(1);
        }
    }
}

fn compteur_cmd() {
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    match j.read_all() {
        Ok(evs) => {
            let c = anima_core::arbitre::compteur(&evs);
            println!(
                "compteur — candidats {} · écrits {} · refusés {} · écart {}",
                c.candidats, c.ecrits, c.refuses, c.ecarts
            );
            if c.ecarts > 0 {
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("anima compteur : {e}");
            std::process::exit(1);
        }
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
        Some("wake") => wake_cmd(&args[1..]),
        Some("journal") => journal_cmd(&args[1..]),
        Some("fait") => fait_cmd(&args[1..]),
        Some("index") => index_cmd(&args[1..]),
        Some("lint") => lint_cmd(),
        Some("compteur") => compteur_cmd(),
        Some("acteurs") => acteurs_cmd(&args[1..]),
        Some("snapshot") => snapshot_cmd(&args[1..]),
        Some("pull") => pull_cmd(&args[1..]),
        Some("resume") => resume_cmd(&args[1..]),
        Some("sujet") => sujet_cmd(&args[1..]),
        Some("last") => last_cmd(&args[1..]),
        Some("mini") => mini_cmd(&args[1..]),
        Some("rappel") => rappel_cmd(&args[1..]),
        Some("hot") => chaleur_cmd("hot", &args[1..]),
        Some("tiers") => chaleur_cmd("tiers", &args[1..]),
        Some("echeances") => chaleur_cmd("echeances", &args[1..]),
        Some("voyant") => chaleur_cmd("voyant", &args[1..]),
        Some("nuit") => nuit_cmd(&args[1..]),
        Some("reve") => reve_cmd(&args[1..]),
        Some("source") => source_cmd(&args[1..]),
        Some("verifier") => verifier_cmd(&args[1..]),
        Some("brief") => brief_cmd(&args[1..]),
        Some("sujets") => sujets_cmd(&args[1..]),
        Some("faits") => faits_cmd(&args[1..]),
        Some("session") => session_cmd(&args[1..]),
        Some("capturer") => capturer_cmd(&args[1..]),
        Some("plugin") => plugin_cmd(&args[1..]),
        Some("sessions") => sessions_cmd(&args[1..]),
        Some("search") => search_cmd(&args[1..]),
        Some("stats") => stats_cmd(),
        Some("export") => export_cmd(&args[1..]),
        Some("projeter") => projeter_cmd(&args[1..]),
        Some("ref") => ref_cmd(&args[1..]),
        Some(cmd) => {
            eprintln!("anima : commande inconnue « {cmd} » (voir anima --help)");
            std::process::exit(2);
        }
    }
}

/// JSON facade of the anima-memory plugin (parity with the former memory_logic.py):
/// decisions, constellation, usage, match, echeances, capture, supersede.
fn plugin_cmd(args: &[String]) {
    let sous = args.first().cloned().unwrap_or_default();
    let rest = &args[1..];
    let vault = flag(rest, "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok()).unwrap_or_default();
    let dir = std::path::Path::new(&vault).join("2-Chantiers");
    let h = home::anima_home();
    match sous.as_str() {
        "decisions" => {
            let texte = rest.first().cloned().unwrap_or_default();
            let l = anima_core::parite::decision_lines(&texte, 2);
            println!("{}", serde_json::to_string(&l).unwrap_or_else(|_| "[]".into()));
        }
        "constellation" => {
            let texte = rest.first().cloned().unwrap_or_default();
            let c = anima_core::parite::constellation(&dir, &texte);
            println!("{}", serde_json::to_string(&c).unwrap_or_else(|_| "[]".into()));
        }
        "usage" => {
            let slug = rest.first().cloned().unwrap_or_default();
            let resp = rest.get(1).cloned().unwrap_or_default();
            println!("{}", if anima_core::parite::response_uses_topic(&dir, &slug, &resp) { "1" } else { "0" });
        }
        "match" => {
            let texte = rest.first().cloned().unwrap_or_default();
            let seuil: f64 = flag(rest, "--seuil").and_then(|s| s.parse().ok()).unwrap_or(2.0);
            let sujets = anima_core::sujets::charger_sujets(&dir);
            let hs = anima_core::mini::match_topics_gated(&sujets, &texte, 3, seuil);
            let arr: Vec<Value> = hs.iter().map(|(sc, slug)| json!({"score": sc, "slug": slug})).collect();
            println!("{}", serde_json::to_string(&arr).unwrap_or_else(|_| "[]".into()));
        }
        "echeances" => {
            let horizon: i64 = flag(rest, "--horizon").and_then(|x| x.parse().ok()).unwrap_or(7);
            let today = flag(rest, "--today").unwrap_or_else(anima_core::facts::today);
            let sujets = anima_core::sujets::charger_sujets(&dir);
            let arrete: Vec<Value> = anima_core::chaleur::echeances_dues(&sujets, &today, horizon)
                .iter()
                .map(|(slug, title, ech, days)| {
                    let nxt = sujets.iter().find(|s| &s.topic == slug).map(|s| {
                        let t = s.prochain_pas.trim();
                        t.chars().take(120).collect::<String>()
                    }).unwrap_or_default();
                    json!({"slug": slug, "title": title, "echeance": ech, "nxt": nxt, "days": days})
                })
                .collect();
            println!("{}", serde_json::to_string(&arrete).unwrap_or_else(|_| "[]".into()));
        }
        "capture" => {
            let texte = rest.first().cloned().unwrap_or_default();
            let seuil: f64 = flag(rest, "--seuil").and_then(|s| s.parse().ok()).unwrap_or(2.0);
            let sujets = anima_core::sujets::charger_sujets(&dir);
            let (slug, via) = anima_core::capture::route_capture(&sujets, &texte, seuil);
            let assertions: Vec<Value> = anima_core::capture::extract_assertions(&texte, 2)
                .iter()
                .map(|a| json!({"kind": a.genre, "text": a.texte}))
                .collect();
            let out = json!({
                "slug": slug, "via": via,
                "secret": anima_core::capture::a_secret(&texte),
                "assertions": assertions,
            });
            println!("{out}");
        }
        "note-block" => {
            let budget: usize = rest.first().and_then(|x| x.parse().ok()).unwrap_or(200);
            let texte = rest.get(1).cloned().unwrap_or_default();
            println!("{}", anima_core::parite::session_note_block(&texte, budget));
        }
        "supersede" => {
            let slug = rest.first().cloned().unwrap_or_default();
            let texte = rest.get(1).cloned().unwrap_or_default();
            let (_, st) = etat(&h);
            let live: Vec<(String, String)> = st
                .facts
                .iter()
                .filter(|f| f.sujet == slug && f.statut == anima_core::facts::Statut::Vive)
                .map(|f| (f.id.clone(), f.texte.clone()))
                .collect();
            let id = anima_core::parite::supersede_target(&live, &texte).unwrap_or_default();
            let out = json!({"mode": anima_core::parite::sup_mode(&texte), "id": id});
            println!("{out}");
        }
        _ => {
            eprintln!("anima plugin <decisions|constellation|usage|match|echeances|capture|supersede> …");
            std::process::exit(2);
        }
    }
}
