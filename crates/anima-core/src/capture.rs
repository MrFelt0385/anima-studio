//! Capture : router une phrase vers son sujet et en extraire les assertions durables.
//!
//! Portage zéro-LLM de `route_capture` et `extract_assertions` (plugin anima-memory).
//! Précision d'abord : rien pour les questions, demandes, hypothèses, secrets.

use crate::sujets::Sujet;
use regex::Regex;
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Assertion {
    pub texte: String,
    pub genre: String,
    pub priorite: i32,
}

pub fn stop_pub() -> &'static [&'static str] {
    stop()
}

fn stop() -> &'static [&'static str] {
    &[
        "voir", "vois", "voyons", "let", "go", "stp", "svp", "plait", "plaît", "check", "test", "tests", "fais", "faut",
        "veux", "peux", "dois", "sais", "viens", "mets", "prends", "donne", "parle", "dis", "dire", "allez", "dans",
        "pour", "avec", "quoi", "quel", "quelle", "quels", "quelles", "comment", "pourquoi", "est", "sont", "les", "des",
        "une", "aux", "par", "sur", "que", "qui", "fait", "faire", "cette", "tout", "tous", "toute", "toutes", "elle",
        "elles", "nous", "vous", "mais", "donc", "alors", "quand", "combien", "encore", "depuis", "entre", "leur",
        "leurs", "même", "aussi", "plus", "moins", "sans", "sous", "chez", "vers", "peut", "doit", "doivent",
        "peuvent", "veulent", "faits", "faites", "devient", "être", "avoir", "était", "sera", "bien", "très",
        "toujours", "jamais", "rien", "voilà", "oui", "non", "merci", "salut", "bonjour", "devoir", "vouloir",
        "savoir", "après", "avant", "selon", "ainsi", "celui", "celle", "ceux", "celles", "dont", "lors",
    ]
}

fn est_stop(w: &str) -> bool {
    stop().contains(&w)
}

/// Mots d'un texte : minuscules alphanumériques, longueur ≥ 4, hors mots vides.
pub fn mots(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4 && !est_stop(w))
        .map(String::from)
        .collect()
}

/// Route une phrase vers le sujet : titre/slug cité l'emporte, sinon score lexical (seuil).
pub fn route_capture(sujets: &[Sujet], texte: &str, seuil: f64) -> (String, String) {
    let ws: std::collections::HashSet<String> = mots(texte).into_iter().collect();
    let mut best: Option<&Sujet> = None;
    let mut best_k = 0usize;
    for s in sujets {
        let mut sw: std::collections::HashSet<String> = std::collections::HashSet::new();
        for part in s.topic.split(|c| c == '-' || c == '_') {
            if !part.is_empty() {
                sw.insert(part.to_lowercase());
            }
        }
        for w in mots(&s.title) {
            sw.insert(w);
        }
        let k = ws.intersection(&sw).count();
        if k > best_k {
            best_k = k;
            best = Some(s);
        }
    }
    if let Some(s) = best {
        return (s.topic.clone(), "titre".to_string());
    }
    // lexical : sur le titre + cible + prochain pas
    let mut scores: Vec<(usize, &Sujet)> = Vec::new();
    for s in sujets {
        let plein = format!("{} {} {}", s.title, s.cible, s.prochain_pas).to_lowercase();
        let sc = ws.iter().filter(|w| plein.contains(w.as_str())).count();
        if sc > 0 {
            scores.push((sc, s));
        }
    }
    scores.sort_by(|a, b| b.0.cmp(&a.0));
    if let Some((sc, s)) = scores.first() {
        if *sc as f64 >= seuil {
            return (s.topic.clone(), "lexical".to_string());
        }
    }
    (String::new(), String::new())
}

fn re_secret() -> &'static Vec<Regex> {
    static V: OnceLock<Vec<Regex>> = OnceLock::new();
    V.get_or_init(|| {
        [
            r"\b(?:sk|pk|rk)-[A-Za-z0-9_\-]{12,}\b",
            r"\bgh[pousr]_[A-Za-z0-9]{20,}\b",
            r"\bAKIA[0-9A-Z]{16}\b",
            r"\beyJ[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}\b",
            r"(?i)\b(?:password|passwd|mot de passe|api[_ -]?key|secret|token)\s*(?:[:=]|est|is)\s*\S+",
            r"-----BEGIN [A-Z ]*PRIVATE KEY-----",
            r"\b[0-9a-fA-F]{40,}\b",
            r"(?i)\b(?:code|pin|passcode|digicode)\b[^\n]{0,40}?\b\d{4,6}\b",
        ]
        .iter()
        .map(|p| Regex::new(p).unwrap())
        .collect()
    })
}

pub fn a_secret(text: &str) -> bool {
    re_secret().iter().any(|r| r.is_match(text))
}

fn rx(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap()
}

