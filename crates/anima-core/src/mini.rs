//! Turn mini packet, micro-recall and topic matching.
//!
//! Simplified (zero-LLM) port of `topic_mini_packet`, `micro_rappel` and
//! `match_topics_gated` from the anima-memory plugin.

use crate::capture::mots;
use crate::facts::{Facts, Statut};
use crate::sujets::{self, Sujet};
use std::collections::HashSet;

fn jour_j(today: &str, date: &str) -> Option<i64> {
    let d = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
    Some((d(today)? - d(date)?).num_days())
}

fn coupe_phrase(s: &str, max: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= max {
        return s;
    }
    let head: String = s.chars().take(max).collect();
    if let Some(i) = head.rfind(['.', ';', ',', ' ']) {
        format!("{} …", head[..i].trim_end())
    } else {
        format!("{}…", head.trim_end())
    }
}

/// Full text of a topic for matching.
fn plein(s: &Sujet) -> String {
    format!("{} {} {} {}", s.title, s.cible, s.intention, s.prochain_pas).to_lowercase()
}

/// Topics matched by IDF over the words of a text (descending).
pub fn match_topics(sujets: &[Sujet], texte: &str, max_n: usize) -> Vec<(f64, String)> {
    let ws = mots(texte);
    if ws.is_empty() || sujets.is_empty() {
        return Vec::new();
    }
    let uniq: Vec<String> = {
        let mut seen = HashSet::new();
        ws.into_iter().filter(|w| seen.insert(w.clone())).collect()
    };
    let n = sujets.len() as f64;
    let mut out: Vec<(f64, String)> = Vec::new();
    for s in sujets {
        let full = plein(s);
        let mut sc = 0.0;
        for w in &uniq {
            let c = full.matches(w.as_str()).count();
            if c > 0 {
                let df = sujets
                    .iter()
                    .filter(|x| plein(x).contains(w.as_str()))
                    .count()
                    .max(1) as f64;
                sc += (c.min(4) as f64) * (1.0 + n / df).ln();
            }
        }
        if sc > 0.0 {
            out.push((sc, s.topic.clone()));
        }
    }
    out.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    out.truncate(max_n);
    out
}

/// Topics matched above a threshold (equivalent of the gating).
pub fn match_topics_gated(
    sujets: &[Sujet],
    texte: &str,
    max_n: usize,
    seuil: f64,
) -> Vec<(f64, String)> {
    match_topics(sujets, texte, max_n)
        .into_iter()
        .filter(|(s, _)| *s >= seuil)
        .collect()
}

/// Micro-recall: today's date, hottest topics (most recently touched), overdue ones.
pub fn micro_rappel(sujets: &[Sujet], today: &str, max_n: usize) -> String {
    let mut chauds: Vec<&Sujet> = sujets.iter().filter(|s| !s.last_touch.is_empty()).collect();
    chauds.sort_by(|a, b| b.last_touch.cmp(&a.last_touch));
    let parts: Vec<String> = chauds
        .iter()
        .take(max_n)
        .filter_map(|s| jour_j(today, &s.last_touch).map(|j| format!("{} (J-{})", s.topic, j)))
        .collect();
    let mut out = format!(
        "Micro-rappel memoire : aujourd'hui {today} · chauds : {}",
        parts.join(", ")
    );
    let ech: Vec<String> = sujets
        .iter()
        .filter(|s| !s.echeance.is_empty() && s.echeance.as_str() <= today)
        .map(|s| format!("{} {}", s.topic, s.echeance))
        .collect();
    if !ech.is_empty() {
        out.push_str(&format!(" · échus : {}", ech.join("; ")));
    }
    out
}

/// Journal lines of a note (those starting with "- 20"), Observations section excluded.
pub fn lignes_journal(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut dans_obs = false;
    for l in body.lines() {
        let t = l.trim();
        if t.starts_with("## ") {
            dans_obs = t.to_lowercase().contains("observation");
            continue;
        }
        if dans_obs {
            continue;
        }
        if t.starts_with("- 20") {
            out.push(t.to_string());
        }
    }
    out
}

fn pertinence(ligne: &str, query: &str) -> f64 {
    let ql = query.to_lowercase();
    let qm: HashSet<String> = mots(query).into_iter().collect();
    let lm = ligne.to_lowercase();
    let mut sc = 0.0;
    for w in &qm {
        if lm.contains(w.as_str()) {
            sc += 1.0;
        }
    }
    // 6-character root (in chars, never bytes: slicing an accent would panic)
    for w in ql
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 6)
    {
        let racine: String = w.chars().take(6).collect();
        if lm.contains(&racine) {
            sc += 0.5;
        }
    }
    sc
}

