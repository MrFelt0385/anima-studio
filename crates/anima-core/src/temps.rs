//! Temps — l'algèbre du temps : comprendre l'expression de date portée par une
//! question (français ou anglais) et la rendre en jours absolus.
//!
//! Convention, la seule qui soit sure et testable : aujourd'hui = 0, hier = −1,
//! avant-hier = −2, « il y a trois jours » = date du jour − 3.
//! 2026-12-26 − 3 = 2026-12-23. C'est l'arithmétique du calendrier, pas un
//! décompte inclusif : « en jours finis » ne sert qu'aux durées (du 23 au 26
//! inclus = 4 jours). Les changements de mois et d'année sont gérés par les
//! dates elles-mêmes (le 2 janvier − 3 = le 30 décembre).
//!
//! Tout est déterministe : `today` est toujours passé, aucune horloge cachée.

use chrono::{Datelike, Duration, NaiveDate};
use regex::Regex;
use std::sync::OnceLock;

/// Ce que le temps d'une question devient : une fenêtre, ou un ordinal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Quand {
    /// Fenêtre de jours absolus, bornes incluses.
    Fenetre { du: i64, au: i64 },
    /// « la dernière fois », « the last time »
    Derniere,
    /// « la première fois », « the first time »
    Premiere,
    /// Décalage depuis un repère (R, Reichenbach) nommé par du texte :
    /// « la veille de mon entretien » → delta −1, base « mon entretien ».
    Decalage { delta: i64, base: String },
    /// Ensemble périodique (TIMEX3 SET) : jours de la semaine, 0 = lundi … 6 = dimanche.
    Ensembles { jours: Vec<u32> },
}

impl Quand {
    /// Le jour appartient-il à la fenêtre ?
    pub fn contient(&self, j: i64) -> bool {
        match self {
            Quand::Fenetre { du, au } => j >= *du && j <= *au,
            _ => true,
        }
    }
    /// Largeur en jours (0 pour un jour, None pour un ordinal).
    pub fn largeur(&self) -> Option<i64> {
        match self {
            Quand::Fenetre { du, au } => Some(au - du + 1),
            _ => None,
        }
    }
}

/// Jour absolu (jours depuis le 1970-01-01) d'une date ISO `AAAA-MM-JJ`.
pub fn jour_iso(date: &str) -> Option<i64> {
    let d = NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d").ok()?;
    let e = NaiveDate::from_ymd_opt(1970, 1, 1)?;
    Some((d - e).num_days())
}

/// Date ISO d'un jour absolu.
pub fn date_iso(j: i64) -> Option<String> {
    let e = NaiveDate::from_ymd_opt(1970, 1, 1)?;
    let d = e.checked_add_signed(Duration::days(j))?;
    Some(format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day()))
}

/// Comprend l'expression de date d'une question. `today` (AAAA-MM-JJ) est la
/// référence ; sans lui, rien n'est deviné.
pub fn comprendre(question: &str, today: &str) -> Option<Quand> {
    let t = jour_iso(today)?;
    let q = normalise(question);
    let r = regles();

    // Les ordinaux d'abord : « la dernière fois que … en mai » porte sur la
    // dernière occurrence, pas sur le mois.
    if r.derniere.is_match(&q) {
        return Some(Quand::Derniere);
    }
    if r.premiere.is_match(&q) {
        return Some(Quand::Premiere);
    }

    // 1. Fenêtres explicites : entre X et Y, du X au Y, from X to Y.
    if let Some(w) = fenetre_explicite(&q, t) {
        return Some(w);
    }

    // « before today » / « avant aujourd'hui » : une borne sur le passé, pas le jour même.
    if r.avant_today.is_match(&q) {
        return Some(Quand::Fenetre {
            du: EPOQUE_LOIN,
            au: t - 1,
        });
    }

    // 2. Relatives de base : aujourd'hui, hier, avant-hier, demain.
    if let Some(w) = relative_jour(&q, t) {
        return Some(w);
    }

    // 2 ter. Temps de référence (Reichenbach) : la veille de X, le lendemain de X,
    // the day before X — un décalage depuis la date de X, pas depuis aujourd'hui.
    if let Some(w) = reference(&q, t) {
        return Some(w);
    }

    // 2 quater. Jours de semaine relatifs : lundi dernier, vendredi prochain, last Friday.
    if let Some(w) = jour_relatif(&q, t) {
        return Some(w);
    }

    // 2 bis. Ancrages : depuis le X, avant le X, après le X.
    if let Some(c) = r.depuis_n.captures(&q) {
        if let (Some(n), Some(u)) = (nombre(&c[1]), Some(c[2].to_string())) {
            let d = decaler(t, n, &u);
            return Some(Quand::Fenetre { du: d, au: t });
        }
    }
    if let Some(c) = r.depuis.captures(&q) {
        if let Some((d, _)) = span_tout(&c[1], t) {
            return Some(Quand::Fenetre { du: d, au: t });
        }
    }
    if let Some(c) = r.avant.captures(&q) {
        if let Some((d, _)) = span_tout(&c[1], t) {
            return Some(Quand::Fenetre {
                du: EPOQUE_LOIN,
                au: d - 1,
            });
        }
    }
    if let Some(c) = r.apres.captures(&q) {
        if let Some((_, a)) = span_tout(&c[1], t) {
            return Some(Quand::Fenetre { du: a + 1, au: t });
        }
    }

    // 3. Relatives : il y a N jours, N days ago, dans N jours.
    if let Some(c) = r.ilya.captures(&q) {
        if let Some(n) = nombre(&c[1]) {
            let j = decaler(t, n, &c[2].to_lowercase());
            return Some(Quand::Fenetre { du: j, au: j });
        }
    }
    if let Some(c) = r.ago.captures(&q) {
        if let Some(n) = nombre(&c[1]) {
            let j = decaler(t, n, &c[2].to_lowercase());
            return Some(Quand::Fenetre { du: j, au: j });
        }
    }
    if let Some(c) = r.dans.captures(&q) {
        if let Some(n) = nombre(&c[1]) {
            let j = decaler(t, -n, &c[2].to_lowercase());
            return Some(Quand::Fenetre { du: j, au: j });
        }
    }
    if let Some((d, a)) = span_relatif(&q, t) {
        return Some(Quand::Fenetre { du: d, au: a });
    }

    // 4. Absolues : 2025-05-20, le 3 mai 2025, mai 2025, en 2024.
    if let Some((d, a)) = span_absolu(&q, t) {
        return Some(Quand::Fenetre { du: d, au: a });
    }

    // 5. Ensembles (TIMEX3 SET) : tous les lundis, chaque mardi, en semaine.
    if let Some(w) = ensemble(&q) {
        return Some(w);
    }

    None
}

