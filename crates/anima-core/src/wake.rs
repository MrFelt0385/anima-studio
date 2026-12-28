//! LIGHT wake packet = THEME + LEVIER + VOIX (ablation of 22/12/2026).
//! Budget ≤ 450 tokens (chars/4); every served fact carries its reference, never a supplanted fact.

use crate::facts::{Facts, Statut};
use std::collections::BTreeMap;

pub const CHARS_PAR_TOKEN: usize = 4;

pub fn est_tokens(s: &str) -> usize {
    std::cmp::max(1, s.chars().count() / CHARS_PAR_TOKEN)
}

/// Ceiling tiers (F13).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Palier {
    S,
    M,
    L,
}

/// Deterministic judge v2 (Q13): real usage + fragility-complexity, never volume.
pub fn juge(usage_reel: u8, complexite_fragilite: u8) -> Palier {
    let score = usage_reel.saturating_add(complexite_fragilite);
    if score >= 4 {
        Palier::L
    } else if score >= 2 {
        Palier::M
    } else {
        Palier::S
    }
}

/// Wake budget per tier: S 450 · M 550 · L 700 tokens.
pub fn budget_de(p: Palier) -> usize {
    match p {
        Palier::S => 450,
        Palier::M => 550,
        Palier::L => 700,
    }
}

#[derive(Debug, Clone)]
pub struct Wake {
    pub text: String,
    pub tokens: usize,
    pub refs: Vec<String>,
}

pub fn jour_j(today: &str, date: &str) -> String {
    let d = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
    match (d(today), d(date)) {
        (Some(t), Some(x)) => format!("J-{}", (t - x).num_days()),
        _ => "J-?".to_string(),
    }
}

/// Numero de jour absolu (jours depuis le 1970-01-01) : l'ecart en jours entre deux dates = j2 - j1.
/// Ecart en jours entre deux dates (a - b) : le calcul sort du lecteur.
pub fn ecart_jours(a: &str, b: &str) -> Option<i64> {
    let d = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
    Some((d(a)? - d(b)?).num_days())
}

pub fn jour_n(date: &str) -> String {
    match chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d") {
        Ok(d) => {
            let e = chrono::NaiveDate::from_ymd_opt(1970, 1, 1).expect("date constante");
            format!("j{}", (d - e).num_days())
        }
        Err(_) => "j?".to_string(),
    }
}

fn coupe(s: &str, max: usize) -> String {
    let n = s.chars().count();
    if n <= max {
        return s.trim().to_string();
    }
    let t: String = s.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", t.trim_end())
}

/// Composes the wake from live facts.
pub fn build(st: &Facts, today: &str, budget: usize, identite: Option<&str>) -> Wake {
    build_sujets(st, &[], today, budget, identite)
}