/// Turn mini packet for a topic: header, target/intention, 2 journal lines, next step.
pub fn mini_paquet(
    sujets: &[Sujet],
    st: &Facts,
    topic: &str,
    query: &str,
    budget_tokens: usize,
) -> Option<String> {
    let s = sujets::get(sujets, topic)?;
    let maxc = (budget_tokens * 3).max(120);
    let note = sujets::lire_note(std::path::Path::new(&s.fichier))
        .map(|n| n.body)
        .unwrap_or_default();
    let journal = lignes_journal(&note);
    let mut out = format!(
        "[{}] {} ({})",
        s.topic,
        s.title,
        if s.status.is_empty() { "?" } else { &s.status }
    );
    if !s.cible.is_empty() {
        out.push_str(&format!("\nCible : {}", coupe_phrase(&s.cible, 110)));
    }
    if !s.intention.is_empty() {
        out.push_str(&format!(
            "\nIntention : {}",
            coupe_phrase(&s.intention, 150)
        ));
    }
    // Live facts of the topic (most recent first, 2 max)
    let mut faits: Vec<&crate::facts::Fact> = st
        .facts
        .iter()
        .filter(|f| f.sujet == topic && f.statut == Statut::Vive)
        .collect();
    faits.sort_by(|a, b| b.valide_du.cmp(&a.valide_du));
    // Journal lines: relevant if query, otherwise last + longest
    let mut choisis: Vec<usize> = Vec::new();
    if !journal.is_empty() {
        if !query.trim().is_empty() {
            let mut scores: Vec<(f64, usize)> = journal
                .iter()
                .enumerate()
                .map(|(i, l)| (pertinence(l, query), i))
                .collect();
            // à pertinence égale, la ligne la plus récente l'emporte
            scores.sort_by(|a, b| {
                b.0.partial_cmp(&a.0)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then(b.1.cmp(&a.1))
            });
            choisis = scores
                .into_iter()
                .filter(|(sc, _)| *sc > 0.0)
                .take(2)
                .map(|(_, i)| i)
                .collect();
            // la ligne la plus récente du sujet est toujours montrée : à budget serré,
            // le fait le plus récent l'emporte (elle remplace la moins pertinente des deux)
            let dernier = journal.len() - 1;
            if !choisis.is_empty() && !choisis.contains(&dernier) {
                if choisis.len() == 2 {
                    choisis.pop();
                }
                choisis.push(dernier);
            }
            choisis.sort();
        }
        if choisis.is_empty() {
            let dernier = journal.len() - 1;
            let chaud = journal
                .iter()
                .enumerate()
                .max_by_key(|(i, l)| (l.chars().count(), *i))
                .map(|(i, _)| i)
                .unwrap_or(dernier);
            choisis = vec![dernier];
            if chaud != dernier {
                choisis.push(chaud);
            }
            choisis.sort();
        }
    }
    for i in choisis {
        out.push_str(&format!("\n{}", coupe_phrase(&journal[i], 160)));
    }
    for f in faits.iter().take(2) {
        out.push_str(&format!(
            "\n- [{}] {} [{}]",
            f.valide_du,
            coupe_phrase(&f.texte, 140),
            f.id
        ));
    }
    if !s.prochain_pas.is_empty() {
        out.push_str(&format!(
            "\nProchain pas : {}",
            coupe_phrase(&s.prochain_pas, 140)
        ));
    }
    if out.chars().count() > maxc {
        let t: String = out.chars().take(maxc.saturating_sub(1)).collect();
        out = format!("{}…", t.trim_end());
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sujets_demo() -> Vec<Sujet> {
        vec![
            Sujet {
                topic: "bf3-app".into(),
                title: "Bf3 Inves'Tools — application".into(),
                status: "actif".into(),
                last_touch: "2026-12-22".into(),
                cible: "Un cockpit PEA fiable".into(),
                intention: "Porter les décisions".into(),
                prochain_pas: "Vérifier les widgets".into(),
                echeance: "2026-12-20".into(),
                ..Default::default()
            },
            Sujet {
                topic: "chronolex".into(),
                title: "ChronoLex".into(),
                status: "actif".into(),
                last_touch: "2026-12-19".into(),
                ..Default::default()
            },
        ]
    }

    #[test]
    fn match_topics_ranks_the_named_topic() {
        let s = sujets_demo();
        let r = match_topics(&s, "Le cockpit Bf3 tourne bien", 3);
        assert_eq!(r[0].1, "bf3-app");
        assert!(match_topics_gated(&s, "Le cockpit Bf3 tourne bien", 3, 1000.0).is_empty());
    }

    #[test]
    fn micro_rappel_lists_hot_and_due() {
        let s = sujets_demo();
        let r = micro_rappel(&s, "2026-12-22", 4);
        assert!(r.contains("bf3-app (J-0)"), "{r}");
        assert!(r.contains("chronolex (J-3)"), "{r}");
        assert!(r.contains("échus : bf3-app 2026-12-20"), "{r}");
    }

    #[test]
    fn pertinence_ne_panique_pas_sur_un_accent_coupe() {
        // « malgré » fait 6 caractères mais 7 octets : la racine de 6 doit se couper en chars.
        assert!(pertinence("malgré tout", "malgré") > 0.0);
    }

    #[test]
    fn mini_paquet_has_header_cible_and_next() {
        let s = sujets_demo();
        let st = Facts::from_events(&[]);
        let p = mini_paquet(&s, &st, "bf3-app", "les widgets", 160).unwrap();
        assert!(p.contains("[bf3-app] Bf3 Inves'Tools — application (actif)"));
        assert!(p.contains("Cible : Un cockpit PEA fiable"));
        assert!(p.contains("Prochain pas : Vérifier les widgets"));
        assert!(mini_paquet(&s, &st, "inconnu", "", 160).is_none());
    }
}
