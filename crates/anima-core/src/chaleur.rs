//! Heat, tiers, progress indicator and deadlines (zero-LLM port).
//!
//! Heat = trace strength × decay (7 d half-life), modulated by the journal's
//! emotional charge. Tiers: hot (<1 d) · fresh (≤3) · active (≤21) · dormant
//! (≤90) · cold. `voyant` indicator: green / yellow / red + reason (7 / 21 d thresholds).

use crate::sujets::{self, lire_note, Sujet};
use std::path::Path;

const HALF_LIFE: f64 = 7.0;

fn date_ok(s: &str) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()
}

pub fn age_days(date: &str, today: &str) -> Option<i64> {
    Some((date_ok(today)? - date_ok(date)?).num_days())
}

pub fn age_label(a: f64) -> String {
    if a < 1.0 {
        "aujourd'hui".to_string()
    } else if a == 1.0 {
        "hier".to_string()
    } else if a < 30.0 {
        format!("il y a {} j", a as i64)
    } else if a < 365.0 {
        format!("il y a {:.1} mois", a / 30.44)
    } else {
        format!("il y a {:.1} an(s)", a / 365.25)
    }
}

pub fn tier_of(last_touch: &str, today: &str) -> &'static str {
    let a = age_days(last_touch, today).unwrap_or(9999);
    if a < 1 {
        "chaud"
    } else if a <= 3 {
        "frais"
    } else if a <= 21 {
        "actif"
    } else if a <= 90 {
        "dormant"
    } else {
        "froid"
    }
}

pub fn tier_icone(tier: &str) -> &'static str {
    match tier {
        "chaud" => "🔥",
        "frais" => "🌤",
        "actif" => "🟢",
        "dormant" => "🌙",
        _ => "🧊",
    }
}

pub fn trace_strength(touches: u32, recalls: u32) -> f64 {
    let base = 1.0 + (1.0f64).min(((touches.max(1) as f64 + 1.0).ln()) / 3.0);
    base + 1.5f64.min((recalls as f64 + 1.0).ln() / 2.5)
}

/// Heat: trace strength × 0.5^(age/half-life), with consolidation of spaced recalls.
pub fn heat_of(
    last_touch: &str,
    touches: u32,
    recalls: u32,
    last_recall: &str,
    gaps: &[f64],
    today: &str,
) -> f64 {
    let mut strongest = last_touch;
    if let Some(dr) = date_ok(last_recall) {
        if date_ok(last_touch).map(|dl| dr >= dl).unwrap_or(true) {
            strongest = last_recall;
        }
    }
    let a = age_days(strongest, today).unwrap_or(0) as f64;
    let mut hl = HALF_LIFE;
    for g in gaps {
        if *g >= 1.0 {
            let r = 0.5f64.powf(*g / hl);
            hl = (HALF_LIFE * 2.5).min(hl * (1.0 + 0.6 * (1.0 - r)));
        }
    }
    trace_strength(touches, recalls) * 0.5f64.powf(a / hl)
}

/// Max emotional charge of a topic (0..1), over the journal lines.
pub fn charge(body: &str) -> f64 {
    let pos = [
        "merci",
        "parfait",
        "super",
        "bien",
        "réussi",
        "gagné",
        "validé",
        "bravo",
        "content",
        "excellent",
        "succès",
        "résolu",
        "juste",
    ];
    let neg = [
        "faux",
        "erreur",
        "échec",
        "raté",
        "perdu",
        "non",
        "contredit",
        "bug",
        "cassé",
        "panne",
        "grave",
        "danger",
        "problème",
        "blocage",
        "refusée",
        "refusé",
    ];
    let urg = [
        "urgent",
        "maintenant",
        "vite",
        "immédiatement",
        "deadline",
        "échéance",
        "aujourd'hui",
    ];
    let stake = [
        "euros", "santé", "médecin", "juge", "tribunal", "avocat", "impôt", "amende", "contrat",
        "salaire", "retraite",
    ];
    let mut best: f64 = 0.0;
    for l in body.lines() {
        let l = l.trim();
        if !l.starts_with("- 20") {
            continue;
        }
        let low = l.to_lowercase();
        let ws: Vec<&str> = low
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| !w.is_empty())
            .collect();
        let cnt = |tab: &[&str]| ws.iter().filter(|w| tab.contains(&**w)).count() as f64;
        let val = ((cnt(&pos) + cnt(&neg)) / 2.0).min(1.0);
        let letters = l.chars().filter(|c| c.is_alphabetic()).count().max(1) as f64;
        let caps = l.chars().filter(|c| c.is_uppercase()).count() as f64 / letters;
        let marks = (l.chars().filter(|c| *c == '!' || *c == '?').count() as f64).min(3.0);
        let ev = (0.15 * marks + 0.7 * caps + 0.2 * cnt(&urg).min(2.0)).min(1.0);
        let en = (0.2 * cnt(&stake)
            + if low.contains('€') || low.contains("euros") {
                0.4
            } else {
                0.0
            })
        .min(1.0);
        best = best.max(val).max(0.5 * ev + 0.3 * en).min(1.0);
    }
    (best * 100.0).round() / 100.0
}

fn nb_contacts(s: &Sujet) -> u32 {
    let body = lire_note(Path::new(&s.fichier))
        .map(|n| n.body)
        .unwrap_or_default();
    let n = body
        .lines()
        .filter(|l| l.trim().starts_with("- 20"))
        .count() as u32;
    n.max(1)
}

