use std::env;

use anima_core::facts::{self, Facts, NewFact, Preuve, TypeFait};
use anima_core::home;
use anima_core::index;
use anima_core::journal::{fiche, is_known_kind, Journal};
use serde_json::{json, Value};

fn usage() {
    println!("anima {} — ANIMA Studio", anima_core::VERSION);
    println!("usage :");
    println!(
        "  anima journal add <kind> [--objet REF] [--sujet S] [--acteur A-…] [--payload JSON]"
    );
    println!("  anima journal verify | tail [N]");
    println!("  anima fait new <sujet> <texte> [--preuve etabli|demontre|rapporte|conteste] [--type fait|recit|etat|evenement|preference|plan|assistant]");
    println!(
        "               [--valide YYYY-MM-DD] [--source S] [--origines R-…,R-…] [--reserves a|b]"
    );
    println!("               [--tags a,b] [--deduit] [--remplace F-…] [--acteur A-…] [--pour A-…]");
    println!("  anima fait list [sujet] [--tous] [--acteur A-…] [--pour A-…]");
    println!("  anima fait show <F-…>");
    println!("  anima fait ecarte <F-…> [--motif texte]");
    println!("  anima fait dormir <F-…>");
    println!("  anima fait reveiller <F-…>");
    println!("  anima fait preuve <F-…> <niveau> [--ref R-…]");
    println!("  anima fait vrai-au <date> [sujet]");
    println!("  anima fait appris-le <date>");
    println!("  anima index rebuild | search <mots…>");
    println!(
        "  anima lint | compteur | acteurs [init | modele A-2 <modele> | espaces A-3 perso:A-3]"
    );
    println!("  anima wake | brief [--budget N] [--vault <vault>] · resume <sujet>");
    println!(
        "  anima janus [sujet] [--json] — lecture arrière : d'où vient un sujet (pivot + trace)"
    );
    println!("  anima dossier [sujet] [--json] — le dossier de preuves : faits vivants, chaîne ancien → nouveau, contestations");
    println!("  anima jours <AAAA-MM-JJ> [AAAA-MM-JJ] — écart en jours entre deux dates (ou depuis aujourd'hui)");
    println!("  anima temps \"<expression>\" [--le AAAA-MM-JJ] — algèbre du temps : « il y a 3 jours » → 2026-12-23");
    println!("  anima calendrier [AAAA-MM]        (index des jours ; grille d'un mois)");
    println!("  anima sujet <touch|next|echeance|absence> <sujet> <texte|date> [--ref] [--deduit] [--vault <vault>]");
    println!("  anima mini <sujet> [\"<question>\"] [--vault] · rappel [--vault]");
    println!("  anima hot | tiers | echeances [--horizon N] [--today] · voyant <sujet>  [--vault]");
    println!("  anima source <s:sess/m:id|sujet> [--needle] [--db] · verifier \"<question>\" [--sujet] [--vault]");
    println!("  anima last <session_id> [sujet]   (dernier sujet touché, état par session)");
    println!(
        "  anima pull <sujet> · search <mots> · stats · export [--format md|json] [--out fichier]"
    );
    println!("  anima sujets <dossier 2-Chantiers> · sessions <dossier Sessions>");
    println!("  anima session note <etat.json> <dossier Sessions> [--vault <vault>]");
    println!("  anima capturer \"<texte>\" [--vault <vault>]");
    println!("  anima projeter <dossier>   (Markdown : Faits/, Sujets/, MOC — n'écrit que dans ce dossier)");
    println!(
        "  anima ref <REF> · why <REF|question> — pourquoi ANIMA croit ça (preuve, date, chaîne)"
    );
    println!("  anima mcp [--vault <vault>] [--allow-write] — serveur MCP (Model Context Protocol) sur stdio");
    println!("  anima mcp install [--client claude-code|cursor|claude-desktop|windsurf|codex] [--vault V] [--path F] [--print] — écrit la config MCP");
    println!("  anima gmes — adaptateur GMES v1.0 (JSONL sur stdin/stdout, pistes 1A / 1B / 2) — aucun modèle");
    println!("  anima oublie <REF> | --sujet <sujet> | --tout [--oui] — purge explicite (rechaîne le journal, écrit l'événement efface)");
    println!("  anima veille [--vault <vault>] — détecte les éditions humaines des notes du vault → événements sujet_maj");
    println!("  anima export --format journal --out <fichier> — journal complet + tête de chaîne (vérifiable hors ligne)");
    println!(
        "  anima verify <fichier> — vérifie une chaîne exportée : seq, prev, hash, refs uniques"
    );
    println!("  anima sante [--vault <vault>] [--jours 30] [--json] — santé mémoire : orphelins, contestés, échéances, inactifs");
    println!("  anima reve [--json] [--appliquer O1] — la passe de consolidation : quasi-doublons proposés en fusion (n'écrit que sur --appliquer)");
    println!("  anima registre add <AAAA-MM-JJ> <sujet> <quoi> [--statut fait|plan] [--citation \"…\"] [--source s:…] — registre des occurrences");
    println!("  anima registre [--sujet S] [--du AAAA-MM-JJ] [--au AAAA-MM-JJ] [--statut fait|plan] [--json] — liste datée");
    println!("  anima registre import <fichier.jsonl> — import en lot d'occurrences");
    println!("  anima ingestion [--a-faire [--json]] · --executer [--url U] [--modele M] [--limite N] — la file d'ingestion et son runner (modele OpenAI-compatible, http)");
    println!("  anima contexte \"<question>\" [--k N] [--sans-liens] [--avec-dormants] [--max-bytes N] — contexte daté + TOTAL + protocole deux passes");
    println!("  anima fait contrat <REF> [--off] — contrat de preuve : ce fait est toujours servi dans le wake");
    println!("  anima import <faits.json> [--source s:…] — réimporte des faits (format de `anima export --format json`)");
    println!("  anima import journal <fichier.json> — relit un export `anima-journal` (v1) dans un ANIMA_HOME vide ; chaîne vérifiée avant écriture");
    println!("  anima import chatgpt|claude|gemini <conversations.json> [--sujet S] · claude-code|notion <fichier|dossier> — importe un historique");
    println!("  anima --version");
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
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
            match j.add(
                &kind,
                &acteur,
                objet.as_deref(),
                sujet.as_deref(),
                None,
                payload,
            ) {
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
                        println!(
                            "{} {} {} {} {}",
                            ev.seq,
                            ev.ts,
                            ev.kind,
                            ev.ref_,
                            ev.objet.clone().unwrap_or_default()
                        );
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
        println!(
            "  remplace : {} · remplacé par : {}",
            f.remplace, f.remplace_par
        );
    }
    println!("  texte : {}", f.texte);
    println!(
        "  acteur : {}{}",
        f.acteur,
        if f.pour_le_compte_de.is_empty() {
            String::new()
        } else {
            format!(" (pour le compte de {})", f.pour_le_compte_de)
        }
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
    let (j, st) = etat_lecteur(&h);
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
                &[
                    "--preuve",
                    "--type",
                    "--valide",
                    "--source",
                    "--origines",
                    "--reserves",
                    "--tags",
                    "--remplace",
                    "--acteur",
                    "--pour",
                    "--espace",
                ],
            );
            if pos.len() < 2 {
                eprintln!("anima fait new : <sujet> <texte> attendus");
                std::process::exit(2);
            }
            let nf = NewFact {
                sujet: pos[0].clone(),
                texte: pos[1].clone(),
                preuve: flag(args, "--preuve")
                    .and_then(|s| Preuve::parse(&s))
                    .unwrap_or(Preuve::Etabli),
                r#type: flag(args, "--type")
                    .and_then(|s| TypeFait::parse(&s))
                    .unwrap_or(TypeFait::Fait),
                valide_du: flag(args, "--valide").unwrap_or_default(),
                source: flag(args, "--source").unwrap_or_default(),
                origines: flag(args, "--origines")
                    .map(|s| {
                        s.split(',')
                            .map(|x| x.trim().to_string())
                            .filter(|x| !x.is_empty())
                            .collect()
                    })
                    .unwrap_or_default(),
                reserves: flag(args, "--reserves")
                    .map(|s| {
                        s.split('|')
                            .map(|x| x.trim().to_string())
                            .filter(|x| !x.is_empty())
                            .collect()
                    })
                    .unwrap_or_default(),
                tags: flag(args, "--tags")
                    .map(|s| {
                        s.split(',')
                            .map(|x| x.trim().to_string())
                            .filter(|x| !x.is_empty())
                            .collect()
                    })
                    .unwrap_or_default(),
                vu: !has_flag(args, "--deduit"),
                remplace: flag(args, "--remplace").unwrap_or_default(),
                acteur: flag(args, "--acteur").unwrap_or_else(lecteur),
                pour_le_compte_de: flag(args, "--pour").unwrap_or_default(),
                espace: flag(args, "--espace").unwrap_or_default(),
            };
            match anima_core::arbitre::soumettre(&j, &nf) {
                Ok(anima_core::arbitre::Issue::Cree(id)) => println!(
                    "fait {id} créé{}",
                    if nf.remplace.is_empty() {
                        String::new()
                    } else {
                        format!(" (supplante {})", nf.remplace)
                    }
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
                .filter(|f| {
                    sujet.as_deref().map(|s| f.sujet == s).unwrap_or(true)
                        && (tous || f.statut == anima_core::facts::Statut::Vive)
                })
                .filter(|f| acteur.as_deref().map(|a| f.acteur == a).unwrap_or(true))
                .filter(|f| {
                    pour.as_deref()
                        .map(|a| f.pour_le_compte_de == a)
                        .unwrap_or(true)
                })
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
        Some("contrat") => {
            let pos = positionals(&args[1..], &[]);
            let id = match pos.first() {
                Some(x) if st.get(x).is_some() => x.clone(),
                _ => {
                    eprintln!("anima fait contrat : ref de fait existante attendue");
                    std::process::exit(2);
                }
            };
            let on = !has_flag(args, "--off");
            match j.add(
                "fait_contrat",
                "A-2",
                Some(&id),
                None,
                None,
                serde_json::json!({"contractuel": on}),
            ) {
                Ok(ev) => println!(
                    "{} {id} — contrat {}",
                    if on {
                        "contractuel"
                    } else {
                        "contrat levé pour"
                    },
                    ev.ref_
                ),
                Err(e) => {
                    eprintln!("anima fait contrat : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("ecarte") => {
            let id = args.get(1).cloned().unwrap_or_default();
            let motif = flag(args, "--motif").unwrap_or_default();
            match facts::ecarter(&j, &id, &motif, &lecteur()) {
                Ok(()) => println!("{id} écarté"),
                Err(e) => {
                    eprintln!("anima fait ecarte : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("conteste") => {
            let id = args.get(1).cloned().unwrap_or_default();
            let texte = flag(args, "--texte")
                .or_else(|| args.get(2).cloned())
                .unwrap_or_default();
            match facts::contester(&j, &id, &texte, &lecteur()) {
                Ok(()) => println!("{id} contesté"),
                Err(e) => {
                    eprintln!("anima fait conteste : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("retracte") => {
            let r = args.get(1).cloned().unwrap_or_default();
            let motif = flag(args, "--motif").unwrap_or_default();
            match facts::retracte(&j, &r, &motif, &lecteur()) {
                Ok(()) => println!("{r} rétracté"),
                Err(e) => {
                    eprintln!("anima fait retracte : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("promouvoir") => {
            let id = args.get(1).cloned().unwrap_or_default();
            match facts::promouvoir(&j, &id, &lecteur()) {
                Ok(()) => println!("{id} promu dans l'espace partagé"),
                Err(e) => {
                    eprintln!("anima fait promouvoir : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("dormir") => {
            let id = args.get(1).cloned().unwrap_or_default();
            match facts::dormir(&j, &id, &lecteur()) {
                Ok(()) => println!("{id} endormi"),
                Err(e) => {
                    eprintln!("anima fait dormir : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("reveiller") => {
            let id = args.get(1).cloned().unwrap_or_default();
            match facts::reveiller(&j, &id, &lecteur()) {
                Ok(()) => println!("{id} réveillé"),
                Err(e) => {
                    eprintln!("anima fait reveiller : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("preuve") => {
            let id = args.get(1).cloned().unwrap_or_default();
            let niv = flag(args, "--niveau")
                .or_else(|| args.get(2).cloned())
                .unwrap_or_default();
            let pr = Preuve::parse(&niv).unwrap_or_else(|| {
                eprintln!("anima fait preuve : niveau invalide « {niv} »");
                std::process::exit(2);
            });
            let r = flag(args, "--ref").unwrap_or_default();
            match facts::ajouter_preuve(&j, &id, pr, &r, &lecteur()) {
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
                println!(
                    "- {} [{}] {} — {}",
                    f.id,
                    f.preuve.libelle(),
                    f.sujet,
                    f.texte
                );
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
            let (j, st) = etat(&h);
            let liens = anima_core::liens::from_events(&j.read_all().unwrap_or_default());
            match index::rebuild(&h, &st, &liens) {
                Ok(n) => println!("index reconstruit — {n} fait(s), {} lien(s)", liens.len()),
                Err(e) => {
                    eprintln!("anima index rebuild : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("search") => {
            let q = args[1..].join(" ");
            match index::search(&h, &q, 10, &lecteur()) {
                Ok(rows) => {
                    for (id, sujet, preuve, texte) in rows {
                        println!(
                            "- {id} [{preuve}] {sujet} — {}",
                            texte.chars().take(140).collect::<String>()
                        );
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

/// Lecture arrière — le point de Janus : d'où vient un sujet, du plus ancien au plus récent.
fn janus_cmd(args: &[String]) {
    let h = home::anima_home();
    let (_, st) = etat_lecteur(&h);
    let filtre = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(|s| s.as_str());
    let js = anima_core::janus::par_sujet(&st, filtre);
    if args.iter().any(|a| a == "--json") {
        let v: Vec<_> = js
            .iter()
            .map(|j| {
                json!({
                    "sujet": j.sujet,
                    "pivot": j.pivot,
                    "trace": j.trace.iter().map(|(d, i, t)| json!({"date": d, "id": i, "texte": t})).collect::<Vec<_>>(),
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string(&v).unwrap_or_else(|_| "[]".into())
        );
        return;
    }
    for j in &js {
        println!("## {} — d'où ça vient ({} fait(s))", j.sujet, j.trace.len());
        for (d, i, t) in &j.trace {
            println!("- [{}] {} [{}]", d, t.replace('\n', " "), i);
        }
        if let Some((id, d)) = &j.pivot {
            println!("  ↳ pivot : [{}] {}", d, id);
        }
        println!();
    }
}

/// Le dossier de preuves d'un sujet : les faits vivants, du plus récent au plus ancien,
/// avec la chaîne ancien → nouveau (remplace) et les contestations.
fn jour_n_cli(date: &str) -> String {
    anima_core::wake::jour_n(date)
}

fn jours_cmd(args: &[String]) {
    let ds: Vec<&str> = args
        .iter()
        .filter(|a| !a.starts_with("--"))
        .map(|s| s.as_str())
        .collect();
    let today = anima_core::facts::today();
    match ds.len() {
        0 => println!("usage : anima jours <AAAA-MM-JJ> [AAAA-MM-JJ]"),
        1 => match anima_core::wake::ecart_jours(&today, ds[0]) {
            Some(n) => println!(
                "{} → {} : {} jours ({} = {})",
                ds[0],
                today,
                n,
                ds[0],
                anima_core::wake::jour_n(ds[0])
            ),
            None => println!("date invalide : {}", ds[0]),
        },
        _ => match anima_core::wake::ecart_jours(ds[1], ds[0]) {
            Some(n) => println!("{} → {} : {} jours", ds[0], ds[1], n),
            None => println!("date invalide"),
        },
    }
}

fn calendrier_cmd(args: &[String]) {
    use anima_core::calendrier::Calendrier;
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    let evs = j.read_all().unwrap_or_default();
    let cal = Calendrier::depuis(&evs);
    if let Some(m) = args.first() {
        let parts: Vec<&str> = m.split('-').collect();
        let a: i32 = parts.first().and_then(|x| x.parse().ok()).unwrap_or(0);
        let mo: u32 = parts.get(1).and_then(|x| x.parse().ok()).unwrap_or(0);
        if a == 0 || mo == 0 || mo > 12 {
            println!("usage : anima calendrier [AAAA-MM]");
            return;
        }
        let g = cal.grille_mois(a, mo);
        println!(
            "{} — {} jour(s), {} touché(s)",
            m,
            g.len(),
            g.iter().filter(|x| x.is_some()).count()
        );
        let mut ligne = String::new();
        for (i, d) in g.iter().enumerate() {
            let marque = if d.is_some() { "■" } else { "·" };
            ligne.push_str(&format!("{:>2}{} ", i + 1, marque));
            if (i + 1) % 7 == 0 {
                println!("{}", ligne);
                ligne.clear();
            }
        }
        if !ligne.trim().is_empty() {
            println!("{}", ligne);
        }
        return;
    }
    println!("{}", cal.resume());
    for (_, jour) in cal.jours.iter().rev().take(30) {
        println!("- {} : {}", jour.date, jour.resume());
    }
}

fn temps_cmd(args: &[String]) {
    use anima_core::temps::{comprendre, date_iso, Quand};
    let mut today = anima_core::facts::today();
    let mut mots: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--le" && i + 1 < args.len() {
            today = args[i + 1].clone();
            i += 2;
        } else {
            mots.push(args[i].as_str());
            i += 1;
        }
    }
    let q = mots.join(" ");
    if q.trim().is_empty() {
        println!("usage : anima temps \"<expression>\" [--le AAAA-MM-JJ]");
        return;
    }
    match comprendre(&q, &today) {
        Some(Quand::Fenetre { du, au }) => {
            let d1 = date_iso(du).unwrap_or_else(|| "?".into());
            let d2 = date_iso(au).unwrap_or_else(|| "?".into());
            if du == au {
                println!("« {q} » (aujourd'hui {today}) → {d1} ({})", anima_core::wake::jour_n(&d1));
            } else {
                println!("« {q} » (aujourd'hui {today}) → du {d1} au {d2} — {} jour(s)", au - du + 1);
            }
        }
        Some(Quand::Decalage { delta, base }) => println!(
            "« {q} » → {} de « {base} » (décalage {delta:+}) : la date de « {base} » sera résolue par le lecteur",
            if delta < 0 { "la veille" } else { "le lendemain" }
        ),
        Some(Quand::Ensembles { jours }) => {
            const NOMS: [&str; 7] = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"];
            let n: Vec<&str> = jours.iter().map(|&n| NOMS[n as usize]).collect();
            println!("« {q} » → ensemble : {}", n.join(", "));
        }
        Some(Quand::Derniere) => println!("« {q} » → la dernière fois"),
        Some(Quand::Premiere) => println!("« {q} » → la première fois"),
        None => println!("« {q} » → aucune expression de date reconnue"),
    }
}

fn dossier_cmd(args: &[String]) {
    use anima_core::facts::Statut;
    let h = home::anima_home();
    let (_, st) = etat_lecteur(&h);
    let filtre = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(|s| s.as_str());
    let out_json = args.iter().any(|a| a == "--json");
    let mut sujets: Vec<String> = st
        .facts
        .iter()
        .filter(|f| f.statut == Statut::Vive)
        .map(|f| f.sujet.clone())
        .collect();
    sujets.sort();
    sujets.dedup();
    let mut bloc = Vec::new();
    for s in sujets
        .iter()
        .filter(|s| filtre.map(|f| f == s.as_str()).unwrap_or(true))
    {
        let mut fs: Vec<_> = st
            .facts
            .iter()
            .filter(|f| &f.sujet == s && f.statut == Statut::Vive)
            .collect();
        fs.sort_by(|a, b| {
            (b.valide_du.as_str(), b.id.as_str()).cmp(&(a.valide_du.as_str(), a.id.as_str()))
        });
        bloc.push((s.clone(), fs));
    }
    if out_json {
        let v: Vec<_> = bloc
            .iter()
            .map(|(s, fs)| {
                json!({
                    "sujet": s,
                    "faits": fs.iter().map(|f| {
                        let old = st.facts.iter().find(|x| x.id == f.remplace);
                        json!({
                            "id": f.id, "date": f.valide_du, "texte": f.texte, "type": f.r#type.as_str(),
                            "remplace": if f.remplace.is_empty() { None } else { Some(f.remplace.clone()) },
                            "ancien": old.map(|o| json!({"id": o.id, "date": o.valide_du, "texte": o.texte})),
                            "contestations": f.contestations.len(),
                        })
                    }).collect::<Vec<_>>(),
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string(&v).unwrap_or_else(|_| "[]".into())
        );
        return;
    }
    print!("{}", dossier_texte(&st, filtre));
}

fn wake_cmd(args: &[String]) {
    let h = home::anima_home();
    let (_, st) = etat(&h);
    let palier = flag(args, "--palier")
        .and_then(|s| match s.trim().to_uppercase().as_str() {
            "S" => Some(anima_core::wake::Palier::S),
            "M" => Some(anima_core::wake::Palier::M),
            "L" => Some(anima_core::wake::Palier::L),
            _ => None,
        })
        .unwrap_or(anima_core::wake::Palier::S);
    let budget = flag(args, "--budget")
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| anima_core::wake::budget_de(palier));
    let identite_path = h.join("identity.md");
    let identite = std::fs::read_to_string(&identite_path).ok();
    let today = flag(args, "--today").unwrap_or_else(anima_core::facts::today);
    let vault = flag(args, "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok());
    let sujets = vault
        .map(|v| anima_core::sujets::charger_sujets(&std::path::Path::new(&v).join("2-Chantiers")))
        .unwrap_or_default();
    let w = anima_core::wake::build_sujets(
        &pour_lecteur(&h, &st),
        &sujets,
        &today,
        budget,
        identite.as_deref(),
    );
    println!("{}", w.text);
    eprintln!(
        "— {} tokens (budget {}), {} fait(s) référencé(s)",
        w.tokens,
        budget,
        w.refs.len()
    );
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
    let w = anima_core::wake::build_sujets(
        &pour_lecteur(&h, &st),
        &sujets,
        &today,
        700,
        identite.as_deref(),
    );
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
    println!(
        "{}",
        serde_json::to_string(&out).unwrap_or_else(|_| "{}".to_string())
    );
}

fn acteurs_cmd(args: &[String]) {
    let h = home::anima_home();
    let _ = home::ensure_home(&h);
    match args.first().map(String::as_str) {
        Some("init") => match anima_core::acteurs::init(&h) {
            Ok(r) => println!(
                "registre écrit — {} acteur(s) → {}",
                r.acteurs.len(),
                anima_core::acteurs::chemin(&h).display()
            ),
            Err(e) => {
                eprintln!("anima acteurs init : {e}");
                std::process::exit(1);
            }
        },
        Some("espaces") => {
            let r = args.get(1).cloned().unwrap_or_default();
            let liste: Vec<String> = args
                .get(2)
                .map(|s| {
                    s.split(',')
                        .map(|x| x.trim().to_string())
                        .filter(|x| !x.is_empty() && x != "—" && x != "-")
                        .collect()
                })
                .unwrap_or_default();
            match anima_core::acteurs::regler_espaces(&h, &r, &liste) {
                Ok(a) => println!(
                    "{} espaces : {}",
                    a.ref_,
                    if a.espaces.is_empty() {
                        "— (règle historique)".to_string()
                    } else {
                        a.espaces.join(", ")
                    }
                ),
                Err(e) => {
                    eprintln!("anima acteurs espaces : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("modele") => {
            let r = args.get(1).cloned().unwrap_or_default();
            let m = args.get(2).cloned().unwrap_or_default();
            let d = flag(args, "--date").unwrap_or_else(anima_core::facts::today);
            match anima_core::acteurs::changer_modele(&h, &r, &m, &d) {
                Ok(a) => println!(
                    "{} : modèle {} depuis le {}",
                    a.ref_, a.modele, a.modele_depuis
                ),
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
                    if a.autorite.is_empty() {
                        "—".to_string()
                    } else {
                        a.autorite.join(", ")
                    },
                    if a.modele.is_empty() {
                        String::new()
                    } else {
                        format!(" — modèle: {} ({})", a.modele, a.modele_depuis)
                    }
                );
                if !a.espaces.is_empty() {
                    println!("     espaces : {}", a.espaces.join(", "));
                }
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

fn faits_cmd(args: &[String]) {
    let h = home::anima_home();
    let (_, st) = etat_lecteur(&h);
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
    println!(
        "{}",
        serde_json::to_string(&rows).unwrap_or_else(|_| "[]".to_string())
    );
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
                let body = anima_core::sujets::lire_note(std::path::Path::new(&s.fichier))
                    .map(|n| n.body)
                    .unwrap_or_default();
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
        println!(
            "{}",
            serde_json::to_string(&arr).unwrap_or_else(|_| "[]".to_string())
        );
        return;
    }
    for s in &sujets {
        println!(
            "{} · {} · {} — cible : {} · prochain pas : {}",
            s.topic, s.title, s.status, s.cible, s.prochain_pas
        );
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
        println!(
            "{} · {} · {} · sujets : {}",
            s.id,
            s.date,
            s.status,
            s.sujets.join(", ")
        );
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
    let query = args
        .get(1)
        .filter(|s| !s.starts_with("--"))
        .cloned()
        .unwrap_or_default();
    let h = home::anima_home();
    let (_, st) = etat_lecteur(&h);
    let vault = flag(&args[1..], "--vault")
        .or_else(|| std::env::var("ANIMA_VAULT").ok())
        .unwrap_or_else(|| {
            eprintln!("anima mini : --vault (ou ANIMA_VAULT) attendu");
            std::process::exit(2);
        });
    let sujets =
        anima_core::sujets::charger_sujets(&std::path::Path::new(&vault).join("2-Chantiers"));
    let budget: usize = flag(&args[1..], "--budget")
        .and_then(|b| b.parse().ok())
        .unwrap_or(160);
    match anima_core::mini::mini_paquet(&sujets, &st, &topic, &query, budget) {
        Some(p) => println!("{p}"),
        None => {
            eprintln!("anima mini : sujet inconnu « {topic} »");
            std::process::exit(1);
        }
    }
}

fn rappel_cmd(args: &[String]) {
    let vault = flag(args, "--vault")
        .or_else(|| std::env::var("ANIMA_VAULT").ok())
        .unwrap_or_else(|| {
            eprintln!("anima rappel : --vault (ou ANIMA_VAULT) attendu");
            std::process::exit(2);
        });
    let today = flag(args, "--today").unwrap_or_else(anima_core::facts::today);
    let sujets =
        anima_core::sujets::charger_sujets(&std::path::Path::new(&vault).join("2-Chantiers"));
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
    let db = anima_core::source::trouver_state_db(&flag(args, "--db").unwrap_or_default())
        .unwrap_or_else(|| {
            eprintln!("anima source : state.db introuvable (--db ou HERMES_STATE_DB)");
            std::process::exit(1);
        });
    let vault = flag(args, "--vault")
        .or_else(|| std::env::var("ANIMA_VAULT").ok())
        .unwrap_or_default();
    let dir = std::path::Path::new(&vault).join("2-Chantiers");
    match anima_core::source::cmd_source(
        &db,
        &dir,
        &rref,
        &flag(args, "--needle").unwrap_or_default(),
    ) {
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
            eprintln!(
                "anima verifier \"<question>\" [--sujet X] [--vault <vault>] [--date AAAA-MM-JJ]"
            );
            std::process::exit(2);
        }
    };
    let vault = flag(&args[1..], "--vault")
        .or_else(|| std::env::var("ANIMA_VAULT").ok())
        .unwrap_or_else(|| {
            eprintln!("anima verifier : --vault (ou ANIMA_VAULT) attendu");
            std::process::exit(2);
        });
    let dir = std::path::Path::new(&vault).join("2-Chantiers");
    let date = flag(&args[1..], "--date").unwrap_or_else(anima_core::facts::today);
    match anima_core::source::verifier(
        &dir,
        &question,
        &flag(&args[1..], "--sujet").unwrap_or_default(),
        &date,
    ) {
        Ok(s) => println!("{s}"),
        Err(e) => {
            eprintln!("anima verifier : {e}");
            std::process::exit(1);
        }
    }
}

fn chaleur_cmd(quoi: &str, args: &[String]) {
    let vault = flag(args, "--vault")
        .or_else(|| std::env::var("ANIMA_VAULT").ok())
        .unwrap_or_else(|| {
            eprintln!("anima {quoi} : --vault (ou ANIMA_VAULT) attendu");
            std::process::exit(2);
        });
    let today = flag(args, "--today").unwrap_or_else(anima_core::facts::today);
    let sujets =
        anima_core::sujets::charger_sujets(&std::path::Path::new(&vault).join("2-Chantiers"));
    match quoi {
        "hot" => {
            let mut v: Vec<(f64, &anima_core::sujets::Sujet)> = sujets
                .iter()
                .map(|s| (anima_core::chaleur::chaleur_sujet(s, &today), s))
                .collect();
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
                let g: Vec<&anima_core::sujets::Sujet> = sujets
                    .iter()
                    .filter(|s| anima_core::chaleur::tier_of(&s.last_touch, &today) == tier)
                    .collect();
                if g.is_empty() {
                    continue;
                }
                println!(
                    "{} {}",
                    anima_core::chaleur::tier_icone(tier),
                    tier.to_uppercase()
                );
                for s in g {
                    let age =
                        anima_core::chaleur::age_days(&s.last_touch, &today).unwrap_or(0) as f64;
                    println!("  {} ({})", s.title, anima_core::chaleur::age_label(age));
                }
            }
        }
        "echeances" => {
            let horizon: i64 = flag(args, "--horizon")
                .and_then(|h| h.parse().ok())
                .unwrap_or(7);
            for (slug, title, ech, days) in
                anima_core::chaleur::echeances_dues(&sujets, &today, horizon)
            {
                let etat = if days < 0 {
                    format!("dépassée depuis {} j", -days)
                } else {
                    format!("dans {} j", days)
                };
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
    let vault = flag(&args[3..], "--vault")
        .or_else(|| std::env::var("ANIMA_VAULT").ok())
        .unwrap_or_else(|| {
            eprintln!("anima sujet : --vault (ou ANIMA_VAULT) attendu");
            std::process::exit(2);
        });
    let dir = std::path::Path::new(&vault).join("2-Chantiers");
    let date = flag(&args[3..], "--date").unwrap_or_else(anima_core::facts::today);
    let r = match sous.as_str() {
        "touch" => anima_core::sujets::touch(
            &dir,
            &topic,
            &texte,
            &flag(&args[3..], "--ref").unwrap_or_default(),
            has_flag(&args[3..], "--deduit"),
            &date,
        ),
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
    let (_, st) = etat_lecteur(&h);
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
    let budget: usize = flag(args, "--budget")
        .and_then(|b| b.parse().ok())
        .unwrap_or(1400);
    let identite = std::fs::read_to_string(h.join("identity.md")).ok();
    let today = flag(args, "--today").unwrap_or_else(anima_core::facts::today);
    let vault = flag(args, "--vault").or_else(|| std::env::var("ANIMA_VAULT").ok());
    let sujets = vault
        .map(|v| anima_core::sujets::charger_sujets(&std::path::Path::new(&v).join("2-Chantiers")))
        .unwrap_or_default();
    let w = anima_core::wake::build_sujets(
        &pour_lecteur(&h, &st),
        &sujets,
        &today,
        budget,
        identite.as_deref(),
    );
    println!("{}", w.text);
    eprintln!(
        "— {} tokens (budget {budget}), {} fait(s) référencé(s)",
        w.tokens,
        w.refs.len()
    );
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
    let (_, st) = etat_lecteur(&h);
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
    match index::search(&h, &q, 10, &lecteur()) {
        Ok(rows) => {
            for (id, sujet, preuve, texte) in rows {
                println!(
                    "- {id} [{preuve}] {sujet} — {}",
                    texte.chars().take(140).collect::<String>()
                );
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
    let (_, st) = etat_lecteur(&h);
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
    let (_, st) = etat_lecteur(&h);
    let format = flag(args, "--format").unwrap_or_else(|| "md".to_string());
    let contenu = match format.as_str() {
        "journal" => {
            let j = Journal::in_home(&h);
            let evs = j.read_all().unwrap_or_default();
            let head = evs.last().map(|e| e.hash.clone()).unwrap_or_default();
            serde_json::to_string_pretty(&serde_json::json!({
                "format": "anima-journal",
                "version": 1,
                "exported_at": anima_core::journal::maintenant(),
                "count": evs.len(),
                "head": head,
                "events": evs,
            }))
            .unwrap_or_default()
        }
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
            println!(
                "export → {path} ({} faits, format {format})",
                st.facts.len()
            );
        }
        None => print!("{contenu}"),
    }
}

/// `anima import journal <fichier.json>` — relit un export `anima-journal` (v1) dans un
/// ANIMA_HOME vide : vérifie la chaîne (seq, prev, hash, refs uniques) avant d'écrire.
fn import_journal_cmd(args: &[String]) {
    let chemin = match args.iter().find(|a| !a.starts_with("--")) {
        Some(p) => p.clone(),
        None => {
            eprintln!("anima import journal : fichier d'export attendu (anima export --format journal --out <fichier>)");
            std::process::exit(2);
        }
    };
    let txt = match std::fs::read_to_string(&chemin) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("anima import journal : {e}");
            std::process::exit(1);
        }
    };
    let v: serde_json::Value = match serde_json::from_str(&txt) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("anima import journal : JSON invalide — {e}");
            std::process::exit(1);
        }
    };
    if let Some(f) = v.get("format").and_then(|x| x.as_str()) {
        if f != "anima-journal" {
            eprintln!("anima import journal : format « {f} » inconnu (attendu anima-journal)");
            std::process::exit(1);
        }
    }
    let version = v.get("version").and_then(|x| x.as_u64()).unwrap_or(1);
    if version != 1 {
        eprintln!(
            "anima import journal : version {version} non prise en charge (cette version lit la 1)"
        );
        std::process::exit(1);
    }
    let evs: Vec<anima_core::journal::Event> = match v.get("events") {
        Some(e) => serde_json::from_value(e.clone()).unwrap_or_default(),
        None => match serde_json::from_value(v.clone()) {
            Ok(e) => e,
            Err(_) => txt
                .lines()
                .filter(|l| !l.trim().is_empty())
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect(),
        },
    };
    if evs.is_empty() {
        eprintln!("anima import journal : aucun événement lisible dans {chemin}");
        std::process::exit(1);
    }
    if let Err(e) = anima_core::journal::verifier_evenements(&evs) {
        eprintln!("anima import journal : chaîne invalide — {e}");
        std::process::exit(1);
    }
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    let existants = j.read_all().unwrap_or_default();
    if !existants.is_empty() {
        eprintln!(
            "anima import journal : le journal de {} n'est pas vide ({} événement(s)) — importer dans un ANIMA_HOME vide",
            h.display(),
            existants.len()
        );
        std::process::exit(1);
    }
    if let Some(p) = j.path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let mut contenu = String::new();
    for e in &evs {
        contenu.push_str(&serde_json::to_string(e).unwrap_or_default());
        contenu.push('\n');
    }
    if let Err(e) = std::fs::write(&j.path, contenu) {
        eprintln!("anima import journal : {e}");
        std::process::exit(1);
    }
    match j.verify() {
        Ok(n) => {
            println!("journal importé — {n} événement(s), chaîne vérifiée (version {version})")
        }
        Err(e) => {
            eprintln!("anima import journal : vérification après écriture ÉCHEC — {e}");
            std::process::exit(1);
        }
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
    let (_, st) = etat_lecteur(&h);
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

/// The proofs dossier as plain text (shared by `anima dossier` and the MCP server).
fn dossier_texte(st: &Facts, filtre: Option<&str>) -> String {
    use anima_core::facts::Statut;
    let today = anima_core::facts::today();
    let mut sujets: Vec<String> = st
        .facts
        .iter()
        .filter(|f| f.statut == Statut::Vive)
        .map(|f| f.sujet.clone())
        .collect();
    sujets.sort();
    sujets.dedup();
    let mut out = String::new();
    for s in sujets
        .iter()
        .filter(|s| filtre.map(|f| f == s.as_str()).unwrap_or(true))
    {
        let mut fs: Vec<_> = st
            .facts
            .iter()
            .filter(|f| &f.sujet == s && f.statut == Statut::Vive)
            .collect();
        fs.sort_by(|a, b| {
            (b.valide_du.as_str(), b.id.as_str()).cmp(&(a.valide_du.as_str(), a.id.as_str()))
        });
        out.push_str(&format!("## {} — {} fait(s) vivant(s)\n", s, fs.len()));
        for f in fs {
            let ty = if f.r#type.as_str() == "fait" {
                String::new()
            } else {
                format!(" ({})", f.r#type.as_str())
            };
            out.push_str(&format!(
                "- [{}, {} {}]{} {} [{}]\n",
                f.valide_du,
                anima_core::wake::jour_j(&today, &f.valide_du),
                jour_n_cli(&f.valide_du),
                ty,
                f.texte.replace('\n', " "),
                f.id
            ));
            if !f.remplace.is_empty() {
                match st.facts.iter().find(|x| x.id == f.remplace) {
                    Some(o) => out.push_str(&format!(
                        "   ⟵ remplace [{} {}] {} [{}]\n",
                        o.valide_du,
                        jour_n_cli(&o.valide_du),
                        o.texte.replace('\n', " "),
                        o.id
                    )),
                    None => out.push_str(&format!("   ⟵ remplace [{}]\n", f.remplace)),
                }
            }
            if !f.contestations.is_empty() {
                out.push_str(&format!(
                    "   ⚠ contesté ({} contestation(s))\n",
                    f.contestations.len()
                ));
            }
        }
        out.push('\n');
    }
    out
}

/// `anima lien <source> <relation> <cible>` — a typed link between two living facts.
/// `anima lien liste [--id F-…]` — the links.
fn lien_cmd(args: &[String]) {
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    match args.first().map(String::as_str) {
        Some("liste") | Some("list") => {
            let evs = j.read_all().unwrap_or_default();
            let reg = anima_core::acteurs::charger(&h);
            let liens = anima_core::liens::from_events_pour(&evs, &reg, &lecteur());
            let id = flag(args, "--id");
            let mut n = 0;
            for l in liens.iter().filter(|l| {
                id.as_deref()
                    .map(|x| l.source == x || l.cible == x)
                    .unwrap_or(true)
            }) {
                println!(
                    "{} —{}→ {} ({}) [{}]",
                    l.source, l.relation, l.cible, l.le, l.ref_
                );
                n += 1;
            }
            if n == 0 {
                println!("(aucun lien)");
            }
        }
        _ if args.len() >= 3 => {
            let (source, relation, cible) = (&args[0], &args[1], &args[2]);
            match anima_core::liens::creer(&j, source, relation, cible, &lecteur()) {
                Ok(r) => println!("lien {r} créé : {source} —{relation}→ {cible}"),
                Err(e) => {
                    eprintln!("anima lien : {e}");
                    std::process::exit(1);
                }
            }
        }
        _ => {
            eprintln!(
                "usage : anima lien <source> <relation> <cible> | anima lien liste [--id F-…]"
            );
            eprintln!("relations : {}", anima_core::liens::RELATIONS.join(", "));
            std::process::exit(2);
        }
    }
}

/// `anima preferences` — les phrases de préférence extraites des tours de l'utilisateur.
fn preferences_cmd() {
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    let evs = j.read_all().unwrap_or_default();
    let ps = anima_core::preferences::from_events_pour(
        &evs,
        &anima_core::acteurs::charger(&h),
        &lecteur(),
    );
    if ps.is_empty() {
        println!("(aucune préférence)");
        return;
    }
    for p in &ps {
        println!("- [{}] ({} · {}) {}", p.date, p.nature, p.marque, p.texte);
    }
    println!("{} préférence(s)", ps.len());
}

/// `anima entites [--sujet S]` — the entity index (derived from the living facts).
/// `anima entite <name>` — the facts that mention it.
/// `anima entite alias <alias> <canonical>` — declare that two names are one.
fn entites_cmd(args: &[String]) {
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    let evs = j.read_all().unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("alias") if args.len() >= 3 => {
            match anima_core::entites::creer_alias(&j, &args[1], &args[2], &lecteur()) {
                Ok(()) => println!("alias « {} » → « {} » enregistré", args[1], args[2]),
                Err(e) => {
                    eprintln!("anima entite alias : {e}");
                    std::process::exit(1);
                }
            }
        }
        Some(q) if !q.starts_with("--") => {
            let k = anima_core::entites::cle(q);
            let es = anima_core::entites::from_events_pour(
                &evs,
                &anima_core::acteurs::charger(&h),
                &lecteur(),
            );
            match es.iter().find(|e| e.cle == k) {
                None => println!("(aucune entité « {q} »)"),
                Some(e) => {
                    println!(
                        "{} — {} fait(s) · sujets : {}",
                        e.nom(),
                        e.faits.len(),
                        e.sujets.join(", ")
                    );
                    for f in &e.faits {
                        println!("  {f}");
                    }
                }
            }
        }
        _ => {
            let sujet = flag(args, "--sujet");
            let es = anima_core::entites::from_events_pour(
                &evs,
                &anima_core::acteurs::charger(&h),
                &lecteur(),
            );
            let mut n = 0;
            for e in es.iter().filter(|e| {
                sujet
                    .as_deref()
                    .map(|s| e.sujets.iter().any(|x| x == s))
                    .unwrap_or(true)
            }) {
                println!(
                    "{} — {} fait(s) · {}",
                    e.nom(),
                    e.faits.len(),
                    e.sujets.join(", ")
                );
                n += 1;
            }
            if n == 0 {
                println!("(aucune entité)");
            }
        }
    }
}

fn search_texte(h: &std::path::Path, q: &str, k: usize) -> Result<String, String> {
    match index::search(h, q, k, &lecteur()) {
        Ok(rows) => {
            let mut out = String::new();
            for (id, sujet, preuve, texte) in rows {
                out.push_str(&format!(
                    "- {id} [{preuve}] {sujet} — {}\n",
                    texte.chars().take(160).collect::<String>()
                ));
            }
            if out.is_empty() {
                out.push_str("(aucun résultat)\n");
            }
            Ok(out)
        }
        Err(e) => Err(e.to_string()),
    }
}

fn wake_texte(
    h: &std::path::Path,
    vault: Option<&str>,
    budget: Option<usize>,
    today: Option<&str>,
) -> String {
    let (_, st) = etat(h);
    let today = today
        .map(|s| s.to_string())
        .unwrap_or_else(anima_core::facts::today);
    let sujets = vault
        .map(|v| anima_core::sujets::charger_sujets(&std::path::Path::new(v).join("2-Chantiers")))
        .unwrap_or_default();
    let identite = std::fs::read_to_string(h.join("identity.md")).ok();
    let b = budget.unwrap_or_else(|| anima_core::wake::budget_de(anima_core::wake::Palier::S));
    anima_core::wake::build_sujets(
        &pour_lecteur(h, &st),
        &sujets,
        &today,
        b,
        identite.as_deref(),
    )
    .text
}

/// The reader of a read command: `ANIMA_ACTEUR`, A-2 (the agent) by default.
fn lecteur() -> String {
    std::env::var("ANIMA_ACTEUR").unwrap_or_else(|_| "A-2".to_string())
}

/// Restricts the fact state to what the reader may see: its private space + the shared one.
fn pour_lecteur(h: &std::path::Path, st: &anima_core::facts::Facts) -> anima_core::facts::Facts {
    st.pour(&anima_core::acteurs::charger(h), &lecteur())
}

/// L'état du journal tel que le lecteur courant (`ANIMA_ACTEUR`, sinon A-2) a le droit de
/// le voir : faits partagés + son espace privé (un humain voit tout). Toute commande de
/// LECTURE passe par ici ; seules les écritures, l'index et les audits prennent `etat()` brut.
fn etat_lecteur(h: &std::path::Path) -> (Journal, Facts) {
    let (j, st) = etat(h);
    let st = pour_lecteur(h, &st);
    (j, st)
}

/// « Pourquoi ANIMA croit ça ? » — the proof record of a fact (or any ref, or a question).
fn why_texte(h: &std::path::Path, target: &str) -> Result<String, String> {
    let (_, st) = etat_lecteur(h);
    let j = Journal::in_home(h);
    let evs = j.read_all().map_err(|e| e.to_string())?;
    let mut id = target.trim().to_string();
    if !anima_core::refs::is_valid_ref(&id) {
        let hit = match index::search(h, &id, 1, &lecteur()) {
            Ok(rows) => rows.first().map(|r| r.0.clone()),
            Err(_) => None,
        };
        id = match hit {
            Some(x) => x,
            None => {
                let low = id.to_lowercase();
                match st.facts.iter().find(|f| {
                    f.texte.to_lowercase().contains(&low) || f.sujet.to_lowercase().contains(&low)
                }) {
                    Some(f) => f.id.clone(),
                    None => return Err(format!("aucun fait ne correspond à « {target} »")),
                }
            }
        };
    }
    let f = match st.facts.iter().find(|f| f.id == id) {
        Some(f) => f,
        None => {
            // Un fait hors de la vue du lecteur ne doit pas fuiter par la fiche d'événement.
            let brut = anima_core::facts::Facts::from_events(&evs);
            if brut.facts.iter().any(|x| x.id == id) {
                return Err(format!("référence inconnue : {id}"));
            }
            return match fiche(&evs, &id) {
                Some(t) => Ok(t),
                None => Err(format!("référence inconnue : {id}")),
            };
        }
    };
    let mut out = String::new();
    out.push_str(&format!("{} — « {} »\n", f.id, f.texte.replace('\n', " ")));
    out.push_str(&format!(
        "sujet : {} · type : {} · statut : {} · preuve : {}\n",
        f.sujet,
        f.r#type.as_str(),
        f.statut.as_str(),
        f.preuve.libelle()
    ));
    out.push_str(&format!(
        "valide du {} [{}] · valide jusqu'au {}\n",
        f.valide_du,
        jour_n_cli(&f.valide_du),
        if f.valide_jusqu_a.is_empty() {
            "—"
        } else {
            f.valide_jusqu_a.as_str()
        }
    ));
    out.push_str(&format!(
        "acteur : {} · source : {}\n",
        if f.acteur.is_empty() {
            "—"
        } else {
            f.acteur.as_str()
        },
        if f.source.is_empty() {
            "—"
        } else {
            f.source.as_str()
        }
    ));
    if let Some(sid) = f.source.strip_prefix("s:") {
        if let Some(ph) = anima_core::conversations::phrase_source(&evs, sid, &f.texte) {
            out.push_str(&format!("phrase source : {ph}\n"));
        }
    }
    if !f.origines.is_empty() {
        out.push_str(&format!("origines : {}\n", f.origines.join(", ")));
    }
    if !f.tags.is_empty() {
        out.push_str(&format!("tags : {}\n", f.tags.join(", ")));
    }
    // chain: what this fact replaced, oldest first
    let mut chain: Vec<&anima_core::facts::Fact> = Vec::new();
    let mut cur = f;
    for _ in 0..30 {
        if cur.remplace.is_empty() {
            break;
        }
        match st.facts.iter().find(|x| x.id == cur.remplace) {
            Some(o) => {
                chain.push(o);
                cur = o;
            }
            None => break,
        }
    }
    if !chain.is_empty() {
        out.push_str("chaîne (ancien → nouveau) :\n");
        for o in chain.iter().rev() {
            out.push_str(&format!(
                "  {} [{} {}] « {} »\n",
                o.id,
                o.valide_du,
                jour_n_cli(&o.valide_du),
                o.texte.replace('\n', " ")
            ));
        }
        out.push_str(&format!(
            "  {} [{} {}] « {} »  ← courant\n",
            f.id,
            f.valide_du,
            jour_n_cli(&f.valide_du),
            f.texte.replace('\n', " ")
        ));
    }
    if !f.remplace_par.is_empty() {
        out.push_str(&format!("supplanté par : {}\n", f.remplace_par));
    }
    if !f.contestations.is_empty() {
        out.push_str(&format!("contestations ({}) :\n", f.contestations.len()));
        for c in &f.contestations {
            out.push_str(&format!("  - {} {} : {}\n", c.date, c.par, c.texte));
        }
    }
    let linked: Vec<_> = evs
        .iter()
        .filter(|e| e.ref_ == f.id || e.objet.as_deref() == Some(f.id.as_str()))
        .collect();
    out.push_str(&format!("journal : {} événement(s) lié(s)\n", linked.len()));
    for e in linked.iter().take(12) {
        out.push_str(&format!(
            "  - {} {} {} [{}]\n",
            e.ref_, e.kind, e.ts, e.acteur
        ));
    }
    Ok(out)
}

fn why_cmd(args: &[String]) {
    let target = match args.iter().find(|a| !a.starts_with("--")) {
        Some(t) => t.clone(),
        None => {
            eprintln!("anima why : référence ou question attendue");
            std::process::exit(2);
        }
    };
    let h = home::anima_home();
    match why_texte(&h, &target) {
        Ok(t) => print!("{t}"),
        Err(e) => {
            eprintln!("anima why : {e}");
            std::process::exit(1);
        }
    }
}

fn mcp_tool_defs(allow_write: bool) -> Value {
    let mut tools = vec![
        json!({"name": "anima_wake", "description": "The ANIMA wake packet: the living memory by topic (goal, next step, facts, deadlines). Read it at the start of a session.", "inputSchema": {"type": "object", "properties": {"budget": {"type": "number", "description": "Token budget (default 450)"}}}}),
        json!({"name": "anima_dossier", "description": "The proof dossier of living facts per topic: dates, chain old -> new, contests.", "inputSchema": {"type": "object", "properties": {"sujet": {"type": "string", "description": "Only this topic (optional)"}}}}),
        json!({"name": "anima_search", "description": "Lexical (BM25) search over the facts.", "inputSchema": {"type": "object", "properties": {"query": {"type": "string"}, "limit": {"type": "number"}}, "required": ["query"]}}),
        json!({"name": "anima_why", "description": "Why ANIMA believes this: quote, date, source, proof level, supersession chain, journal events. Takes a ref (F-...) or a question.", "inputSchema": {"type": "object", "properties": {"ref": {"type": "string"}}, "required": ["ref"]}}),
        json!({"name": "anima_contexte", "description": "The dated reading context for a question: the relevant facts and occurrences sorted from oldest to newest, with day ages and ordinals, a TOTAL line, then the two-pass reading protocol.", "inputSchema": {"type": "object", "properties": {"question": {"type": "string"}, "k": {"type": "number"}}, "required": ["question"]}}),
        json!({"name": "anima_ingestion", "description": "The ingestion instruction: how to turn a dated session into occurrences (JSON lines), to write with anima_occurrence.", "inputSchema": {"type": "object", "properties": {}}}),
    ];
    if allow_write {
        tools.push(json!({"name": "anima_occurrence", "description": "Record one dated occurrence in the registry (write): date (YYYY-MM-DD), topic, what happened, status fait|plan, exact quote, source. Optional espace: '' or partage = shared, perso:<actor> = private.", "inputSchema": {"type": "object", "properties": {"date": {"type": "string"}, "sujet": {"type": "string"}, "quoi": {"type": "string"}, "statut": {"type": "string"}, "citation": {"type": "string"}, "source": {"type": "string"}, "espace": {"type": "string"}}, "required": ["date", "sujet", "quoi"]}}));
        tools.push(json!({"name": "anima_fact", "description": "Add a fact to the journal (write). Refused if the same claim already exists.", "inputSchema": {"type": "object", "properties": {"sujet": {"type": "string"}, "texte": {"type": "string"}, "preuve": {"type": "string", "enum": ["etabli", "demontre", "rapporte", "conteste"]}, "type": {"type": "string"}, "remplace": {"type": "string"}, "source": {"type": "string"}, "espace": {"type": "string"}}, "required": ["sujet", "texte"]}}));
    }
    json!(tools)
}

fn mcp_call(
    h: &std::path::Path,
    vault: Option<&str>,
    allow_write: bool,
    name: &str,
    a: &Value,
) -> (String, bool) {
    let s = |k: &str| a.get(k).and_then(|v| v.as_str()).map(|x| x.to_string());
    match name {
        "anima_wake" => {
            let budget = a.get("budget").and_then(|v| v.as_u64()).map(|x| x as usize);
            (wake_texte(h, vault, budget, s("today").as_deref()), false)
        }
        "anima_dossier" => {
            let (_, st) = etat_lecteur(h);
            let f = s("sujet");
            let t = dossier_texte(&st, f.as_deref());
            (
                if t.trim().is_empty() {
                    "(aucun fait vivant)".to_string()
                } else {
                    t
                },
                false,
            )
        }
        "anima_search" => {
            let q = s("query").unwrap_or_default();
            let k = a.get("limit").and_then(|v| v.as_u64()).unwrap_or(10) as usize;
            match search_texte(h, &q, k) {
                Ok(t) => (t, false),
                Err(e) => (format!("error: {e}"), true),
            }
        }
        "anima_why" => {
            let r = s("ref").unwrap_or_default();
            match why_texte(h, &r) {
                Ok(t) => (t, false),
                Err(e) => (format!("error: {e}"), true),
            }
        }
        "anima_contexte" => {
            let q = s("question").unwrap_or_default();
            if q.trim().is_empty() {
                return ("question is required".to_string(), true);
            }
            let j = Journal::in_home(h);
            let evs = j.read_all().unwrap_or_default();
            if a.get("large").and_then(|v| v.as_bool()).unwrap_or(false) {
                let ks = a.get("sessions").and_then(|v| v.as_u64()).unwrap_or(12) as usize;
                let kl = a.get("k").and_then(|v| v.as_u64()).unwrap_or(80) as usize;
                return (
                    anima_core::lecture::contexte_large_pour(
                        &evs,
                        &q,
                        &anima_core::facts::today(),
                        ks,
                        kl,
                        &anima_core::acteurs::charger(h),
                        &lecteur(),
                    ),
                    false,
                );
            }
            let k = a.get("k").and_then(|v| v.as_u64()).unwrap_or(60) as usize;
            (
                anima_core::lecture::contexte_pour(
                    &evs,
                    &q,
                    &anima_core::facts::today(),
                    k,
                    &anima_core::acteurs::charger(h),
                    &lecteur(),
                ),
                false,
            )
        }
        "anima_ingestion" => (anima_core::ingestion::guide().to_string(), false),
        "anima_fact" if allow_write => {
            let sujet = s("sujet").unwrap_or_default();
            let texte = s("texte").unwrap_or_default();
            if sujet.is_empty() || texte.is_empty() {
                return ("sujet and texte are required".to_string(), true);
            }
            let j = Journal::in_home(h);
            let nf = NewFact {
                sujet,
                texte,
                preuve: s("preuve")
                    .and_then(|x| Preuve::parse(&x))
                    .unwrap_or(Preuve::Etabli),
                r#type: s("type")
                    .and_then(|x| TypeFait::parse(&x))
                    .unwrap_or(TypeFait::Fait),
                valide_du: s("valide").unwrap_or_default(),
                source: s("source").unwrap_or_default(),
                remplace: s("remplace").unwrap_or_default(),
                espace: s("espace").unwrap_or_default(),
                acteur: "A-2".to_string(),
                vu: true,
                ..Default::default()
            };
            match anima_core::arbitre::soumettre(&j, &nf) {
                Ok(anima_core::arbitre::Issue::Cree(id)) => (format!("fact {id} created"), false),
                Ok(anima_core::arbitre::Issue::DejaPresent(id)) => {
                    (format!("already present: {id}"), false)
                }
                Ok(anima_core::arbitre::Issue::Refuse(m)) => (format!("refused: {m}"), true),
                Err(e) => (format!("error: {e}"), true),
            }
        }
        "anima_occurrence" if allow_write => {
            let j = Journal::in_home(h);
            let date = s("date").unwrap_or_default();
            let sujet = s("sujet").unwrap_or_default();
            let quoi = s("quoi").unwrap_or_default();
            match anima_core::registre::ajouter_dans(
                &j,
                &date,
                &sujet,
                &quoi,
                &s("statut").unwrap_or_default(),
                &s("citation").unwrap_or_default(),
                &s("source").unwrap_or_default(),
                &s("espace").unwrap_or_default(),
            ) {
                Ok(ev) => (format!("occurrence {} recorded", ev.ref_), false),
                Err(e) => (format!("refused: {e}"), true),
            }
        }
        _ => (format!("unknown tool: {name}"), true),
    }
}

/// Minimal MCP server (Model Context Protocol) over stdio: newline-delimited JSON-RPC 2.0.
/// Read-only by default; writes only with `--allow-write`.
fn mcp_install(args: &[String]) {
    let client = flag(args, "--client").unwrap_or_default();
    let vault = flag(args, "--vault").or_else(|| env::var("ANIMA_VAULT").ok());
    let print_only = has_flag(args, "--print");
    let mut sargs = vec![json!("mcp")];
    if let Some(v) = &vault {
        sargs.push(json!("--vault"));
        sargs.push(json!(v.clone()));
    }
    let entry = json!({"command": "anima", "args": sargs});
    if client.is_empty() {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({"mcpServers": {"anima": entry}}))
                .expect("JSON sérialisable")
        );
        eprintln!("anima mcp install — paste this into an MCP client, or pick one: --client claude-code|cursor|claude-desktop|windsurf|codex");
        return;
    }
    let home = env::var("HOME").unwrap_or_else(|_| ".".into());
    if client == "codex" {
        let path = std::path::PathBuf::from(
            flag(args, "--path").unwrap_or_else(|| format!("{home}/.codex/config.toml")),
        );
        let a: Vec<String> = sargs
            .iter()
            .map(|x| format!("\"{}\"", x.as_str().unwrap_or("")))
            .collect();
        let block = format!(
            "[mcp_servers.anima]\ncommand = \"anima\"\nargs = [{}]\n",
            a.join(", ")
        );
        if print_only {
            println!("{block}");
            return;
        }
        let cur = std::fs::read_to_string(&path).unwrap_or_default();
        if cur.contains("[mcp_servers.anima]") {
            println!("anima mcp install — déjà présent dans {}", path.display());
            return;
        }
        if let Some(p) = path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let mut next = cur;
        if !next.is_empty() {
            if !next.ends_with('\n') {
                next.push('\n');
            }
            next.push('\n');
        }
        next.push_str(&block);
        match std::fs::write(&path, next) {
            Ok(_) => println!("anima mcp install — ajouté à {}", path.display()),
            Err(e) => {
                eprintln!("anima mcp install : {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    let path = match flag(args, "--path") {
        Some(p) => std::path::PathBuf::from(p),
        None => match client.as_str() {
            "claude-code" => std::path::PathBuf::from(".mcp.json"),
            "cursor" => std::path::PathBuf::from(format!("{home}/.cursor/mcp.json")),
            "claude-desktop" => std::path::PathBuf::from(format!(
                "{home}/Library/Application Support/Claude/claude_desktop_config.json"
            )),
            "windsurf" => {
                std::path::PathBuf::from(format!("{home}/.codeium/windsurf/mcp_config.json"))
            }
            other => {
                eprintln!("anima mcp install : client inconnu « {other} » (claude-code, cursor, claude-desktop, windsurf, codex)");
                std::process::exit(2);
            }
        },
    };
    let mut doc: Value = if path.exists() {
        match serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_default()) {
            Ok(v) => v,
            Err(e) => {
                eprintln!(
                    "anima mcp install : {} n'est pas du JSON valide ({e}) — rien touché",
                    path.display()
                );
                std::process::exit(1);
            }
        }
    } else {
        json!({})
    };
    if !doc.is_object() {
        eprintln!(
            "anima mcp install : {} n'a pas la forme d'un objet JSON — rien touché",
            path.display()
        );
        std::process::exit(1);
    }
    if doc.get("mcpServers").and_then(|x| x.as_object()).is_none() {
        doc["mcpServers"] = json!({});
    }
    let had = doc["mcpServers"].get("anima").is_some();
    doc["mcpServers"]["anima"] = entry;
    let utf = serde_json::to_string_pretty(&doc).expect("JSON sérialisable") + "\n";
    if print_only {
        print!("{utf}");
        return;
    }
    if let Some(p) = path.parent() {
        if !p.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(p);
        }
    }
    match std::fs::write(&path, utf) {
        Ok(_) => println!(
            "anima mcp install — {} {}",
            if had {
                "mis à jour dans"
            } else {
                "ajouté à"
            },
            path.display()
        ),
        Err(e) => {
            eprintln!("anima mcp install : {e}");
            std::process::exit(1);
        }
    }
}

fn mcp_serve(args: &[String]) {
    use std::io::{BufRead, Write};
    let h = home::anima_home();
    let vault = flag(args, "--vault").or_else(|| env::var("ANIMA_VAULT").ok());
    let allow_write = has_flag(args, "--allow-write");
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let line = line.trim().to_string();
        if line.is_empty() {
            continue;
        }
        let msg: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(e) => {
                let _ = writeln!(
                    stdout,
                    "{}",
                    json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": format!("parse error: {e}")}})
                );
                let _ = stdout.flush();
                continue;
            }
        };
        let method = msg
            .get("method")
            .and_then(|m| m.as_str())
            .unwrap_or("")
            .to_string();
        let id = match msg.get("id") {
            Some(i) => i.clone(),
            None => continue,
        };
        let params = msg.get("params").cloned().unwrap_or(json!({}));
        let reply = match method.as_str() {
            "initialize" => {
                let ver = params
                    .get("protocolVersion")
                    .and_then(|v| v.as_str())
                    .unwrap_or("2025-06-18")
                    .to_string();
                json!({"jsonrpc": "2.0", "id": id, "result": {"protocolVersion": ver, "capabilities": {"tools": {}}, "serverInfo": {"name": "anima-studio", "version": anima_core::VERSION}}})
            }
            "ping" => json!({"jsonrpc": "2.0", "id": id, "result": {}}),
            "tools/list" => {
                json!({"jsonrpc": "2.0", "id": id, "result": {"tools": mcp_tool_defs(allow_write)}})
            }
            "tools/call" => {
                let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let a = params.get("arguments").cloned().unwrap_or(json!({}));
                let (text, is_err) = mcp_call(&h, vault.as_deref(), allow_write, name, &a);
                json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": text}], "isError": is_err}})
            }
            other => {
                json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": format!("method not found: {other}")}})
            }
        };
        let _ = writeln!(stdout, "{reply}");
        let _ = stdout.flush();
    }
}

/// Filesystem-safe slug for a topic name.
fn slug(s: &str) -> String {
    let mut o = String::new();
    let mut prev_dash = false;
    for ch0 in s.to_lowercase().chars() {
        let ch = match ch0 {
            'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            x => x,
        };
        if ch.is_ascii_alphanumeric() {
            o.push(ch);
            prev_dash = false;
        } else if !prev_dash && !o.is_empty() {
            o.push('-');
            prev_dash = true;
        }
    }
    let o = o.trim_matches('-').chars().take(32).collect::<String>();
    if o.is_empty() {
        "import".to_string()
    } else {
        o
    }
}

/// Submit one imported human message: assertions go through the arbiter (A-1, source = the export).
fn import_submit(
    j: &Journal,
    sujet: &str,
    source: &str,
    ts: &str,
    texte: &str,
    out: &mut (u32, u32, u32, u32),
) {
    for a in anima_core::capture::extract_assertions(texte, 6) {
        let nf = NewFact {
            sujet: sujet.to_string(),
            texte: a.texte.clone(),
            preuve: Preuve::Etabli,
            r#type: TypeFait::Fait,
            valide_du: ts.to_string(),
            source: source.to_string(),
            acteur: "A-1".to_string(),
            vu: true,
            ..Default::default()
        };
        out.3 += 1;
        match anima_core::arbitre::soumettre(j, &nf) {
            Ok(anima_core::arbitre::Issue::Cree(_)) => out.0 += 1,
            Ok(anima_core::arbitre::Issue::DejaPresent(_)) => out.1 += 1,
            Ok(anima_core::arbitre::Issue::Refuse(_)) | Err(_) => out.2 += 1,
        }
    }
}

fn files_md(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                files_md(&p, out);
            } else if p.extension().map(|x| x == "md").unwrap_or(false) {
                out.push(p);
            }
        }
    }
}

fn files_jsonl(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                files_jsonl(&p, out);
            } else if p.extension().map(|x| x == "jsonl").unwrap_or(false) {
                out.push(p);
            }
        }
    }
}

/// Import a conversation export (ChatGPT, Claude, Claude Code) → assertions for the arbiter.
///   anima import chatgpt <conversations.json> [--sujet S]
///   anima import claude  <conversations.json> [--sujet S]
///   anima import claude-code <file.jsonl|dir> [--sujet S]
fn import_conv_cmd(kind: &str, args: &[String]) {
    let path = match args.iter().find(|a| !a.starts_with("--")) {
        Some(p) => p.clone(),
        None => {
            eprintln!("anima import {kind} : chemin attendu");
            std::process::exit(2);
        }
    };
    let forced = flag(args, "--sujet");
    let h = home::anima_home();
    let _ = home::ensure_home(&h);
    let j = Journal::in_home(&h);

    let mut convs: Vec<anima_core::import::Conv> = Vec::new();
    if kind == "claude-code" {
        let p = std::path::Path::new(&path);
        let mut files: Vec<std::path::PathBuf> = Vec::new();
        if p.is_dir() {
            files_jsonl(p, &mut files);
        } else {
            files.push(p.to_path_buf());
        }
        files.sort();
        for f in files {
            if let Ok(txt) = std::fs::read_to_string(&f) {
                let stem = f
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("session")
                    .to_string();
                convs.push(anima_core::import::claude_code(&txt, &stem, &stem));
            }
        }
    } else if kind == "notion" {
        let p = std::path::Path::new(&path);
        let mut files: Vec<std::path::PathBuf> = Vec::new();
        if p.is_dir() {
            files_md(p, &mut files);
        } else {
            files.push(p.to_path_buf());
        }
        files.sort();
        for f in files {
            if let Ok(txt) = std::fs::read_to_string(&f) {
                let stem = f
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("page")
                    .to_string();
                let titre = anima_core::import::notion_title(&stem);
                convs.push(anima_core::import::notion(&txt, &stem, &titre));
            }
        }
    } else {
        let raw = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("anima import {kind} : {e}");
                std::process::exit(1);
            }
        };
        let v: Value = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("anima import {kind} : JSON invalide — {e}");
                std::process::exit(1);
            }
        };
        let r = if kind == "chatgpt" {
            anima_core::import::chatgpt(&v)
        } else if kind == "gemini" {
            anima_core::import::gemini(&v)
        } else {
            anima_core::import::claude(&v)
        };
        match r {
            Ok(c) => convs = c,
            Err(e) => {
                eprintln!("anima import {kind} : {e}");
                std::process::exit(1);
            }
        }
    }

    let (mut n_msg, mut out) = (0u32, (0u32, 0u32, 0u32, 0u32)); // créés, déjà, refusés, candidats
    for c in &convs {
        let sujet = forced.clone().unwrap_or_else(|| slug(&c.titre));
        let source = format!(
            "s:{kind}:{}",
            if c.id.is_empty() { "?" } else { c.id.as_str() }
        );
        for m in &c.msgs {
            n_msg += 1;
            import_submit(&j, &sujet, &source, &m.ts, &m.texte, &mut out);
        }
    }
    println!(
        "import {kind} — {} conversation(s), {n_msg} message(s) humain(s), {} assertion(s) → {} créé(s), {} déjà présent(s), {} refusé(s)",
        convs.len(), out.3, out.0, out.1, out.2
    );
}

/// Import facts from a JSON file (the shape produced by `anima export --format json`).
/// Each fact goes through the arbiter: no duplicate, no fact without a source.
fn import_cmd(args: &[String]) {
    if let Some(first) = args.first() {
        if first == "chatgpt"
            || first == "claude"
            || first == "claude-code"
            || first == "gemini"
            || first == "notion"
        {
            return import_conv_cmd(first, &args[1..]);
        }
        if first == "journal" {
            return import_journal_cmd(&args[1..]);
        }
    }
    let path = match args.iter().find(|a| !a.starts_with("--")) {
        Some(p) => p.clone(),
        None => {
            eprintln!("anima import : fichier JSON attendu");
            std::process::exit(2);
        }
    };
    let raw = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("anima import : {e}");
            std::process::exit(1);
        }
    };
    let v: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("anima import : JSON invalide — {e}");
            std::process::exit(1);
        }
    };
    let items = match v.as_array() {
        Some(a) => a,
        None => {
            eprintln!("anima import : tableau de faits attendu (ou : import chatgpt|claude|claude-code <fichier>)");
            std::process::exit(1);
        }
    };
    let source = flag(args, "--source").unwrap_or_else(|| "s:import".to_string());
    let h = home::anima_home();
    let _ = home::ensure_home(&h);
    let j = Journal::in_home(&h);
    let (mut crees, mut deja, mut refuses) = (0u32, 0u32, 0u32);
    for it in items {
        let sujet = it
            .get("sujet")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let texte = it
            .get("texte")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        if sujet.is_empty() || texte.is_empty() {
            refuses += 1;
            continue;
        }
        let mut nf = NewFact {
            sujet,
            texte,
            ..Default::default()
        };
        nf.preuve = it
            .get("preuve")
            .and_then(|x| x.as_str())
            .and_then(Preuve::parse)
            .unwrap_or(Preuve::Etabli);
        nf.r#type = it
            .get("type")
            .and_then(|x| x.as_str())
            .and_then(TypeFait::parse)
            .unwrap_or(TypeFait::Fait);
        nf.valide_du = it
            .get("valide_du")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        nf.source = it
            .get("source")
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(&source)
            .to_string();
        nf.remplace = it
            .get("remplace")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        nf.tags = it
            .get("tags")
            .and_then(|x| x.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        nf.origines = it
            .get("origines")
            .and_then(|x| x.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        nf.acteur = "A-2".to_string();
        nf.vu = true;
        match anima_core::arbitre::soumettre(&j, &nf) {
            Ok(anima_core::arbitre::Issue::Cree(_)) => crees += 1,
            Ok(anima_core::arbitre::Issue::DejaPresent(_)) => deja += 1,
            Ok(anima_core::arbitre::Issue::Refuse(_)) | Err(_) => refuses += 1,
        }
    }
    println!(
        "import — {crees} créé(s), {deja} déjà présent(s), {refuses} refusé(s) sur {}",
        items.len()
    );
}

/// `anima oublie <REF> | --sujet <sujet> | --tout [--oui]`
fn oublie_cmd(args: &[String]) {
    use anima_core::oubli::Cible;
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    let cible = if has_flag(args, "--tout") {
        Cible::Tout
    } else if let Some(s) = flag(args, "--sujet") {
        Cible::Sujet(s)
    } else {
        let p = positionals(args, &[]);
        match p.first() {
            Some(r) if anima_core::refs::is_valid_ref(r) => Cible::Ref(r.clone()),
            _ => {
                eprintln!("anima oublie : donner une ref (F-…), --sujet <sujet> ou --tout");
                std::process::exit(2);
            }
        }
    };
    let ap = match anima_core::oubli::apercu(&j, &cible) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("anima oublie : {e}");
            std::process::exit(1);
        }
    };
    if ap.effaces == 0 {
        eprintln!(
            "anima oublie : rien à oublier pour {} ({} événement(s) restant(s))",
            cible.libelle(),
            ap.restants
        );
        std::process::exit(1);
    }
    if !has_flag(args, "--oui") {
        println!(
            "oublier {} — {} événement(s) effacé(s), {} restant(s), journal rechaîné",
            cible.libelle(),
            ap.effaces,
            ap.restants
        );
        for r in ap.refs.iter().take(12) {
            println!("  - {r}");
        }
        println!("(ajouter --oui pour confirmer ; c'est irréversible)");
        std::process::exit(2);
    }
    match anima_core::oubli::oublier(&j, &cible, "A-1") {
        Ok(r) => {
            println!("oublié {} — {} événement(s) effacé(s), {} restant(s) ; journal rechaîné ; trace {}",
                cible.libelle(), r.effaces, r.restants, r.ev_ref);
            let evs = j.read_all().unwrap_or_default();
            let st = Facts::from_events(&evs);
            let liens = anima_core::liens::from_events(&evs);
            match index::rebuild(&h, &st, &liens) {
                Ok(n) => println!("index reconstruit ({n} faits indexés)"),
                Err(e) => eprintln!("index non reconstruit : {e}"),
            }
        }
        Err(e) => {
            eprintln!("anima oublie : {e}");
            std::process::exit(1);
        }
    }
}

/// `anima veille [--vault <vault>]` — la vérité à deux têtes : une édition humaine d'une note
/// du vault devient un événement (`sujet_maj`, `sujet_cree`, `archivage`).
fn veille_cmd(args: &[String]) {
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    let vault = flag(args, "--vault")
        .or_else(|| std::env::var("ANIMA_VAULT").ok())
        .unwrap_or_default();
    if vault.is_empty() {
        eprintln!("anima veille : --vault <vault> (ou ANIMA_VAULT) requis");
        std::process::exit(2);
    }
    let dir = std::path::Path::new(&vault).join("2-Chantiers");
    match anima_core::veille::veille(&j, &h, &dir, "A-1") {
        Ok(r) => {
            if r.baseline {
                println!(
                    "veille : base enregistrée — {} note(s), aucun événement (premier passage)",
                    r.fichiers_scannes
                );
                return;
            }
            println!("veille : {} note(s) — {} changement(s), {} nouveau(x), {} disparu(s), {} événement(s)",
                r.fichiers_scannes, r.changes.len(), r.nouveaux.len(), r.disparus.len(), r.events.len());
            for c in &r.changes {
                println!(
                    "  {} · {} : « {} » → « {} »",
                    c.topic, c.champ, c.avant, c.apres
                );
            }
            for f in &r.nouveaux {
                println!("  + {f}");
            }
            for f in &r.disparus {
                println!("  - {f}");
            }
        }
        Err(e) => {
            eprintln!("anima veille : {e}");
            std::process::exit(1);
        }
    }
}

/// `anima verify <fichier>` — vérifie une chaîne exportée (ou un journal brut) sans le home.
fn verify_cmd(args: &[String]) {
    use anima_core::journal::{verifier_evenements, Event};
    let chemin = match args.first() {
        Some(c) if !c.starts_with("--") => c.clone(),
        _ => {
            eprintln!("anima verify : fichier d'export attendu (anima export --format journal --out <fichier>)");
            std::process::exit(2);
        }
    };
    let txt = match std::fs::read_to_string(&chemin) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("anima verify : {e}");
            std::process::exit(1);
        }
    };
    let evs: Vec<Event> = match serde_json::from_str::<serde_json::Value>(&txt) {
        Ok(serde_json::Value::Array(a)) => {
            serde_json::from_value(serde_json::Value::Array(a)).unwrap_or_default()
        }
        Ok(serde_json::Value::Object(o)) if o.get("events").is_some() => {
            serde_json::from_value(o["events"].clone()).unwrap_or_default()
        }
        _ => txt
            .lines()
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| serde_json::from_str::<Event>(l).ok())
            .collect(),
    };
    if evs.is_empty() {
        eprintln!("anima verify : aucun événement lisible dans {chemin}");
        std::process::exit(1);
    }
    match verifier_evenements(&evs) {
        Ok(n) => println!("verify ok — {n} événement(s), chaîne valide ({chemin})"),
        Err(e) => {
            eprintln!("verify ÉCHEC — {e}");
            std::process::exit(1);
        }
    }
}

/// `anima reve [--vault <vault>] [--json] [--appliquer O1]` — la passe de consolidation
/// hors ligne : le diagnostic du docteur + les quasi-doublons (recouvrement ≥ 60 % des
/// mots porteurs) proposés en fusion, le plus récent gardé. N'écrit rien sans `--appliquer`.
fn reve_cmd(args: &[String]) {
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    let (_, st) = etat_lecteur(&h);
    let vault = flag(args, "--vault")
        .or_else(|| std::env::var("ANIMA_VAULT").ok())
        .unwrap_or_default();
    let sujets = if vault.is_empty() {
        Vec::new()
    } else {
        anima_core::sujets::charger_sujets(&std::path::Path::new(&vault).join("2-Chantiers"))
    };
    let today = anima_core::sante::aujourd_hui();
    let os = anima_core::reve::plan(&st, &sujets, &today);
    if let Some(id) = flag(args, "--appliquer") {
        match os.iter().find(|o| o.id.eq_ignore_ascii_case(&id)) {
            Some(o) => match anima_core::docteur::appliquer(&j, o, &today) {
                Ok(msg) => println!("{msg}"),
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            },
            None => {
                eprintln!("anima reve : ordonnance {id} inconnue");
                std::process::exit(2);
            }
        }
        return;
    }
    if has_flag(args, "--json") {
        let js: Vec<_> = os.iter().map(|o| o.to_json()).collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({ "propositions": js }))
                .unwrap_or_default()
        );
        return;
    }
    println!("le rêve — {} proposition(s) de consolidation", os.len());
    if os.is_empty() {
        println!("  rien à consolider : la mémoire dort tranquille");
    }
    for o in &os {
        println!("{}", o.ligne());
    }
    println!("Aucune écriture faite. `anima reve --appliquer <id>` applique une proposition (elle devient un événement du journal).");
}

/// `anima docteur [--vault <vault>] [--jours 30] [--json] [--appliquer O1]` — diagnostic de
/// la mémoire et ordonnances. Sans `--appliquer`, rien ne s'écrit.
fn docteur_cmd(args: &[String]) {
    let h = home::anima_home();
    let (_, st) = etat_lecteur(&h);
    let j = Journal::in_home(&h);
    let vault = flag(args, "--vault")
        .or_else(|| std::env::var("ANIMA_VAULT").ok())
        .unwrap_or_default();
    let sujets_v = if vault.is_empty() {
        Vec::new()
    } else {
        anima_core::sujets::charger_sujets(&std::path::Path::new(&vault).join("2-Chantiers"))
    };
    let today = anima_core::sante::aujourd_hui();
    let seuil: u32 = flag(args, "--jours")
        .and_then(|s| s.parse().ok())
        .unwrap_or(30);
    let s = anima_core::sante::rapport(&st, &sujets_v, &today, seuil);
    if has_flag(args, "--dossier") {
        println!("{}", anima_core::docteur::dossier(&st, &sujets_v, &today));
        return;
    }
    let mut os = anima_core::docteur::diagnostiquer(&s, &st, &sujets_v, &today);
    if let Some(f) = flag(args, "--propositions") {
        let txt = std::fs::read_to_string(&f).unwrap_or_else(|e| {
            eprintln!("anima docteur : {f} illisible ({e})");
            std::process::exit(2);
        });
        match anima_core::docteur::lire_propositions(&txt) {
            Ok(mut v) => os.append(&mut v),
            Err(e) => {
                eprintln!("anima docteur : propositions — {e}");
                std::process::exit(2);
            }
        }
    }
    if let Some(id) = flag(args, "--appliquer") {
        match os.iter().find(|o| o.id.eq_ignore_ascii_case(&id)) {
            Some(o) => {
                let inconnu = match &o.soin {
                    anima_core::docteur::Soin::Fusionner { garde, ancien } => {
                        st.get(garde).is_none() || st.get(ancien).is_none()
                    }
                    anima_core::docteur::Soin::Ecarter { fait, .. } => st.get(fait).is_none(),
                    anima_core::docteur::Soin::ALaMain { .. } => false,
                };
                if inconnu {
                    eprintln!(
                        "anima docteur : {} cite un fait inconnu — rien appliqué",
                        o.id
                    );
                    std::process::exit(2);
                }
                match anima_core::docteur::appliquer(&j, o, &today) {
                    Ok(msg) => println!("{msg}"),
                    Err(e) => {
                        eprintln!("{e}");
                        std::process::exit(1);
                    }
                }
            }
            None => {
                eprintln!("anima docteur : ordonnance {id} inconnue");
                std::process::exit(2);
            }
        }
        return;
    }
    if has_flag(args, "--json") {
        let js: Vec<_> = os.iter().map(|o| o.to_json()).collect();
        println!(
            "{}",
            serde_json::to_string_pretty(
                &serde_json::json!({"indice": s.indice, "ordonnances": js})
            )
            .unwrap_or_default()
        );
        return;
    }
    println!(
        "memory doctor — indice {} % · {} ordonnance(s)",
        s.indice,
        os.len()
    );
    if os.is_empty() {
        println!("  rien à soigner : la mémoire est saine");
    }
    for o in &os {
        println!("{}", o.ligne());
    }
    if os.iter().any(|o| o.applicable()) {
        println!("Aucune écriture faite. `anima docteur --appliquer <id>` (O1, L1…) applique une ordonnance (elle est un événement du journal).");
    }
}

/// `anima sante [--vault <vault>] [--jours 30] [--json]` — santé mémoire, lecture seule.
fn sante_cmd(args: &[String]) {
    let h = home::anima_home();
    let (_, st) = etat_lecteur(&h);
    let vault = flag(args, "--vault")
        .or_else(|| std::env::var("ANIMA_VAULT").ok())
        .unwrap_or_default();
    let sujets_v = if vault.is_empty() {
        Vec::new()
    } else {
        anima_core::sujets::charger_sujets(&std::path::Path::new(&vault).join("2-Chantiers"))
    };
    let today = anima_core::sante::aujourd_hui();
    let seuil: u32 = flag(args, "--jours")
        .and_then(|s| s.parse().ok())
        .unwrap_or(30);
    let j = Journal::in_home(&h);
    let journal_msg = match j.verify() {
        Ok(n) => format!("{n} événement(s), chaîne valide"),
        Err(e) => format!("ÉCHEC — {e}"),
    };
    let s = anima_core::sante::rapport(&st, &sujets_v, &today, seuil);
    if has_flag(args, "--json") {
        println!(
            "{}",
            serde_json::to_string_pretty(&s.to_json(seuil, &journal_msg)).unwrap_or_default()
        );
        return;
    }
    println!(
        "santé mémoire — {} faits ({} vives, {} suppl., {} écartées, {} dormantes) · {} sujets · indice {} % · journal : {}",
        s.faits, s.vives, s.supplantees, s.ecartees, s.dormantes, s.sujets, s.indice, journal_msg
    );
    if vault.is_empty() {
        println!("(sans --vault ni ANIMA_VAULT : pas de sujets chargés — orphelins/échéances/inactivité non calculés)");
    }
    let ligne = |titre: &str, items: Vec<String>| {
        if items.is_empty() {
            println!("  {titre} : aucun");
        } else {
            println!("  {titre} ({}) :", items.len());
            for i in items.iter().take(15) {
                println!("    - {i}");
            }
            if items.len() > 15 {
                println!("    … et {} de plus", items.len() - 15);
            }
        }
    };
    ligne(
        "orphelins",
        s.orphelins
            .iter()
            .map(|(id, s2)| format!("{id} — sujet inconnu « {s2} »"))
            .collect(),
    );
    ligne("contestés", s.contestes.clone());
    ligne(
        "échéances dépassées",
        s.echeances_depassees
            .iter()
            .map(|(t, d)| format!("{t} — {d}"))
            .collect(),
    );
    ligne(
        &format!("sujets sans activité depuis {seuil} j"),
        s.sans_activite
            .iter()
            .map(|(t, d)| format!("{t} — {d}"))
            .collect(),
    );
    ligne("sujets sans fait", s.sans_fait.clone());
    ligne("faits périmés (valide jusqu'à dépassée)", s.perimes.clone());
    ligne("faits sans source", s.sans_source.clone());
    ligne(
        "doublons (même sujet, même texte)",
        s.doublons
            .iter()
            .map(|(a, b)| format!("{a} ≈ {b}"))
            .collect(),
    );
    println!("  chaînes de supplantation : {}", s.chaines);
}

fn registre_cmd(args: &[String]) {
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    if args.first().map(String::as_str) == Some("add") {
        let pos = positionals(
            &args[1..],
            &["--statut", "--citation", "--source", "--espace"],
        );
        if pos.len() < 3 {
            eprintln!(
                "usage : anima registre add <AAAA-MM-JJ> <sujet> <quoi> [--statut fait|plan] [--citation \"…\"] [--source s:…] [--espace perso:A-2]"
            );
            std::process::exit(2);
        }
        let statut = flag(args, "--statut").unwrap_or_default();
        let citation = flag(args, "--citation").unwrap_or_default();
        let source = flag(args, "--source").unwrap_or_default();
        let espace = flag(args, "--espace").unwrap_or_default();
        match anima_core::registre::ajouter_dans(
            &j, &pos[0], &pos[1], &pos[2], &statut, &citation, &source, &espace,
        ) {
            Ok(ev) => println!(
                "occurrence {} — {} · {} · {}",
                ev.ref_, pos[0], pos[1], pos[2]
            ),
            Err(e) => {
                eprintln!("anima registre add : {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if args.first().map(String::as_str) == Some("import") {
        let pos = positionals(&args[1..], &[]);
        let path = match pos.first() {
            Some(p) => p.clone(),
            None => {
                eprintln!("usage : anima registre import <fichier.jsonl>");
                std::process::exit(2);
            }
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("anima registre import : {e}");
                std::process::exit(1);
            }
        };
        let (mut ok, mut bad) = (0u32, 0u32);
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let v: serde_json::Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(_) => {
                    bad += 1;
                    continue;
                }
            };
            let date = v["date"].as_str().unwrap_or("");
            let sujet = v["sujet"].as_str().unwrap_or("");
            let quoi = v["quoi"].as_str().unwrap_or("");
            let statut = v["statut"].as_str().unwrap_or("");
            let citation = v["citation"].as_str().unwrap_or("");
            let source = v["source"].as_str().unwrap_or("");
            let espace = v["espace"].as_str().unwrap_or("");
            match anima_core::registre::ajouter_dans(
                &j, date, sujet, quoi, statut, citation, source, espace,
            ) {
                Ok(_) => ok += 1,
                Err(_) => bad += 1,
            }
        }
        println!("registre import : {ok} occurrence(s) ajoutée(s), {bad} rejetée(s)");
        return;
    }
    let f = anima_core::registre::Filtre {
        sujet: flag(args, "--sujet"),
        du: flag(args, "--du"),
        au: flag(args, "--au"),
        statut: flag(args, "--statut"),
    };
    let evs = j.read_all().unwrap_or_default();
    let reg = anima_core::registre::Registre::from_events_pour(
        &evs,
        &anima_core::acteurs::charger(&h),
        &lecteur(),
    );
    let items = reg.filtrer(&f);
    if has_flag(args, "--json") {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({"count": items.len(), "occurrences": items}))
                .unwrap_or_default()
        );
        return;
    }
    println!("registre : {} occurrence(s)", items.len());
    for o in &items {
        println!(
            "  {} · {} · {} · {} [{}]",
            o.date, o.sujet, o.quoi, o.statut, o.repere
        );
    }
    for p in &reg.problems {
        println!("  ! {p}");
    }
}

fn ingestion_cmd(args: &[String]) {
    if has_flag(args, "--executer") {
        ingestion_executer(args);
        return;
    }
    if !has_flag(args, "--a-faire") {
        println!("{}", anima_core::ingestion::guide());
        return;
    }
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    let evs = j.read_all().unwrap_or_default();
    let pending = anima_core::conversations::a_ingerer(&evs);
    if has_flag(args, "--json") {
        println!("{}", serde_json::to_string(&pending).unwrap_or_default());
        return;
    }
    println!("{} session(s) à ingérer", pending.len());
    for s in &pending {
        println!(
            "- {} | {} | {} | {} tours",
            s.id,
            s.date,
            s.titre,
            s.tours.len()
        );
    }
}

/// `anima ingestion --executer [--url U] [--modele M] [--limite N] [--max-tokens N]`
/// Vide la file : une session en attente → un appel au modèle → ses occurrences écrites
/// au registre (source s:<id>), à la fin de la session. Une coupure laisse la session
/// en attente : le run suivant la reprend.
fn ingestion_executer(args: &[String]) {
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    let evs = j.read_all().unwrap_or_default();
    let pending = anima_core::conversations::a_ingerer(&evs);
    if pending.is_empty() {
        println!("rien à ingérer — aucune session en attente");
        return;
    }
    let url = flag(args, "--url")
        .or_else(|| std::env::var("ANIMA_LLM_URL").ok())
        .unwrap_or_else(|| "http://127.0.0.1:8080/v1/chat/completions".to_string());
    let modele = flag(args, "--modele")
        .or_else(|| std::env::var("ANIMA_LLM_MODEL").ok())
        .unwrap_or_else(|| "local".to_string());
    let cle = flag(args, "--cle").or_else(|| std::env::var("ANIMA_LLM_KEY").ok());
    let max_tokens: usize = flag(args, "--max-tokens")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2500);
    let limite: usize = flag(args, "--limite")
        .and_then(|s| s.parse().ok())
        .unwrap_or(pending.len())
        .min(pending.len());
    if cle.is_some() {
        println!(
            "appel distant avec clé — le coût est celui du fournisseur (usage affiché par session)"
        );
    }
    println!(
        "{} session(s) en attente · {} à traiter · {} ({})",
        pending.len(),
        limite,
        modele,
        url
    );
    let (mut faites, mut total) = (0usize, 0usize);
    for s in pending.iter().take(limite) {
        let corps = serde_json::json!({
            "model": modele,
            "temperature": 0,
            "max_tokens": max_tokens,
            "messages": [
                {"role": "system", "content": anima_core::ingestion::GUIDE},
                {"role": "user", "content": anima_core::ingestion::requete_session(s)},
            ]
        });
        let mut arret = false;
        let rep = {
            let mut essais = 0usize;
            loop {
                essais += 1;
                match http_post_json(&url, &corps.to_string(), cle.as_deref()) {
                    Ok(r) => break r,
                    Err(e) if essais < 3 => {
                        eprintln!(
                            "session {} : essai {essais}/3 échoué ({e}) — nouvelle tentative dans 2 s",
                            s.id
                        );
                        std::thread::sleep(std::time::Duration::from_secs(2));
                    }
                    Err(e) => {
                        eprintln!("session {} : arrêt — {e}", s.id);
                        arret = true;
                        break String::new();
                    }
                }
            }
        };
        if arret {
            break;
        }
        let v: serde_json::Value = match serde_json::from_str(&rep) {
            Ok(v) => v,
            Err(_) => {
                eprintln!(
                    "session {} : réponse illisible — {}",
                    s.id,
                    rep.chars().take(200).collect::<String>()
                );
                break;
            }
        };
        if let Some(err) = v.get("error") {
            eprintln!("session {} : erreur du modèle — {err}", s.id);
            break;
        }
        let contenu = v["choices"][0]["message"]["content"].as_str().unwrap_or("");
        let occ = anima_core::ingestion::occurrences_de(contenu);
        match anima_core::ingestion::ecrire_session(&j, s, &occ) {
            Ok(n) => {
                faites += 1;
                total += n;
                let u = &v["usage"];
                let usage = match (u["prompt_tokens"].as_u64(), u["completion_tokens"].as_u64()) {
                    (Some(a), Some(b)) => format!(" · {a} in / {b} out"),
                    _ => String::new(),
                };
                println!(
                    "session {} ({}, {} tour(s)) → {} occurrence(s){}",
                    s.id,
                    s.date,
                    s.tours.len(),
                    n,
                    usage
                );
            }
            Err(e) => {
                eprintln!("session {} : écriture refusée — {e}", s.id);
                break;
            }
        }
    }
    let reste = anima_core::conversations::a_ingerer(&j.read_all().unwrap_or_default()).len();
    println!("{faites} session(s) ingérée(s), {total} occurrence(s) — reste {reste} en attente");
}

/// Décode un corps HTTP « Transfer-Encoding: chunked ».
fn dechunk(brut: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut reste = brut;
    while let Some(pos) = reste.windows(2).position(|w| w == b"\r\n") {
        let ligne = std::str::from_utf8(&reste[..pos]).unwrap_or("");
        let taille =
            match usize::from_str_radix(ligne.trim().split(';').next().unwrap_or("").trim(), 16) {
                Ok(t) => t,
                Err(_) => break,
            };
        let apres = &reste[pos + 2..];
        if taille == 0 || taille > apres.len() {
            break;
        }
        out.extend_from_slice(&apres[..taille]);
        let suite = &apres[taille..];
        reste = suite.strip_prefix(&b"\r\n"[..]).unwrap_or(suite);
    }
    out
}

/// Un POST JSON minimal sur http:// (le cœur n'a pas de réseau ; http:// seulement —
/// pour un modèle distant en https, passer par un proxy local).
fn http_post_json(url: &str, body: &str, cle: Option<&str>) -> Result<String, String> {
    use std::io::{Read, Write};
    let rest = url.strip_prefix("http://").ok_or_else(|| {
        format!("URL « {url} » : seul http:// est appelé (pour https, passer par un proxy local)")
    })?;
    let (hostport, chemin) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let hp = if hostport.contains(':') {
        hostport.to_string()
    } else {
        format!("{hostport}:80")
    };
    let host = hostport.split(':').next().unwrap_or(hostport);
    let mut flux =
        std::net::TcpStream::connect(&hp).map_err(|e| format!("connexion {hp} : {e}"))?;
    let _ = flux.set_read_timeout(Some(std::time::Duration::from_secs(1800)));
    let _ = flux.set_write_timeout(Some(std::time::Duration::from_secs(60)));
    let mut req = format!(
        "POST {chemin} HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    if let Some(k) = cle {
        req.push_str(&format!("Authorization: Bearer {k}"));
    }
    req.push_str("\r\n");
    flux.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    flux.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
    let mut brut = Vec::new();
    flux.read_to_end(&mut brut).map_err(|e| e.to_string())?;
    let debut = brut
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "réponse HTTP sans en-têtes".to_string())?;
    let entetes = String::from_utf8_lossy(&brut[..debut]).to_string();
    let corps_brut = &brut[debut + 4..];
    let corps = if entetes
        .to_lowercase()
        .contains("transfer-encoding: chunked")
    {
        String::from_utf8_lossy(&dechunk(corps_brut)).to_string()
    } else {
        String::from_utf8_lossy(corps_brut).to_string()
    };
    let code = entetes.split_whitespace().nth(1).unwrap_or("");
    if !code.starts_with('2') {
        return Err(format!(
            "HTTP {code} : {}",
            corps.chars().take(300).collect::<String>()
        ));
    }
    Ok(corps)
}

/// Embeddings d'un service local compatible OpenAI : POST {url} {"input": [...]}
/// → {"data":[{"embedding":[...]}]}. C'est le CLI qui parle au réseau, pas le cœur.
/// Le tunnel dense (essai 28) : éteint par défaut depuis le 29/12 — le score avec le
/// sens n'a pas dépassé celui sans (420 contre 425). Pour le rallumer : ANIMA_SENS=1
/// + ANIMA_EMBED_URL ; sans ANIMA_SENS, rien ne change.
fn sens_actif() -> Option<String> {
    if std::env::var("ANIMA_SENS").ok().as_deref() != Some("1") {
        return None;
    }
    std::env::var("ANIMA_EMBED_URL")
        .ok()
        .filter(|u| !u.is_empty())
}

fn embed_cli(url: &str, textes: &[String]) -> Result<Vec<Vec<f32>>, String> {
    let body = serde_json::json!({"input": textes}).to_string();
    let rep = http_post_json(url, &body, None)?;
    let v: serde_json::Value = serde_json::from_str(&rep).map_err(|e| e.to_string())?;
    let arr = v["data"]
        .as_array()
        .ok_or_else(|| "réponse embeddings sans data".to_string())?;
    let mut out = Vec::new();
    for d in arr {
        let e: Vec<f32> = d["embedding"]
            .as_array()
            .ok_or_else(|| "embedding manquant".to_string())?
            .iter()
            .filter_map(|x| x.as_f64().map(|f| f as f32))
            .collect();
        out.push(e);
    }
    Ok(out)
}

fn contexte_cmd(args: &[String]) {
    let question = match args.first() {
        Some(q) => q.clone(),
        None => {
            eprintln!("anima contexte \"<question>\" [--k N]");
            std::process::exit(2);
        }
    };
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    let evs = j.read_all().unwrap_or_default();
    let k: usize = flag(&args[1..], "--k")
        .and_then(|s| s.parse().ok())
        .unwrap_or(60);
    let today: String = flag(&args[1..], "--today").unwrap_or_else(anima_core::facts::today);
    let expansion = !has_flag(args, "--sans-liens");
    let max_bytes: Option<usize> = flag(&args[1..], "--max-bytes").and_then(|s| s.parse().ok());
    let mut texte = if has_flag(args, "--large") {
        let ks: usize = flag(&args[1..], "--sessions")
            .and_then(|s| s.parse().ok())
            .unwrap_or(20);
        let kl: usize = flag(&args[1..], "--k")
            .and_then(|s| s.parse().ok())
            .unwrap_or(80);
        let reg = anima_core::acteurs::charger(&h);
        match sens_actif() {
            // le tunnel dense : vecteur de la question + cartes de sens des sessions
            Some(u) => match embed_cli(&u, std::slice::from_ref(&question)) {
                Ok(v) if !v.is_empty() => anima_core::lecture::contexte_large_pour_avec_sens(
                    &evs,
                    &question,
                    &today,
                    ks,
                    kl,
                    &reg,
                    &lecteur(),
                    expansion,
                    &h,
                    &v[0],
                ),
                Ok(_) => anima_core::lecture::contexte_large_pour_avec(
                    &evs,
                    &question,
                    &today,
                    ks,
                    kl,
                    &reg,
                    &lecteur(),
                    expansion,
                ),
                Err(e) => {
                    eprintln!("anima contexte : embeddings indisponibles ({e}) — BM25 seul");
                    anima_core::lecture::contexte_large_pour_avec(
                        &evs,
                        &question,
                        &today,
                        ks,
                        kl,
                        &reg,
                        &lecteur(),
                        expansion,
                    )
                }
            },
            None => anima_core::lecture::contexte_large_pour_avec(
                &evs,
                &question,
                &today,
                ks,
                kl,
                &reg,
                &lecteur(),
                expansion,
            ),
        }
    } else {
        let reg = anima_core::acteurs::charger(&h);
        if has_flag(args, "--avec-dormants") {
            anima_core::lecture::contexte_pour_dormants(
                &evs,
                &question,
                &today,
                k,
                &reg,
                &lecteur(),
                true,
            )
        } else {
            anima_core::lecture::contexte_pour_avec(
                &evs,
                &question,
                &today,
                k,
                &reg,
                &lecteur(),
                expansion,
            )
        }
    };
    if let Some(mb) = max_bytes {
        texte = anima_core::lecture::tronquer_bytes(&texte, mb);
    }
    println!("{texte}");
}

fn conv_session_cmd(args: &[String]) {
    let h = home::anima_home();
    let j = Journal::in_home(&h);
    if args.first().map(String::as_str) == Some("import") {
        let pos = positionals(&args[1..], &["--source"]);
        let path = match pos.first() {
            Some(p) => p.clone(),
            None => {
                eprintln!("usage : anima session import <fichier.jsonl> [--source s:…]");
                std::process::exit(2);
            }
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("anima session import : {e}");
                std::process::exit(1);
            }
        };
        let source = flag(args, "--source").unwrap_or_default();
        let (mut ok, mut bad) = (0u32, 0u32);
        let mut ajoutes: Vec<(String, String)> = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let v: serde_json::Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(_) => {
                    bad += 1;
                    continue;
                }
            };
            let id = v["id"].as_str().unwrap_or("");
            let date = v["date"].as_str().unwrap_or("");
            let titre = v["titre"].as_str().unwrap_or("");
            let tours: Vec<anima_core::conversations::Tour> =
                serde_json::from_value(v["tours"].clone()).unwrap_or_default();
            let espace = v["espace"].as_str().unwrap_or("");
            match anima_core::conversations::ajouter_dans(
                &j, date, id, titre, &tours, &source, espace,
            ) {
                Ok(_) => {
                    ok += 1;
                    let s = anima_core::conversations::Session {
                        id: id.to_string(),
                        date: date.to_string(),
                        titre: titre.to_string(),
                        tours: tours.clone(),
                        espace: espace.to_string(),
                    };
                    ajoutes.push((id.to_string(), anima_core::vecteurs::texte_session(&s)));
                }
                Err(_) => bad += 1,
            }
        }
        // Les cartes de sens (essai 25) : calculées une fois à l'ingestion quand un
        // service d'embeddings local est déclaré (ANIMA_EMBED_URL) — sans lui, rien.
        if let Some(u) = sens_actif() {
            if !ajoutes.is_empty() {
                let ids: Vec<String> = ajoutes.iter().map(|(i, _)| i.clone()).collect();
                let textes: Vec<String> = ajoutes.iter().map(|(_, t)| t.clone()).collect();
                match embed_cli(&u, &textes) {
                    Ok(vs) if vs.len() == ids.len() => {
                        let mut n = 0;
                        for (id, v) in ids.iter().zip(vs.iter()) {
                            if anima_core::vecteurs::enregistrer(&h, id, v).is_ok() {
                                n += 1;
                            }
                        }
                        eprintln!("vecteurs : {n} carte(s) de sens enregistrée(s)");
                    }
                    Ok(_) => eprintln!("vecteurs : nombre de vecteurs inattendu — ignoré"),
                    Err(e) => eprintln!("vecteurs : service indisponible ({e}) — aucune carte"),
                }
            }
        }
        println!("session import : {ok} session(s) ajoutée(s), {bad} rejetée(s)");
        return;
    }
    let evs = j.read_all().unwrap_or_default();
    let sess = anima_core::conversations::from_events_pour(
        &evs,
        &anima_core::acteurs::charger(&h),
        &lecteur(),
    );
    println!("sessions : {}", sess.len());
    for s in &sess {
        println!(
            "  {} · {} · {} tour(s) · {}",
            s.date,
            s.id,
            s.tours.len(),
            s.titre
        );
    }
}

/// Adaptateur GMES v1.0 — JSONL sur stdin, JSONL sur stdout, une ligne par message.
///   anima gmes   (le noyau passe le track dans le message `ingest`)
fn gmes_cmd() {
    use std::io::{BufRead, Write};
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    let mut a = anima_core::gmes::Adaptateur::new();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        if line.trim().is_empty() {
            continue;
        }
        match a.traiter(&line) {
            None => break,
            Some(rep) => {
                let _ = writeln!(out, "{rep}");
                let _ = out.flush();
            }
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version") | Some("-V") => println!("anima {}", anima_core::VERSION),
        Some("--help") | Some("-h") | None => usage(),
        Some("wake") => wake_cmd(&args[1..]),
        Some("gmes") => gmes_cmd(),
        Some("janus") => janus_cmd(&args[1..]),
        Some("dossier") => dossier_cmd(&args[1..]),
        Some("jours") => jours_cmd(&args[1..]),
        Some("temps") => temps_cmd(&args[1..]),
        Some("calendrier") => calendrier_cmd(&args[1..]),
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
        Some("source") => source_cmd(&args[1..]),
        Some("verifier") => verifier_cmd(&args[1..]),
        Some("brief") => brief_cmd(&args[1..]),
        Some("sujets") => sujets_cmd(&args[1..]),
        Some("faits") => faits_cmd(&args[1..]),
        Some("session") => conv_session_cmd(&args[1..]),
        Some("capturer") => capturer_cmd(&args[1..]),
        Some("plugin") => plugin_cmd(&args[1..]),
        Some("sessions") => sessions_cmd(&args[1..]),
        Some("search") => search_cmd(&args[1..]),
        Some("lien") => lien_cmd(&args[1..]),
        Some("entites") | Some("entite") => entites_cmd(&args[1..]),
        Some("preferences") | Some("preference") => preferences_cmd(),
        Some("stats") => stats_cmd(),
        Some("export") => export_cmd(&args[1..]),
        Some("projeter") => projeter_cmd(&args[1..]),
        Some("ref") => ref_cmd(&args[1..]),
        Some("why") => why_cmd(&args[1..]),
        Some("mcp") => {
            if args.get(1).map(String::as_str) == Some("install") {
                mcp_install(&args[2..]);
            } else {
                mcp_serve(&args[1..]);
            }
        }
        Some("import") => import_cmd(&args[1..]),
        Some("oublie") => oublie_cmd(&args[1..]),
        Some("veille") => veille_cmd(&args[1..]),
        Some("verify") => verify_cmd(&args[1..]),
        Some("sante") => sante_cmd(&args[1..]),
        Some("docteur") => docteur_cmd(&args[1..]),
        Some("reve") => reve_cmd(&args[1..]),
        Some("registre") => registre_cmd(&args[1..]),
        Some("contexte") => contexte_cmd(&args[1..]),
        Some("ingestion") => ingestion_cmd(&args[1..]),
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
    let vault = flag(rest, "--vault")
        .or_else(|| std::env::var("ANIMA_VAULT").ok())
        .unwrap_or_default();
    let dir = std::path::Path::new(&vault).join("2-Chantiers");
    let h = home::anima_home();
    match sous.as_str() {
        "decisions" => {
            let texte = rest.first().cloned().unwrap_or_default();
            let l = anima_core::parite::decision_lines(&texte, 2);
            println!(
                "{}",
                serde_json::to_string(&l).unwrap_or_else(|_| "[]".into())
            );
        }
        "constellation" => {
            let texte = rest.first().cloned().unwrap_or_default();
            let c = anima_core::parite::constellation(&dir, &texte);
            println!(
                "{}",
                serde_json::to_string(&c).unwrap_or_else(|_| "[]".into())
            );
        }
        "usage" => {
            let slug = rest.first().cloned().unwrap_or_default();
            let resp = rest.get(1).cloned().unwrap_or_default();
            println!(
                "{}",
                if anima_core::parite::response_uses_topic(&dir, &slug, &resp) {
                    "1"
                } else {
                    "0"
                }
            );
        }
        "match" => {
            let texte = rest.first().cloned().unwrap_or_default();
            let seuil: f64 = flag(rest, "--seuil")
                .and_then(|s| s.parse().ok())
                .unwrap_or(2.0);
            let sujets = anima_core::sujets::charger_sujets(&dir);
            let hs = anima_core::mini::match_topics_gated(&sujets, &texte, 3, seuil);
            let arr: Vec<Value> = hs
                .iter()
                .map(|(sc, slug)| json!({"score": sc, "slug": slug}))
                .collect();
            println!(
                "{}",
                serde_json::to_string(&arr).unwrap_or_else(|_| "[]".into())
            );
        }
        "echeances" => {
            let horizon: i64 = flag(rest, "--horizon")
                .and_then(|x| x.parse().ok())
                .unwrap_or(7);
            let today = flag(rest, "--today").unwrap_or_else(anima_core::facts::today);
            let sujets = anima_core::sujets::charger_sujets(&dir);
            let arrete: Vec<Value> = anima_core::chaleur::echeances_dues(&sujets, &today, horizon)
                .iter()
                .map(|(slug, title, ech, days)| {
                    let nxt = sujets
                        .iter()
                        .find(|s| &s.topic == slug)
                        .map(|s| {
                            let t = s.prochain_pas.trim();
                            t.chars().take(120).collect::<String>()
                        })
                        .unwrap_or_default();
                    json!({"slug": slug, "title": title, "echeance": ech, "nxt": nxt, "days": days})
                })
                .collect();
            println!(
                "{}",
                serde_json::to_string(&arrete).unwrap_or_else(|_| "[]".into())
            );
        }
        "capture" => {
            let texte = rest.first().cloned().unwrap_or_default();
            let seuil: f64 = flag(rest, "--seuil")
                .and_then(|s| s.parse().ok())
                .unwrap_or(2.0);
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
            eprintln!(
                "anima plugin <decisions|constellation|usage|match|echeances|capture|supersede> …"
            );
            std::process::exit(2);
        }
    }
}