/// Numéro d'un jour de semaine : 0 = lundi … 6 = dimanche.
fn num_jour(mot: &str) -> Option<u32> {
    Some(match mot {
        "lundi" | "monday" => 0,
        "mardi" | "tuesday" => 1,
        "mercredi" | "wednesday" => 2,
        "jeudi" | "thursday" => 3,
        "vendredi" | "friday" => 4,
        "samedi" | "saturday" => 5,
        "dimanche" | "sunday" => 6,
        _ => return None,
    })
}

/// Jour de semaine d'un jour absolu (le 1970-01-01, j0, était un jeudi).
fn jour_sem(t: i64) -> u32 {
    (t + 3).rem_euclid(7) as u32
}

/// Jours de semaine relatifs : « lundi dernier », « vendredi prochain »,
/// « last Friday », « next Monday », « this Monday ».
fn jour_relatif(q: &str, t: i64) -> Option<Quand> {
    let r = regles();
    let (num, sens): (u32, i64) = if let Some(c) = r.jour_rel.captures(q) {
        let n = num_jour(&c[1].to_lowercase())?;
        let d = c[2].to_lowercase();
        let sens = if d.starts_with("prochain") || d.starts_with("suivant") {
            1
        } else if d == "dernier" || d == "dernière" || d == "derniere" || d.starts_with("pass") {
            -1
        } else {
            return None;
        };
        (n, sens)
    } else if let Some(c) = r.en_jour_rel.captures(q) {
        let n = num_jour(&c[2].to_lowercase())?;
        let sens = match &c[1] {
            "last" => -1,
            "next" => 1,
            "this" => 0,
            _ => return None,
        };
        (n, sens)
    } else {
        return None;
    };
    let w = jour_sem(t) as i64;
    let j = match sens {
        -1 => {
            let mut d = (w - num as i64).rem_euclid(7);
            if d == 0 {
                d = 7;
            }
            t - d
        }
        1 => {
            let mut d = (num as i64 - w).rem_euclid(7);
            if d == 0 {
                d = 7;
            }
            t + d
        }
        _ => t - w + num as i64,
    };
    Some(Quand::Fenetre { du: j, au: j })
}

/// Ensembles périodiques (TIMEX3 SET) : un jour de semaine désigné par un quantificateur.
fn ensemble(q: &str) -> Option<Quand> {
    if let Some(c) = regles().ensemble.captures(q) {
        let mot = c[1].to_lowercase();
        let num = match mot.as_str() {
            "lundi" | "monday" => 0,
            "mardi" | "tuesday" => 1,
            "mercredi" | "wednesday" => 2,
            "jeudi" | "thursday" => 3,
            "vendredi" | "friday" => 4,
            "samedi" | "saturday" => 5,
            "dimanche" | "sunday" => 6,
            _ => return None,
        };
        return Some(Quand::Ensembles { jours: vec![num] });
    }
    if q.contains("en semaine") || q.contains("days of the week") || q.contains("weekdays") {
        return Some(Quand::Ensembles {
            jours: vec![0, 1, 2, 3, 4],
        });
    }
    None
}

/// Bornes basses pratiques pour « avant le X » (année 1).
const EPOQUE_LOIN: i64 = -719000;