/// Découpe en phrases (après `. ! ?` suivi d'un espace, ou sur les retours ligne).
fn phrases(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = text.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if *c == '\n' {
            if !cur.trim().is_empty() {
                out.push(cur.trim().to_string());
            }
            cur.clear();
            continue;
        }
        cur.push(*c);
        let fin = matches!(*c, '.' | '!' | '?');
        if fin {
            let next_espace = chars.get(i + 1).map(|n| n.is_whitespace()).unwrap_or(true);
            if next_espace {
                let s = cur.trim();
                if !s.is_empty() {
                    out.push(s.to_string());
                }
                cur.clear();
            }
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn norm_sentence(s: &str) -> String {
    let r = rx(r"[ \t]+");
    r.replace_all(s.trim(), " ").trim().trim_matches(|c: char| c == ' ' || c == '"' || c == '\'' || c == '«' || c == '»').to_string()
}

fn majuscule(s: &str) -> String {
    let s = s.trim();
    let mut ch = s.chars();
    match ch.next() {
        Some(c) => c.to_uppercase().collect::<String>() + ch.as_str(),
        None => String::new(),
    }
}

/// Assertions durables d'un texte humain, sans LLM (≤ max_n, précision d'abord).
pub fn extract_assertions(text: &str, max_n: usize) -> Vec<Assertion> {
    let lead = rx(r"^\s*(?:[-*•>]+|\d+[.)])\s+");
    let interro_start = rx(r"(?i)^(?:est-ce|quand|comment|pourquoi|o[ùu]|quel|quelle|quels|quelles|qui|tu\s+|peux-tu|pourrais-tu)\b");
    let interro_any = rx(r"(?i)\b(?:saurais[- ]tu|sais[- ]tu|peux[- ]tu|pourrais[- ]tu|est[- ]ce|qu['’]est[- ]ce|comment|pourquoi|combien|quand|o[ùu]|quel|quelle|quels|quelles)\b");
    let ticker_nu = rx(r"\bactions?\s+[A-Z]{2,6}\b");
    let isin = rx(r"\b[A-Z]{2}[A-Z0-9]{9}[0-9]\b");
    let pref_que = rx(r"(?i)\b(?:je\s+)?pr[ée]f[èe]re\s+que\s+(?:tu|vous)\b");
    let reproche = rx(r"(?i)\b(?:tu|vous)\s+(?:m['’]|me\b|as\b|es\b|dois\b|peux\b|fais\b|sois\b|reste)");
    let drop = rx(r"(?i)\b(?:je\s+pense\s+que|je\s+crois\s+que|il\s+me\s+semble|peut-[êe]tre|est-ce\s+que|qu['’]est-ce|tu\s+peux|tu\s+pourrais|pourrais-tu|peux-tu|je\s+voudrais|j['’]aimerais)\b");
    let req = rx(r"(?i)\b(?:je\s+(?:veux|souhaite)\s+que\s+(?:tu|vous|on|le|la|les)\b|peux-tu|pourrais-tu|tu\s+peux|tu\s+pourrais)\b");
    let memo = rx(r"(?i)\b(?:souviens[- ]toi|retiens|rappelle[- ]toi|m[ée]morise|garde en (?:t[êe]te|m[ée]moire))\s+(?:bien\s+|de\s+)?que\s+(.+)$");
    let pref = rx(r"(?i)\bje\s+(?:pr[ée]f[èe]re|ne\s+pr[ée]f[èe]re\s+pas|ne\s+veux\s+(?:pas|plus)|ne\s+souhaite\s+pas|d[ée]teste|aime|n['’]aime\s+pas|utilise|travaille\s+(?:chez|pour|[àa]|dans)|m['’]appelle)\b");
    let pref_fort = rx(r"(?i)\bje\s+(?:veux|souhaite)\s+(?:toujours|jamais|plut[ôo]t|d[ée]sormais|syst[ée]matiquement|absolument)\b");
    let poss = rx(r"(?i)\b(?:mon|ma|mes)\s+([^,.;:!?]{2,60}?)\s+(?:est|sont|a|ont|co[ûu]te|p[èe]se|s['’]appelle|reste|sera|[ée]tait|vaut)\b");
    let suis = rx(r"(?i)\bje\s+suis\s+([^,.;:!?]{2,70})");
    let suis_bad = rx(r"(?i)^(?:d['’]accord|en\s+train|pr[êe]t|pr[êe]te|ok|d[ée]sol[ée]|s[ûu]r|s[ûu]re|content|contente|fatigu[ée]|disponible|dispo|bloqu[ée]|perdu|perdue|ici|bien|mal|debout|contre|pour|[àa]\s+la\s+maison|sur\s+le\s+point|pas\s+s[ûu]r|de\s+retour|parti|partie|actuellement)\b");
    let ai = rx(r"(?i)\b(?:j['’]ai|j['’]habite|je\s+vis)\s+([^,.;:!?]{2,70})");
    let ai_bad = rx(r"(?i)^(?:une?\s+question|besoin|envie|fini|vu|test[ée]|compris|fait|dit|demand[ée]|remarqu[ée]|not[ée]|trouv[ée]|essay[ée]|commenc[ée]|termin[ée]|relanc[ée]|cr[ée]{2}|modifi[ée]|supprim[ée]|lu|re[çc]u|envoy[ée]|[ée]crit|corrig[ée]|v[ée]rifi[ée]|constat[ée]|pens[ée]|cru|su|pu|voulu|d[ûu])\b");

    let mut out: Vec<Assertion> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for raw in phrases(text) {
        let s = norm_sentence(&lead.replace(&raw, ""));
        let n = s.chars().count();
        if n < 15 || n > 280 {
            continue;
        }
        let low = s.to_lowercase();
        if s.contains('?') || interro_start.is_match(&s) || interro_any.is_match(&s) {
            continue;
        }
        if ticker_nu.is_match(&s) && !isin.is_match(&s) {
            continue;
        }
        if low.starts_with("si ") || s.contains("```") || low.contains("http://") || low.contains("https://") {
            continue;
        }
        if pref_que.is_match(&low) || reproche.is_match(&low) {
            continue;
        }
        if drop.is_match(&s) || req.is_match(&s) {
            continue;
        }
        let mut genre = String::new();
        let mut prio = 0;
        let mut fait = String::new();
        if let Some(c) = memo.captures(&s) {
            fait = majuscule(c.get(1).map(|m| m.as_str()).unwrap_or("").trim().trim_matches(|ch: char| ch == '.' || ch == ' ' || ch == ';' || ch == ':' || ch == '«' || ch == '»' || ch == '"'));
            genre = "memo".into();
            prio = 3;
        } else if pref.is_match(&s) || pref_fort.is_match(&s) {
            fait = s.clone();
            genre = "pref".into();
            prio = 2;
        } else if let Some(c) = poss.captures(&s) {
            let g = c.get(1).map(|m| m.as_str()).unwrap_or("").trim().to_lowercase();
            if g.starts_with("avis") || g.starts_with("question") || g.starts_with("message") {
                continue;
            }
            fait = s.clone();
            genre = "poss".into();
            prio = 1;
        } else if let Some(c) = suis.captures(&s) {
            let g = c.get(1).map(|m| m.as_str()).unwrap_or("").trim();
            if suis_bad.is_match(g) {
                continue;
            }
            fait = s.clone();
            genre = "suis".into();
            prio = 1;
        } else if let Some(c) = ai.captures(&s) {
            let g = c.get(1).map(|m| m.as_str()).unwrap_or("").trim();
            if ai_bad.is_match(g) {
                continue;
            }
            fait = s.clone();
            genre = "ai".into();
            prio = 1;
        }
        if fait.is_empty() {
            continue;
        }
        let fait = norm_sentence(&fait).trim_matches(|ch: char| ch == '.' || ch == ';' || ch == ':').to_string();
        if fait.chars().count() < 12 || fait.split_whitespace().count() < 3 {
            continue;
        }
        if a_secret(&fait) {
            continue;
        }
        let cle: String = fait.to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect();
        if !seen.insert(cle) {
            continue;
        }
        out.push(Assertion { texte: fait, genre, priorite: prio });
    }
    out.sort_by(|a, b| b.priorite.cmp(&a.priorite));
    out.truncate(max_n);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_detected() {
        assert!(a_secret("voici sk-abcdefghijklmnop"));
        assert!(a_secret("mot de passe : hunter2"));
        assert!(a_secret("le code du portail est 1234"));
        assert!(!a_secret("session du 26/01/2027 pour 98 places"));
    }

    #[test]
    fn questions_and_requests_ignored() {
        let q = "Est-ce que le déploiement est prévu pour demain ?";
        let r = "Peux-tu vérifier le port du serveur de production ?";
        let p = "Je pense que le port est peut-être 3001.";
        assert!(extract_assertions(q, 2).is_empty());
        assert!(extract_assertions(r, 2).is_empty());
        assert!(extract_assertions(p, 2).is_empty());
    }

    #[test]
    fn durable_assertions_extracted() {
        let t = "Souviens-toi que le cockpit tourne sur le port 3001. Je préfère les réponses en prose.";
        let a = extract_assertions(t, 2);
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].genre, "memo");
        assert!(a[0].texte.contains("port 3001"));
        assert_eq!(a[1].genre, "pref");
    }

    #[test]
    fn ticker_bare_ignored_but_isin_ok() {
        let t = "J'ai acheté des actions ASTS.";
        assert!(extract_assertions(t, 2).is_empty());
        let t2 = "J'ai acheté des actions ASTS (US00217D1000).";
        assert_eq!(extract_assertions(t2, 2).len(), 1);
    }

    #[test]
    fn route_par_titre_puis_lexical() {
        let sujets = vec![
            Sujet { topic: "bf3-app".into(), title: "Bf3 Inves'Tools — application".into(), ..Default::default() },
            Sujet { topic: "chronolex".into(), title: "ChronoLex".into(), cible: "Relevé du temps de travail".into(), ..Default::default() },
        ];
        let (s, m) = route_capture(&sujets, "Le cockpit Bf3 Inves'Tools tourne sur le port 3001", 2.0);
        assert_eq!(s, "bf3-app");
        assert_eq!(m, "titre");
        let (s2, _) = route_capture(&sujets, "Rien à voir ici du tout", 2.0);
        assert_eq!(s2, "");
    }
}