/// Heat of a topic (touches = journal lines, recalls not tracked here).
pub fn chaleur_sujet(s: &Sujet, today: &str) -> f64 {
    let body = lire_note(Path::new(&s.fichier))
        .map(|n| n.body)
        .unwrap_or_default();
    let h = heat_of(
        &s.last_touch,
        nb_contacts(s).max(
            body.lines()
                .filter(|l| l.trim().starts_with("- 20"))
                .count() as u32,
        ),
        0,
        "",
        &[],
        today,
    );
    (h * (1.0 + 0.3 * charge(&body)) * 1000.0).round() / 1000.0
}

/// Past-due or upcoming deadlines (≤ horizon days), sorted by date.
pub fn echeances_dues(
    sujets: &[Sujet],
    today: &str,
    horizon_days: i64,
) -> Vec<(String, String, String, i64)> {
    let Some(d0) = date_ok(today) else {
        return Vec::new();
    };
    let lim = d0 + chrono::Duration::days(horizon_days.max(0));
    let mut out: Vec<(String, String, String, i64)> = Vec::new();
    for s in sujets {
        let e = s.echeance.trim().chars().take(10).collect::<String>();
        let Some(de) = date_ok(&e) else { continue };
        if de <= lim {
            out.push((
                s.topic.clone(),
                s.title.clone(),
                e.clone(),
                (de - d0).num_days(),
            ));
        }
    }
    out.sort_by(|a, b| a.2.cmp(&b.2));
    out
}

/// Progress indicator: (colour, reason).
pub fn voyant(sujets: &[Sujet], topic: &str, today: &str) -> (String, String) {
    let Some(t) = sujets::get(sujets, topic) else {
        return ("inconnu".to_string(), "sujet inconnu".to_string());
    };
    // cible_etat is not in Sujet (out of scope for now) → "ouverte" by default
    let jr = if t.echeance.is_empty() {
        None
    } else {
        date_ok(&t.echeance).and_then(|de| date_ok(today).map(|d0| (de - d0).num_days()))
    };
    // age = days since last_touch
    let fr = if t.last_touch.is_empty() {
        0
    } else {
        age_days(&t.last_touch, today).unwrap_or(0)
    };
    if let Some(j) = jr {
        if j < 0 {
            return ("rouge".to_string(), format!("echeance depassee ({} j)", -j));
        }
    }
    if fr > 21 {
        return ("rouge".to_string(), format!("fraicheur {fr} j"));
    }
    if let Some(j) = jr {
        if j <= 7 {
            return ("jaune".to_string(), format!("echeance dans {j} j"));
        }
    }
    if fr >= 7 {
        return ("jaune".to_string(), format!("fraicheur {fr} j"));
    }
    ("vert".to_string(), format!("fait recent ({fr} j)"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ages_and_tiers() {
        assert_eq!(age_days("2026-12-22", "2026-12-22"), Some(0));
        assert_eq!(age_days("2026-12-20", "2026-12-22"), Some(2));
        assert_eq!(age_label(0.0), "aujourd'hui");
        assert_eq!(age_label(1.0), "hier");
        assert_eq!(age_label(5.0), "il y a 5 j");
        assert_eq!(tier_of("2026-12-22", "2026-12-22"), "chaud");
        assert_eq!(tier_of("2026-12-20", "2026-12-22"), "frais");
        assert_eq!(tier_of("2026-12-10", "2026-12-22"), "actif");
        assert_eq!(tier_of("2026-10-10", "2026-12-22"), "dormant");
        assert_eq!(tier_of("2025-01-01", "2026-12-22"), "froid");
    }

    #[test]
    fn heat_decays_with_age() {
        let h0 = heat_of("2026-12-22", 1, 0, "", &[], "2026-12-22");
        let h7 = heat_of("2026-12-15", 1, 0, "", &[], "2026-12-22");
        assert!(h0 > h7, "{h0} {h7}");
        assert!((h7 / h0 - 0.5).abs() < 0.02, "{h0} {h7}"); // a 7 d half-life divides by 2
        let h2 = heat_of("2026-12-22", 3, 0, "", &[], "2026-12-22");
        assert!(h2 > h0);
    }

    #[test]
    fn charge_detects_emotion() {
        assert!(charge("## Journal\n- 2026-12-22 — ERREUR grave, problème bloquant !!\n") > 0.5);
        assert_eq!(charge("## Journal\n- 2026-12-22 — contact calme\n"), 0.0);
    }

    #[test]
    fn echeances_and_voyant() {
        let s = vec![
            Sujet {
                topic: "a".into(),
                title: "A".into(),
                echeance: "2026-12-20".into(),
                last_touch: "2026-12-22".into(),
                ..Default::default()
            },
            Sujet {
                topic: "b".into(),
                title: "B".into(),
                echeance: "2026-12-28".into(),
                last_touch: "2026-12-22".into(),
                ..Default::default()
            },
            Sujet {
                topic: "c".into(),
                title: "C".into(),
                echeance: "2027-06-01".into(),
                last_touch: "2026-12-22".into(),
                ..Default::default()
            },
        ];
        let e = echeances_dues(&s, "2026-12-22", 7);
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].0, "a");
        assert_eq!(e[0].3, -2);
        assert_eq!(e[1].0, "b");
        let (c, r) = voyant(&s, "a", "2026-12-22");
        assert_eq!(c, "rouge");
        assert!(r.contains("depassee"));
        let (c2, r2) = voyant(&s, "b", "2026-12-22");
        assert_eq!(c2, "jaune");
        assert!(r2.contains("dans 6 j"));
    }
}