/// « plus rien à comparer » : la normalisation de la question.
fn normalise(s: &str) -> String {
    let s = s.to_lowercase();
    let s = s
        .replace(['’', 'ʼ', '`'], "'")
        .replace(['–', '—', '−'], "-");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

struct R {
    derniere: Regex,
    premiere: Regex,
    entre: Regex,
    du_au: Regex,
    depuis_n: Regex,
    depuis: Regex,
    avant: Regex,
    apres: Regex,
    ilya: Regex,
    ago: Regex,
    dans: Regex,
    aujourdhui: Regex,
    hier: Regex,
    avant_hier: Regex,
    demain: Regex,
    semaine_derniere: Regex,
    mois_dernier: Regex,
    annee_derniere: Regex,
    cette_semaine: Regex,
    ce_mois: Regex,
    cette_annee: Regex,
    iso: Regex,
    dmy: Regex,
    jour_mois: Regex,
    mois_jour: Regex,
    mois_an: Regex,
    annee: Regex,
    veille: Regex,
    lendemain: Regex,
    jour_avant: Regex,
    jour_apres: Regex,
    day_before_after: Regex,
    ensemble: Regex,
    avant_today: Regex,
    jour_rel: Regex,
    en_jour_rel: Regex,
    passes: Regex,
    week_end: Regex,
}

const MOIS_MOT: &str = "janvier|janv|january|jan|février|fevrier|february|feb|mars|march|avril|avr|april|mai|may|juin|june|juillet|juil|july|août|aout|august|aug|septembre|sept|september|sep|octobre|oct|october|novembre|nov|november|décembre|decembre|dec|december|déc";

fn regles() -> &'static R {
    static R: OnceLock<R> = OnceLock::new();
    R.get_or_init(|| {
        let mois = format!("(?:{MOIS_MOT})");
        R {
            derniere: Regex::new(r"\b(?:la dernière fois|the last time|most recently|le plus récent|le plus recent)\b").expect("regex constante"),
            premiere: Regex::new(r"\b(?:la première fois|la premiere fois|the first time)\b").expect("regex constante"),
            entre: Regex::new(r"\b(?:entre|between)\s+(.+?)\s+(?:et|and)\s+(.+?)(?:[.?!,;]|$)").expect("regex constante"),
            du_au: Regex::new(r"\b(?:du|from|de)\s+(.+?)\s+(?:au|to|à|a)\s+(.+?)(?:[.?!,;]|$)").expect("regex constante"),
            depuis_n: Regex::new(r"\bdepuis\s+(\d+|[a-zà-ÿ]+)\s+(jours?|semaines?|mois|ans?|années?|annees?)\b").expect("regex constante"),
            depuis: Regex::new(r"\bdepuis\s+(.+)$").expect("regex constante"),
            avant: Regex::new(r"\b(?:avant le|avant la|before)\s+(.+)$").expect("regex constante"),
            apres: Regex::new(r"\b(?:après le|apres le|après la|apres la|after)\s+(.+)$").expect("regex constante"),
            ilya: Regex::new(r"\bil y a\s+(\d+|[a-zà-ÿ]+)\s+(jours?|semaines?|mois|ans?|années?|annees?)\b").expect("regex constante"),
            ago: Regex::new(r"\b(\d+|a\s+few|a\s+couple\s+of|a\s+couple|several|quelques|[a-z]+)\s+(days?|weeks?|months?|years?)\s+ago\b").expect("regex constante"),
            dans: Regex::new(r"\bdans\s+(\d+|[a-zà-ÿ]+)\s+(jours?|semaines?|mois|ans?|années?|annees?)\b").expect("regex constante"),
            // "in 3 days" : l'anglais, borné pour ne pas prendre "in" de partout
            aujourdhui: Regex::new(r"\baujourd'?hui\b|\btoday\b").expect("regex constante"),
            hier: Regex::new(r"\bhier\b|\byesterday\b").expect("regex constante"),
            avant_hier: Regex::new(r"\bavant[- ]hier\b|\bthe day before yesterday\b").expect("regex constante"),
            demain: Regex::new(r"\bdemain\b|\btomorrow\b").expect("regex constante"),
            semaine_derniere: Regex::new(r"\b(?:la semaine dernière|la semaine derniere|last week|la semaine passée)\b").expect("regex constante"),
            mois_dernier: Regex::new(r"\b(?:le mois dernier|le mois passé|last month)\b").expect("regex constante"),
            annee_derniere: Regex::new(r"\b(?:l'an dernier|l'année dernière|l'annee derniere|last year)\b").expect("regex constante"),
            cette_semaine: Regex::new(r"\b(?:cette semaine|this week)\b").expect("regex constante"),
            ce_mois: Regex::new(r"\b(?:ce mois-ci|ce mois|this month)\b").expect("regex constante"),
            cette_annee: Regex::new(r"\b(?:cette année|cette annee|this year)\b").expect("regex constante"),
            iso: Regex::new(r"\b(\d{4})-(\d{2})-(\d{2})\b").expect("regex constante"),
            dmy: Regex::new(r"\b(\d{1,2})/(\d{1,2})/(\d{4})\b").expect("regex constante"),
            jour_mois: Regex::new(&format!(r"\b(\d{{1,2}})(?:er|ème|eme)?\s+({mois})\b(?:\s+(\d{{4}}))?")).expect("regex constante"),
            mois_jour: Regex::new(&format!(r"\b({mois})\s+(\d{{1,2}})(?:st|nd|rd|th)?\b(?:,?\s*(\d{{4}}))?")).expect("regex constante"),
            mois_an: Regex::new(&format!(r"\b({mois})\s+(\d{{4}})\b")).expect("regex constante"),
            annee: Regex::new(r"\b(1[89]\d{2}|20\d{2})\b").expect("regex constante"),
            veille: Regex::new(r"\bveille\s+(?:du|de la|des|de|d')\s*(.+)$").expect("regex constante"),
            lendemain: Regex::new(r"\blendemain\s+(?:du|de la|des|de|d')\s*(.+)$").expect("regex constante"),
            jour_avant: Regex::new(r"\b(?:le\s+)?jour\s+(?:avant|before)\s+(.+)$").expect("regex constante"),
            jour_apres: Regex::new(r"\b(?:le\s+)?jour\s+(?:après|apres|after)\s+(.+)$").expect("regex constante"),
            day_before_after: Regex::new(r"\b(?:the\s+)?day\s+(before|after)\s+(.+)$").expect("regex constante"),
            ensemble: Regex::new(r"\b(?:tous\s+les|toutes\s+les|chaque|every)\s+(lundi|mardi|mercredi|jeudi|vendredi|samedi|dimanche|monday|tuesday|wednesday|thursday|friday|saturday|sunday)s?\b").expect("regex constante"),
            avant_today: Regex::new(r"\b(?:avant|before)\s+(?:today|aujourd'hui|aujourdhui|now|maintenant)\b").expect("regex constante"),
            jour_rel: Regex::new(r"\b(lundi|mardi|mercredi|jeudi|vendredi|samedi|dimanche|monday|tuesday|wednesday|thursday|friday|saturday|sunday)\s+(dernier|dernière|derniere|passé|passée|passe|prochain|prochaine|suivant|suivante)\b").expect("regex constante"),
            en_jour_rel: Regex::new(r"\b(last|next|this)\s+(lundi|mardi|mercredi|jeudi|vendredi|samedi|dimanche|monday|tuesday|wednesday|thursday|friday|saturday|sunday)\b").expect("regex constante"),
            passes: Regex::new(r"\b(?:in\s+|during\s+|over\s+|within\s+)?(?:the\s+)?(?:past|last)\s+(?:(\d+|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|a\s+few|a\s+couple\s+of|several|deux|trois|quatre|cinq|six|sept|huit|neuf|dix)\s+)?(days?|weeks?|months?|years?)\b").expect("regex constante"),
            week_end: Regex::new(r"\b(?:the\s+|last\s+)?past\s+weekend\b|\blast\s+weekend\b|\ble\s+week-?end\s+dernier\b").expect("regex constante"),
        }
    })
}