/// Variant with the vault topics (target, next step): THEME displays them first.
pub fn build_sujets(
    st: &Facts,
    sujets_vault: &[crate::sujets::Sujet],
    today: &str,
    budget: usize,
    identite: Option<&str>,
) -> Wake {
    // Topics: live facts only, grouped, sorted by most recent date.
    let mut par_sujet: BTreeMap<String, Vec<&crate::facts::Fact>> = BTreeMap::new();
    for f in st.facts.iter().filter(|f| f.statut == Statut::Vive) {
        par_sujet.entry(f.sujet.clone()).or_default().push(f);
    }
    let mut groupes: Vec<(String, Vec<&crate::facts::Fact>)> = par_sujet.into_iter().collect();
    for (_, fs) in groupes.iter_mut() {
        fs.sort_by(|a, b| {
            (b.valide_du.as_str(), b.id.as_str()).cmp(&(a.valide_du.as_str(), a.id.as_str()))
        });
    }
    groupes.sort_by(|a, b| {
        let da = a.1.first().map(|f| f.valide_du.clone()).unwrap_or_default();
        let db = b.1.first().map(|f| f.valide_du.clone()).unwrap_or_default();
        (db, b.1.len()).cmp(&(da, a.1.len()))
    });

    // Most recent facts, all topics mixed (VOIX FINE).
    let mut recents: Vec<&crate::facts::Fact> = st
        .facts
        .iter()
        .filter(|f| f.statut == Statut::Vive)
        .collect();
    recents.sort_by(|a, b| {
        (b.valide_du.as_str(), b.id.as_str()).cmp(&(a.valide_du.as_str(), a.id.as_str()))
    });

    let mut cap: usize = 150; // per-topic-line truncation
    let mut voix_n: usize = 4;
    let mut ancres_n: usize = 2; // recent facts served in full text
    let mut sujet_n: usize = if groupes.is_empty() {
        sujets_vault.len()
    } else {
        groupes.len()
    };
    loop {
        let mut lines: Vec<String> = Vec::new();
        if let Some(id) = identite {
            if !id.trim().is_empty() {
                lines.push(id.trim().to_string());
                lines.push(String::new());
            }
        }
        lines.push(format!("Aujourd'hui : {today} (les [J-N] comptent en jours avant aujourd'hui ; pour un écart de dates : compte en jours, puis convertis en semaines (÷7) ou en mois (÷30))."));
        // Contrat de preuve (V2.6) : les faits « non négociables » sont toujours servis,
        // en tête, en texte intégral, quoi qu'il arrive au budget.
        let contrats: Vec<&crate::facts::Fact> = st
            .facts
            .iter()
            .filter(|f| f.contractuel && f.statut == Statut::Vive)
            .collect();
        if !contrats.is_empty() {
            lines.push("## CONTRAT — NON NÉGOCIABLE".to_string());
            for f in &contrats {
                lines.push(format!(
                    "- [{}] {} [{}]",
                    f.valide_du,
                    f.texte.trim().replace('\n', " "),
                    f.id
                ));
            }
        }
        lines.push("## THEME — SUJETS ACTIFS".to_string());
        if !sujets_vault.is_empty() {
            let mut sv: Vec<&crate::sujets::Sujet> = sujets_vault
                .iter()
                .filter(|s| !matches!(s.status.as_str(), "archive" | "archivé" | "archived"))
                .collect();
            sv.sort_by(|a, b| b.last_touch.cmp(&a.last_touch));
            // Explicit hierarchy: a topic cited in another's `sous_cibles` is
            // attached to it (↳ line, without its target) instead of being listed flat.
            let attache = |s: &crate::sujets::Sujet| -> bool {
                sv.iter()
                    .any(|p| p.topic != s.topic && p.sous_cibles.iter().any(|c| c == &s.topic))
            };
            let mut ordre: Vec<(bool, &crate::sujets::Sujet)> = Vec::new();
            for s in sv.iter() {
                if attache(s) {
                    continue;
                }
                ordre.push((false, s));
                for e in sv
                    .iter()
                    .filter(|e| s.sous_cibles.iter().any(|c| c == &e.topic))
                {
                    if e.topic != s.topic {
                        ordre.push((true, e));
                    }
                }
            }
            for (est_attache, s) in ordre.iter().take(sujet_n) {
                let td = if s.last_touch.is_empty() {
                    String::new()
                } else {
                    format!(" · {}", jour_j(today, &s.last_touch))
                };
                if *est_attache {
                    lines.push(format!(
                        "  ↳ {} · {}{} — {}",
                        s.topic,
                        s.title,
                        td,
                        coupe(&s.prochain_pas, cap)
                    ));
                } else {
                    let detail = if s.cible.is_empty() {
                        coupe(&s.prochain_pas, cap)
                    } else {
                        format!(
                            "cible : {} · prochain pas : {}",
                            coupe(&s.cible, cap),
                            coupe(&s.prochain_pas, cap)
                        )
                    };
                    lines.push(format!("- {} · {}{} — {}", s.topic, s.title, td, detail));
                }
            }
        } else {
            if groupes.is_empty() {
                lines.push("- (aucun fait vivant)".to_string());
            }
            for (nom, fs) in groupes.iter().take(sujet_n) {
                let f = fs[0];
                lines.push(format!(
                    "- {nom} : {} · {} faits · {} [{}]",
                    jour_j(today, &f.valide_du),
                    fs.len(),
                    coupe(&f.texte, cap),
                    f.id
                ));
            }
        }
        lines.push("## LE LEVIER — REPÈRES DE TEMPS".to_string());
        for (nom, fs) in groupes.iter().take(sujet_n) {
            let dernier = &fs[0];
            let premier = fs[fs.len() - 1];
            let remp = if !dernier.remplace.is_empty() {
                st.facts
                    .iter()
                    .find(|f| f.id == dernier.remplace)
                    .map(|o| format!(" · ⟵ « {} » ({})", coupe(&o.texte, cap), o.valide_du))
                    .unwrap_or_default()
            } else {
                String::new()
            };
            let nc = fs.iter().filter(|f| !f.contestations.is_empty()).count();
            let flag_c = if nc > 0 {
                format!(" · ⚠ {} contesté(s)", nc)
            } else {
                String::new()
            };
            lines.push(format!(
                "- {nom} : dernier {} ({}, {}){} · premier {} « {} » [{}] · {} faits{}",
                dernier.valide_du,
                jour_j(today, &dernier.valide_du),
                jour_n(&dernier.valide_du),
                remp,
                premier.valide_du,
                coupe(&premier.texte, cap),
                premier.id,
                fs.len(),
                flag_c
            ));
        }
        if groupes.is_empty() && !sujets_vault.is_empty() {
            let mut sv: Vec<&crate::sujets::Sujet> = sujets_vault
                .iter()
                .filter(|s| !s.last_touch.is_empty())
                .collect();
            sv.sort_by(|a, b| b.last_touch.cmp(&a.last_touch));
            for s in sv.iter().take(sujet_n) {
                lines.push(format!(
                    "- {} : dernier {} ({}) · 0 fait",
                    s.topic,
                    s.last_touch,
                    jour_j(today, &s.last_touch)
                ));
            }
        }
        lines.push("## VOIX FINE — DERNIERS FAITS".to_string());
        for f in recents.iter().take(voix_n) {
            let niv = if f.preuve == crate::facts::Preuve::Etabli {
                String::new()
            } else {
                format!(" ({})", f.preuve.libelle())
            };
            let ty = if f.r#type.as_str() == "fait" {
                String::new()
            } else {
                format!(" ({})", f.r#type.as_str())
            };
            let cc = if f.contestations.is_empty() {
                String::new()
            } else {
                " ⚠ contesté".to_string()
            };
            lines.push(format!(
                "- [{}] ({}, {}) {} [{}]{}{}{}",
                f.valide_du,
                jour_j(today, &f.valide_du),
                jour_n(&f.valide_du),
                coupe(&f.texte, cap.max(120)),
                f.id,
                niv,
                ty,
                cc
            ));
        }
        if ancres_n > 0 {
            let ancres: Vec<&crate::facts::Fact> = recents
                .iter()
                .copied()
                .filter(|f| f.texte.chars().count() > cap.max(120))
                .take(ancres_n)
                .collect();
            if !ancres.is_empty() {
                lines.push("## ANCRES — TEXTE INTÉGRAL".to_string());
                for f in ancres {
                    lines.push(format!(
                        "- [{}] ({}) {} [{}]",
                        f.valide_du,
                        jour_j(today, &f.valide_du),
                        f.texte.trim().replace('\n', " "),
                        f.id
                    ));
                }
            }
        }
        lines.push("## PROTOCOLE — DEUX PASSES".to_string());
        lines.push("1) Écris le TABLEAU DE PREUVES : une ligne par mention — date | citation | valeur | statut. Recopie la valeur EXACTE (nombre, montant, heure, nom, rang) sans la résumer ; pour une liste numérotée note le rang et le texte de l'entrée ; pour un écart note les deux dates.".to_string());
        lines.push("2) Réponds du tableau seul : compte les lignes (une occurrence par ligne, ne double pas) ; la date la plus récente gagne ; écart = j2 − j1 ; somme = addition des montants ; heure = départ + durée ; ordre = tri par date ; si aucune ligne ne porte la réponse, dis « information not provided » et n'invente rien.".to_string());
        let text = lines.join("\n");
        let tokens = est_tokens(&text);
        if tokens <= budget {
            let refs = st
                .facts
                .iter()
                .filter(|f| f.statut == Statut::Vive && text.contains(&f.id))
                .map(|f| f.id.clone())
                .collect();
            return Wake { text, tokens, refs };
        }
        // Shrink: VOIX first, then the number of topics (we prefer dropping a whole topic
        // rather than truncating everyone's text), then the truncation, then ANCRES.
        if voix_n > 1 {
            voix_n -= 1;
        } else if sujet_n > 2 {
            sujet_n -= 1;
        } else if cap > 60 {
            cap -= 30;
        } else if ancres_n > 0 {
            ancres_n -= 1;
        } else {
            // last resort: hard cut at the budget, the truncated last line already carries its ref.
            let max_chars = budget * CHARS_PAR_TOKEN;
            let t: String = text.chars().take(max_chars.saturating_sub(1)).collect();
            let text2 = format!("{}…", t.trim_end());
            let tokens2 = est_tokens(&text2);
            let refs = st
                .facts
                .iter()
                .filter(|f| f.statut == Statut::Vive && text2.contains(&f.id))
                .map(|f| f.id.clone())
                .collect();
            return Wake {
                text: text2,
                tokens: tokens2,
                refs,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::{create, Facts, NewFact};
    use crate::journal::Journal;

    fn tmp_journal(tag: &str) -> Journal {
        let dir = std::env::temp_dir().join(format!(
            "anima-wake-{}-{}-{}",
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

    fn add(j: &Journal, sujet: &str, texte: &str, date: &str) -> String {
        let n = NewFact {
            sujet: sujet.into(),
            texte: texte.into(),
            valide_du: date.into(),
            ..Default::default()
        };
        create(j, &n).unwrap().0
    }

    #[test]
    fn juge_v2_matches_real_classes() {
        assert_eq!(juge(0, 0), Palier::S); // ChronoLex
        assert_eq!(juge(2, 2), Palier::L); // Bf3 Inves'Tools
        assert_eq!(juge(1, 2), Palier::M); // Généalogie
        assert_eq!(budget_de(Palier::S), 450);
        assert_eq!(budget_de(Palier::M), 550);
        assert_eq!(budget_de(Palier::L), 700);
    }

    #[test]
    fn wake_montre_le_remplacement() {
        let j = tmp_journal("remplace");
        let a = add(
            &j,
            "anima",
            "Les widgets sont sans animation.",
            "2026-12-21",
        );
        let n = NewFact {
            sujet: "anima".into(),
            texte: "Finalement les widgets sont avec animation.".into(),
            valide_du: "2026-12-22".into(),
            remplace: a.clone(),
            ..Default::default()
        };
        create(&j, &n).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let w = build(&st, "2026-12-22", 450, None);
        assert!(w.text.contains("⟵"), "{}", w.text);
        assert!(w.text.contains("sans animation"), "{}", w.text);
    }

    #[test]
    fn wake_contains_three_sections_and_refs() {
        let j = tmp_journal("sections");
        let a = add(
            &j,
            "anima",
            "Le wake est composé de THEME, LEVIER et VOIX.",
            "2026-12-22",
        );
        let b = add(
            &j,
            "bf3",
            "Les widgets Bf3 sont sans animation.",
            "2026-12-21",
        );
        let st = Facts::from_events(&j.read_all().unwrap());
        let w = build(&st, "2026-12-22", 450, Some("ANIMA — identité"));
        assert!(w.text.contains("## THEME — SUJETS ACTIFS"));
        assert!(w.text.contains("## LE LEVIER — REPÈRES DE TEMPS"));
        assert!(w.text.contains("## VOIX FINE — DERNIERS FAITS"));
        assert!(w.text.contains(&a) && w.text.contains(&b));
        assert!(w.tokens <= 450, "tokens={}", w.tokens);
        assert_eq!(w.refs.len(), 2);
    }

    #[test]
    fn wake_never_serves_supplanted() {
        let j = tmp_journal("suppl");
        let old = add(
            &j,
            "demo",
            "Le déploiement est le 15 janvier.",
            "2026-12-01",
        );
        let n = NewFact {
            sujet: "demo".into(),
            texte: "Le déploiement est reporté au 22 janvier.".into(),
            valide_du: "2026-12-22".into(),
            remplace: old.clone(),
            ..Default::default()
        };
        let (new, _) = create(&j, &n).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let w = build(&st, "2026-12-22", 450, None);
        assert!(w.text.contains(&new));
        assert!(!w.text.contains(&old));
    }

    #[test]
    fn wake_respects_budget_with_many_facts() {
        let j = tmp_journal("budget");
        for i in 0..30 {
            add(
                &j,
                &format!("sujet-{}", i % 6),
                &format!("Un fait assez long numéro {i} qui raconte quelque chose d'important sur le sujet concerné avec des détails."),
                "2026-12-22",
            );
        }
        let st = Facts::from_events(&j.read_all().unwrap());
        let w = build(&st, "2026-12-22", 450, None);
        assert!(w.tokens <= 450, "tokens={} ", w.tokens);
        assert!(!w.refs.is_empty());
        for r in &w.refs {
            assert!(w.text.contains(r));
        }
    }

    #[test]
    fn wake_rattache_sous_cible_a_son_parent() {
        let j = tmp_journal("hier");
        add(&j, "anima-memoire", "Le fait du parent.", "2026-12-22");
        add(&j, "anima-reflexion", "Le fait de l'enfant.", "2026-12-22");
        let st = Facts::from_events(&j.read_all().unwrap());
        let mut parent = crate::sujets::Sujet {
            topic: "anima-memoire".into(),
            title: "ANIMA".into(),
            status: "actif".into(),
            last_touch: "2026-12-23".into(),
            ..Default::default()
        };
        parent.sous_cibles = vec!["anima-reflexion".into()];
        let enfant = crate::sujets::Sujet {
            topic: "anima-reflexion".into(),
            title: "Réflexion".into(),
            status: "actif".into(),
            last_touch: "2026-12-23".into(),
            ..Default::default()
        };
        let w = build_sujets(&st, &[parent, enfant], "2026-12-23", 450, None);
        assert!(w.text.contains("  ↳ anima-reflexion"), "{}", w.text);
        assert!(w.text.find("anima-memoire").unwrap() < w.text.find("anima-reflexion").unwrap());
    }

    #[test]
    fn wake_ancres_texte_integral_et_jours() {
        let j = tmp_journal("ancres");
        let long = "Décision détaillée qui dépasse la coupe de 150 caractères et qui doit être servie en entier dans la section ANCRES pour être comprise, avec ses dates et son contexte complet : elle explique pourquoi la troncature perdait le sens.".to_string();
        assert!(long.chars().count() > 150);
        let id = add(&j, "anima", &long, "2026-12-22");
        let st = Facts::from_events(&j.read_all().unwrap());
        let w = build(&st, "2026-12-23", 450, None);
        assert!(w.text.contains("## ANCRES — TEXTE INTÉGRAL"), "{}", w.text);
        assert!(w.text.contains(&long), "texte intégral attendu dans ANCRES");
        assert!(w.text.contains("(J-1)"), "J-N attendu sur VOIX FINE");
        assert!(w.text.contains(&id));
        assert!(w.tokens <= 450, "tokens={}", w.tokens);
    }

    #[test]
    fn days_counter_works() {
        assert_eq!(jour_j("2026-12-22", "2026-12-22"), "J-0");
        assert_eq!(jour_j("2026-12-22", "2026-12-19"), "J-3");
    }

    #[test]
    fn wake_dit_dou_vient_le_sujet() {
        let j = tmp_journal("janus");
        let a = add(
            &j,
            "anima",
            "Le fait fondateur : la cible est la mémoire vivante.",
            "2026-12-20",
        );
        add(&j, "anima", "Le fait récent.", "2026-12-22");
        let st = Facts::from_events(&j.read_all().unwrap());
        let w = build(&st, "2026-12-22", 450, None);
        assert!(w.text.contains("premier 2026-12-20 «"), "{}", w.text);
        assert!(w.text.contains("Le fait fondateur"), "{}", w.text);
        assert!(w.text.contains(&a), "{}", w.text);
        assert!(w.tokens <= 450, "tokens={}", w.tokens);
    }

    #[test]
    fn wake_sert_toujours_le_contrat_meme_budget_serre() {
        let j = tmp_journal("contrat");
        let id = add(
            &j,
            "alpha",
            "Le contrat : jamais de sortie avant 2030",
            "2026-01-01",
        );
        for i in 0..30 {
            add(
                &j,
                &format!("suj{i:02}"),
                "Fait de remplissage pour saturer le budget du paquet",
                "2026-01-01",
            );
        }
        j.add(
            "fait_contrat",
            "A-2",
            Some(&id),
            None,
            None,
            serde_json::json!({"contractuel": true}),
        )
        .unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        assert!(
            st.get(&id).unwrap().contractuel,
            "le fait doit être marqué contractuel"
        );
        for budget in [120usize, 200, 400, 700] {
            let w = build(&st, "2026-12-25", budget, None);
            assert!(
                w.text.contains(&id),
                "budget {budget}: le contrat doit être servi — {}",
                w.text
            );
            assert!(
                w.text.contains("jamais de sortie avant 2030"),
                "budget {budget}: texte intégral attendu"
            );
            assert!(w.refs.contains(&id));
        }
    }
}