/// Temps de référence (Reichenbach) : « la veille de X », « le lendemain de X »,
/// « the day before X ». Si X est une date, on calcule tout de suite ; sinon on
/// rend le repère (delta, base) au lecteur, qui trouvera la date de X.
fn reference(q: &str, t: i64) -> Option<Quand> {
    let r = regles();
    let (delta, base): (i64, String) = if let Some(c) = r.veille.captures(q) {
        (-1, c[1].to_string())
    } else if let Some(c) = r.lendemain.captures(q) {
        (1, c[1].to_string())
    } else if let Some(c) = r.jour_avant.captures(q) {
        (-1, c[1].to_string())
    } else if let Some(c) = r.jour_apres.captures(q) {
        (1, c[1].to_string())
    } else if let Some(c) = r.day_before_after.captures(q) {
        (if &c[1] == "before" { -1 } else { 1 }, c[2].to_string())
    } else {
        return None;
    };
    let base: String = base
        .trim()
        .trim_end_matches(['?', '.', '!', ',', ';'])
        .trim()
        .to_string();
    if base.is_empty() {
        return None;
    }
    // 1. La base est une date : « la veille du 3 mai 2025 » = le 2 mai 2025.
    if let Some((d, _)) = span_absolu_an(&base, annee_de(t)).or_else(|| span_relatif(&base, t)) {
        let j = d + delta;
        return Some(Quand::Fenetre { du: j, au: j });
    }
    // 2. La base est un événement : le lecteur résoudra sa date (R).
    Some(Quand::Decalage { delta, base })
}

fn fenetre_explicite(q: &str, t: i64) -> Option<Quand> {
    let r = regles();
    for re in [&r.entre, &r.du_au] {
        for c in re.captures_iter(q) {
            let (a, b) = (c[1].to_string(), c[2].to_string());
            let sa = span_tout(&a, t);
            let sb = span_tout(&b, t);
            if let (Some((d1, _)), Some((_, d2))) = (sa, sb) {
                if d1 <= d2 {
                    return Some(Quand::Fenetre { du: d1, au: d2 });
                }
            }
            // « du 3 mai au 10 mai 2025 » : la borne sans année prend celle de
            // l'autre (sinon « 3 mai » retombe sur l'année en cours).
            let an_a = annee_dans(&a).unwrap_or_else(|| annee_de(t));
            let an_b = annee_dans(&b).unwrap_or_else(|| annee_de(t));
            if let (Some((d1, _)), Some((_, d2))) =
                (span_absolu_an(&a, an_b), span_absolu_an(&b, an_a))
            {
                if d1 <= d2 {
                    return Some(Quand::Fenetre { du: d1, au: d2 });
                }
            }
        }
    }
    None
}

/// L'année écrite en toutes lettres dans une expression, s'il y en a une.
fn annee_dans(s: &str) -> Option<i32> {
    regles().annee.captures(s)?.get(1)?.as_str().parse().ok()
}

fn span_tout(s: &str, t: i64) -> Option<(i64, i64)> {
    span_relatif(s, t).or_else(|| span_absolu(s, t))
}

/// Les quatre relatives de base. Avant-hier avant hier (sinon « hier » gagne).
fn relative_jour(s: &str, t: i64) -> Option<Quand> {
    let r = regles();
    if r.avant_hier.is_match(s) {
        return Some(Quand::Fenetre {
            du: t - 2,
            au: t - 2,
        });
    }
    if r.hier.is_match(s) {
        return Some(Quand::Fenetre {
            du: t - 1,
            au: t - 1,
        });
    }
    if r.demain.is_match(s) {
        return Some(Quand::Fenetre {
            du: t + 1,
            au: t + 1,
        });
    }
    if r.aujourdhui.is_match(s) {
        return Some(Quand::Fenetre { du: t, au: t });
    }
    None
}

/// Les fenêtres civiles : semaine, mois, année (dernière ou en cours).
fn span_relatif(s: &str, t: i64) -> Option<(i64, i64)> {
    let r = regles();
    let s = s.trim();
    if r.semaine_derniere.is_match(s) {
        let lundi = lundi_de(t);
        return Some((lundi - 7, lundi - 1));
    }
    if r.cette_semaine.is_match(s) {
        return Some((lundi_de(t), t));
    }
    if r.mois_dernier.is_match(s) {
        // Fin du mois précédent = veille du 1er du mois courant.
        let (a, _) = mois_de(t);
        return Some((mois_de(a - 1).0, a - 1));
    }
    if r.ce_mois.is_match(s) {
        let (a, _) = mois_de(t);
        return Some((a, t));
    }
    if r.annee_derniere.is_match(s) {
        let y = annee_de(t) - 1;
        return Some((jour_de(y, 1, 1)?, jour_de(y, 12, 31)?));
    }
    if r.cette_annee.is_match(s) {
        return Some((jour_de(annee_de(t), 1, 1)?, t));
    }
    // « the past weekend », « last weekend » : le samedi-dimanche qui précède le lundi courant.
    if r.week_end.is_match(s) {
        let lundi = lundi_de(t);
        return Some((lundi - 2, lundi - 1));
    }
    // « in the past three months », « during the past month », « last two weeks » : N unités avant t, jusqu'à t.
    if let Some(c) = r.passes.captures(s) {
        let n = match c.get(1) {
            Some(x) => nombre(x.as_str().trim())?,
            None => 1,
        };
        return Some((decaler(t, n, &c[2]), t));
    }
    None
}

fn span_absolu(s: &str, t: i64) -> Option<(i64, i64)> {
    span_absolu_an(s, annee_de(t))
}

fn span_absolu_an(s: &str, an: i32) -> Option<(i64, i64)> {
    let r = regles();

    if let Some(c) = r.iso.captures(s) {
        let (y, m, d): (i32, u32, u32) =
            (c[1].parse().ok()?, c[2].parse().ok()?, c[3].parse().ok()?);
        if let Some(j) = jour_de(y, m, d) {
            return Some((j, j));
        }
    }
    if let Some(c) = r.dmy.captures(s) {
        let (d, m, y): (u32, u32, i32) =
            (c[1].parse().ok()?, c[2].parse().ok()?, c[3].parse().ok()?);
        if let Some(j) = jour_de(y, m, d) {
            return Some((j, j));
        }
    }
    // « le 3 mai 2025 », « 3 mai », « 1er mai 2025 »
    if let Some(c) = r.jour_mois.captures(s) {
        if let Some(m) = num_mois(&c[2]) {
            let d: u32 = c[1].parse().ok()?;
            let y: i32 = c.get(3).and_then(|x| x.as_str().parse().ok()).unwrap_or(an);
            if let Some(j) = jour_de(y, m, d) {
                return Some((j, j));
            }
        }
    }
    // « may 3, 2025 », « 3rd may 2025 » (via jour_mois ci-dessus)
    if let Some(c) = r.mois_jour.captures(s) {
        if let Some(m) = num_mois(&c[1]) {
            let d: u32 = c[2].parse().ok()?;
            let y: i32 = c.get(3).and_then(|x| x.as_str().parse().ok()).unwrap_or(an);
            if let Some(j) = jour_de(y, m, d) {
                return Some((j, j));
            }
        }
    }
    // « mai 2025 » → le mois
    if let Some(c) = r.mois_an.captures(s) {
        if let Some(m) = num_mois(&c[1]) {
            if let Ok(y) = c[2].parse::<i32>() {
                let (a, b) = mois_de_mois(y, m)?;
                return Some((a, b));
            }
        }
    }
    // « en 2024 » → l'année
    if let Some(c) = r.annee.captures(s) {
        if let Ok(y) = c[1].parse::<i32>() {
            return Some((jour_de(y, 1, 1)?, jour_de(y, 12, 31)?));
        }
    }
    None
}

// ---------------------------------------------------------------- outils

fn num_mois(s: &str) -> Option<u32> {
    Some(match s {
        "janvier" | "janv" | "january" | "jan" => 1,
        "février" | "fevrier" | "february" | "feb" => 2,
        "mars" | "march" => 3,
        "avril" | "avr" | "april" => 4,
        "mai" | "may" => 5,
        "juin" | "june" => 6,
        "juillet" | "juil" | "july" => 7,
        "août" | "aout" | "august" | "aug" => 8,
        "septembre" | "sept" | "september" | "sep" => 9,
        "octobre" | "oct" | "october" => 10,
        "novembre" | "nov" | "november" => 11,
        "décembre" | "decembre" | "dec" | "december" | "déc" => 12,
        _ => return None,
    })
}

fn nombre(s: &str) -> Option<i64> {
    if let Ok(n) = s.parse::<i64>() {
        return Some(n);
    }
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(match s.as_str() {
        "a couple" | "a couple of" => 2,
        "a few" | "several" | "quelques" => 3,
        "un" | "une" | "one" | "a" => 1,
        "deux" | "two" => 2,
        "trois" | "three" => 3,
        "quatre" | "four" => 4,
        "cinq" | "five" => 5,
        "six" => 6,
        "sept" | "seven" => 7,
        "huit" | "eight" => 8,
        "neuf" | "nine" => 9,
        "dix" | "ten" => 10,
        "onze" | "eleven" => 11,
        "douze" | "twelve" => 12,
        "quinze" | "fifteen" => 15,
        "vingt" | "twenty" => 20,
        "trente" | "thirty" => 30,
        _ => return None,
    })
}

/// Combien de jours pour N unités. Les mois et les années passent par le
/// calendrier (voir `reculer`) quand on soustrait ; ceci ne sert qu'aux
/// unités en jours.
/// Recule de `n` unités (n > 0 vers le passé, n < 0 vers le futur).
/// Les mois et les années sont de l'arithmétique calendaire (ISO 8601), pas
/// 30 jours par mois : le 1er avril − 2 mois = le 1er février.
fn decaler(t: i64, n: i64, u: &str) -> i64 {
    match u {
        "jour" | "jours" | "day" | "days" => t - n,
        "semaine" | "semaines" | "week" | "weeks" => t - n * 7,
        "mois" | "month" | "months" => decale_mois(t, n),
        "an" | "ans" | "année" | "années" | "annee" | "annees" | "year" | "years" => {
            decale_mois(t, n * 12)
        }
        _ => t - n,
    }
}

/// Décale de `n` mois calendaires, jour borné à la fin du mois d'arrivée
/// (le 31 janvier + 1 mois = le 28/29 février).
fn decale_mois(j: i64, n: i64) -> i64 {
    let Some(d) = date_de(j) else {
        return j - n * 30;
    };
    let total = d.year() as i64 * 12 + (d.month() as i64 - 1) - n;
    let y = total.div_euclid(12) as i32;
    let m = (total.rem_euclid(12) + 1) as u32;
    let jour = d.day().min(jours_du_mois(y, m));
    jour_de(y, m, jour).unwrap_or(j - n * 30)
}

fn jours_du_mois(y: i32, m: u32) -> u32 {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    match (jour_de(y, m, 1), jour_de(ny, nm, 1)) {
        (Some(a), Some(b)) => (b - a) as u32,
        _ => 30,
    }
}

fn annee_de(j: i64) -> i32 {
    date_de(j).map(|d| d.year()).unwrap_or(1970)
}

fn date_de(j: i64) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(1970, 1, 1)?.checked_add_signed(Duration::days(j))
}

fn jour_de(y: i32, m: u32, d: u32) -> Option<i64> {
    let x = NaiveDate::from_ymd_opt(y, m, d)?;
    let e = NaiveDate::from_ymd_opt(1970, 1, 1)?;
    Some((x - e).num_days())
}

/// Premier et dernier jour d'un mois.
fn mois_de_mois(y: i32, m: u32) -> Option<(i64, i64)> {
    let a = jour_de(y, m, 1)?;
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    Some((a, jour_de(ny, nm, 1)? - 1))
}

/// Premier et dernier jour du mois qui contient `j`.
fn mois_de(j: i64) -> (i64, i64) {
    let d = date_de(j).unwrap_or(NaiveDate::from_ymd_opt(1970, 1, 1).expect("regex constante"));
    let (a, b) = mois_de_mois(d.year(), d.month()).unwrap_or((j, j));
    (a, b)
}

/// Le lundi de la semaine qui contient `j` (semaine civile, lundi → dimanche).
fn lundi_de(j: i64) -> i64 {
    let d = date_de(j).unwrap_or(NaiveDate::from_ymd_opt(1970, 1, 1).expect("regex constante"));
    j - d.weekday().num_days_from_monday() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(question: &str) -> Option<Quand> {
        comprendre(question, "2026-12-26")
    }
    fn jour(date: &str) -> i64 {
        jour_iso(date).unwrap()
    }
    fn f(du: &str, au: &str) -> Quand {
        Quand::Fenetre {
            du: jour(du),
            au: jour(au),
        }
    }

    #[test]
    fn la_convention_du_calendrier() {
        // 2026-12-26 − 3 = 2026-12-23. Pas de comptage inclusif.
        assert_eq!(jour_iso("2026-12-26"), Some(20813));
        assert_eq!(date_iso(20810).as_deref(), Some("2026-12-23"));
        assert_eq!(jour_iso("2026-12-23"), Some(20810));
        assert_eq!(20813 - 20810, 3);
        // changement de mois et d'année
        assert_eq!(
            date_iso(jour("2026-01-02") - 3).as_deref(),
            Some("2025-12-30")
        );
    }

    #[test]
    fn relatives_de_base() {
        assert_eq!(q("aujourd'hui"), Some(f("2026-12-26", "2026-12-26")));
        assert_eq!(q("hier"), Some(f("2026-12-25", "2026-12-25")));
        assert_eq!(q("avant-hier"), Some(f("2026-12-24", "2026-12-24")));
        assert_eq!(q("demain"), Some(f("2026-12-27", "2026-12-27")));
        assert_eq!(q("yesterday"), Some(f("2026-12-25", "2026-12-25")));
        assert_eq!(
            q("the day before yesterday"),
            Some(f("2026-12-24", "2026-12-24"))
        );
    }

    #[test]
    fn il_y_a_n_jours() {
        // la question de mon humain : 26/12/2026 − 3 jours = 23/12/2026
        assert_eq!(
            q("Qu'est-ce qui s'est passé il y a 3 jours ?"),
            Some(f("2026-12-23", "2026-12-23"))
        );
        assert_eq!(q("il y a trois jours"), Some(f("2026-12-23", "2026-12-23")));
        assert_eq!(q("il y a un jour"), Some(f("2026-12-25", "2026-12-25")));
        assert_eq!(
            q("il y a deux semaines"),
            Some(f("2026-12-12", "2026-12-12"))
        );
        assert_eq!(q("3 days ago"), Some(f("2026-12-23", "2026-12-23")));
        assert_eq!(q("two weeks ago"), Some(f("2026-12-12", "2026-12-12")));
        assert_eq!(q("dans 3 jours"), Some(f("2026-12-29", "2026-12-29")));
    }

    #[test]
    fn passes_et_weekend() {
        // 2026-12-26 est un samedi : le lundi de la semaine est le 21 décembre.
        assert_eq!(q("the past weekend"), Some(f("2026-12-19", "2026-12-20")));
        assert_eq!(q("last weekend"), Some(f("2026-12-19", "2026-12-20")));
        assert_eq!(
            q("in the past three months"),
            Some(f("2026-09-26", "2026-12-26"))
        );
        assert_eq!(
            q("during the past month"),
            Some(f("2026-11-26", "2026-12-26"))
        );
    }

    #[test]
    fn semaines_mois_annees_civils() {
        // 2026-12-26 est un samedi. Semaine courante : lundi 21 → dimanche 27.
        // Semaine dernière : lundi 14 → dimanche 20.
        assert_eq!(
            q("la semaine dernière"),
            Some(f("2026-12-14", "2026-12-20"))
        );
        assert_eq!(q("last week"), Some(f("2026-12-14", "2026-12-20")));
        assert_eq!(q("cette semaine"), Some(f("2026-12-21", "2026-12-26")));
        assert_eq!(q("le mois dernier"), Some(f("2026-11-01", "2026-11-30")));
        assert_eq!(q("last month"), Some(f("2026-11-01", "2026-11-30")));
        assert_eq!(q("l'année dernière"), Some(f("2025-01-01", "2025-12-31")));
        assert_eq!(q("cette année"), Some(f("2026-01-01", "2026-12-26")));
    }

    #[test]
    fn dates_absolues() {
        assert_eq!(q("le 3 mai 2025"), Some(f("2025-05-03", "2025-05-03")));
        assert_eq!(
            q("les faits du 2025-05-20"),
            Some(f("2025-05-20", "2025-05-20"))
        );
        assert_eq!(q("le 20/05/2025"), Some(f("2025-05-20", "2025-05-20")));
        assert_eq!(q("en mai 2025"), Some(f("2025-05-01", "2025-05-31")));
        assert_eq!(q("in May 2025"), Some(f("2025-05-01", "2025-05-31")));
        assert_eq!(q("en 2024"), Some(f("2024-01-01", "2024-12-31")));
        assert_eq!(q("le 1er mai 2025"), Some(f("2025-05-01", "2025-05-01")));
        assert_eq!(q("may 3, 2025"), Some(f("2025-05-03", "2025-05-03")));
        assert_eq!(q("le 3 mai"), Some(f("2026-05-03", "2026-05-03")));
    }

    #[test]
    fn fenetres() {
        assert_eq!(
            q("entre 2025-05-01 et 2025-05-20"),
            Some(f("2025-05-01", "2025-05-20"))
        );
        assert_eq!(
            q("between 2025-05-01 and 2025-05-20"),
            Some(f("2025-05-01", "2025-05-20"))
        );
        assert_eq!(
            q("du 3 mai au 10 mai 2025"),
            Some(f("2025-05-03", "2025-05-10"))
        );
        assert_eq!(
            q("depuis le 1er mai 2025"),
            Some(f("2025-05-01", "2026-12-26"))
        );
        assert_eq!(
            q("avant le 1er mai 2025"),
            Some(Quand::Fenetre {
                du: EPOQUE_LOIN,
                au: jour("2025-04-30")
            })
        );
        assert_eq!(
            q("après le 1er mai 2025"),
            Some(f("2025-05-02", "2026-12-26"))
        );
        assert_eq!(q("depuis 3 jours"), Some(f("2026-12-23", "2026-12-26")));
    }

    #[test]
    fn ordinaux() {
        assert_eq!(
            q("la dernière fois que j'ai vu Léon"),
            Some(Quand::Derniere)
        );
        assert_eq!(q("the last time we spoke"), Some(Quand::Derniere));
        assert_eq!(q("la première fois"), Some(Quand::Premiere));
    }

    #[test]
    fn rien_quand_rien() {
        assert_eq!(q("quelle est la couleur du ciel"), None);
        assert_eq!(q("raconte-moi l'histoire d'ANIMA"), None);
        assert_eq!(comprendre("hier", "pas une date"), None);
    }

    #[test]
    fn largeur_et_contient() {
        let w = q("la semaine dernière").unwrap();
        assert_eq!(w.largeur(), Some(7));
        assert!(w.contient(jour("2026-12-14")));
        assert!(w.contient(jour("2026-12-20")));
        assert!(!w.contient(jour("2026-12-21")));
        assert!(q("hier").unwrap().contient(jour("2026-12-25")));
    }
    #[test]
    fn temps_de_reference() {
        let t = "2026-12-26";
        assert_eq!(
            comprendre("la veille du 3 mai 2025", t),
            Some(Quand::Fenetre {
                du: jour("2025-05-02"),
                au: jour("2025-05-02")
            })
        );
        assert_eq!(
            comprendre("le lendemain du 3 mai 2025", t),
            Some(Quand::Fenetre {
                du: jour("2025-05-04"),
                au: jour("2025-05-04")
            })
        );
        assert_eq!(
            comprendre("la veille de mon entretien", t),
            Some(Quand::Decalage {
                delta: -1,
                base: "mon entretien".into()
            })
        );
        assert_eq!(
            comprendre("le lendemain de mon entretien ?", t),
            Some(Quand::Decalage {
                delta: 1,
                base: "mon entretien".into()
            })
        );
        assert_eq!(
            comprendre("the day before my interview", t),
            Some(Quand::Decalage {
                delta: -1,
                base: "my interview".into()
            })
        );
        assert_eq!(
            comprendre("the day after the party", t),
            Some(Quand::Decalage {
                delta: 1,
                base: "the party".into()
            })
        );
        // « the day before yesterday » reste avant-hier.
        assert_eq!(
            comprendre("the day before yesterday", t),
            Some(Quand::Fenetre {
                du: jour("2026-12-24"),
                au: jour("2026-12-24")
            })
        );
    }

    #[test]
    fn ensembles() {
        assert_eq!(
            q("Qu'est-ce que je fais tous les lundis ?"),
            Some(Quand::Ensembles { jours: vec![0] })
        );
        assert_eq!(q("chaque mardi"), Some(Quand::Ensembles { jours: vec![1] }));
        assert_eq!(q("every Monday"), Some(Quand::Ensembles { jours: vec![0] }));
        assert_eq!(q("every sunday"), Some(Quand::Ensembles { jours: vec![6] }));
        // Une date précise ne devient pas un ensemble.
        assert_eq!(
            q("le lundi 3 mai 2025"),
            Some(f("2025-05-03", "2025-05-03"))
        );
        // un jour sans quantificateur reste sans réponse typée
        assert_eq!(q("le lundi"), None);
    }

    #[test]
    fn durees_approximatives() {
        let _t = "2026-12-26";
        assert_eq!(
            q("a couple of days ago"),
            Some(f("2026-12-24", "2026-12-24"))
        );
        assert_eq!(q("a few months ago"), Some(f("2026-09-26", "2026-09-26")));
        assert_eq!(q("several weeks ago"), Some(f("2026-12-05", "2026-12-05")));
        assert_eq!(
            q("il y a quelques jours"),
            Some(f("2026-12-23", "2026-12-23"))
        );
    }

    #[test]
    fn mois_calendaires() {
        let t = "2026-12-26";
        assert_eq!(q("il y a 2 mois"), Some(f("2026-10-26", "2026-10-26")));
        assert_eq!(q("two months ago"), Some(f("2026-10-26", "2026-10-26")));
        assert_eq!(
            comprendre("two months ago", "2023-04-01"),
            Some(f("2023-02-01", "2023-02-01"))
        );
        // le jour est borné à la fin du mois d'arrivée
        assert_eq!(
            comprendre("il y a 1 mois", "2026-03-31"),
            Some(f("2026-02-28", "2026-02-28"))
        );
        // « before today » est une borne sur le passé, pas le jour même
        match comprendre("before today", t) {
            Some(Quand::Fenetre { du, au }) => {
                assert!(du < 0);
                assert_eq!(au, jour_iso("2026-12-25").unwrap());
            }
            autre => panic!("before today → {autre:?}"),
        }
    }

    #[test]
    fn jours_de_semaine_relatifs() {
        let _t = "2026-12-26"; // un samedi
        assert_eq!(q("lundi dernier"), Some(f("2026-12-21", "2026-12-21")));
        assert_eq!(q("vendredi dernier"), Some(f("2026-12-25", "2026-12-25")));
        assert_eq!(q("vendredi prochain"), Some(f("2027-01-01", "2027-01-01")));
        assert_eq!(q("last Friday"), Some(f("2026-12-25", "2026-12-25")));
        assert_eq!(q("next Monday"), Some(f("2026-12-28", "2026-12-28")));
        assert_eq!(q("this Monday"), Some(f("2026-12-21", "2026-12-21")));
        // Si aujourd'hui est déjà ce jour-là, « dernier » recule d'une semaine.
        assert_eq!(
            comprendre("lundi dernier", "2026-12-21"),
            Some(f("2026-12-14", "2026-12-14"))
        );
    }

    #[test]
    fn lois_du_traducteur() {
        use chrono::Datelike;
        for today in ["2026-12-26", "2026-01-02", "2024-02-29", "2000-01-01"] {
            let t = jour_iso(today).unwrap();
            for n in 0..400i64 {
                let recul = comprendre(&format!("il y a {n} jours"), today);
                assert_eq!(
                    recul,
                    Some(Quand::Fenetre {
                        du: t - n,
                        au: t - n
                    }),
                    "il y a {n} jours depuis {today}"
                );
                let avant = comprendre(&format!("dans {n} jours"), today);
                assert_eq!(
                    avant,
                    Some(Quand::Fenetre {
                        du: t + n,
                        au: t + n
                    }),
                    "dans {n} jours depuis {today}"
                );
            }
            match comprendre("la semaine dernière", today) {
                Some(Quand::Fenetre { du, au }) => {
                    assert_eq!(au - du + 1, 7, "sept jours");
                    assert!(au < t, "la semaine dernière est avant aujourd'hui");
                    let d = chrono::NaiveDate::parse_from_str(&date_iso(au).unwrap(), "%Y-%m-%d")
                        .unwrap();
                    assert_eq!(d.weekday(), chrono::Weekday::Sun, "elle finit un dimanche");
                }
                autre => panic!("la semaine dernière → {autre:?}"),
            }
        }
    }
}
