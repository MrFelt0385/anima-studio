//! Parity for the anima-memory plugin: last "memory" functions ported to Rust
//! (ex `memory_logic.py`) — cut at the sentence, explicit decisions, emotion/salience,
//! constellation (anchors), topic usefulness, supersede targeting.

use crate::capture::mots;
use crate::sujets::{self, Note, Sujet};
use regex::Regex;
use serde::Serialize;
use std::collections::HashSet;
use std::path::Path;

const PHRASE_SEPS: [&str; 5] = [". ", " ; ", "; ", " · ", ", "];

/// Cuts at the last end of sentence or clause before `max` characters —
/// never mid-word. (Exact port of `_coupe_phrase`.)
pub fn coupe_phrase(s: &str, max: usize) -> String {
    let s = s.trim();
    let chars: Vec<char> = s.chars().collect();
    if max == 0 || chars.len() <= max {
        return s.to_string();
    }
    let head_len = std::cmp::max(1, max - 2);
    let head: String = chars[..head_len.min(chars.len())].iter().collect();
    let head_chars: Vec<char> = head.chars().collect();
    let mut best: Option<usize> = None;
    for sep in PHRASE_SEPS {
        if let Some(i) = head.rfind(sep) {
            let ci = head[..i].chars().count();
            best = Some(best.map_or(ci, |b| b.max(ci)));
        }
    }
    if let Some(k) = best {
        if k >= (max as f64 * 0.45) as usize {
            let h: String = head_chars[..=k.min(head_chars.len() - 1)].iter().collect();
            return format!("{} …", h.trim_end());
        }
    }
    if let Some(i) = head.rfind(' ') {
        let k = head[..i].chars().count();
        if k > (max as f64 * 0.3) as usize {
            let h: String = head_chars[..k.min(head_chars.len())].iter().collect();
            return format!("{}…", h.trim_end());
        }
    }
    format!("{}…", head.trim_end())
}

/// Explicit decision markers at the start of a line (e.g. « Décision : … »).
pub fn decision_lines(text: &str, max_n: usize) -> Vec<String> {
    let re = Regex::new(
        r"(?im)^\s*(?:[-*\u{2022}]\s*)?(?:\*\*)?(?:d[ée]cision|d[ée]cid[ée]|ent[ée]rin[ée]|retenu)(?:\*\*)?\s*[:\u{2014}\u{2013}-]\s*(.+)$",
    )
    .expect("regex constante");
    let nettoie = Regex::new(r"[*_`]+").expect("regex constante");
    let mut out = Vec::new();
    for c in re.captures_iter(text) {
        let brut = c.get(1).map(|m| m.as_str()).unwrap_or("");
        let v = nettoie
            .replace_all(brut, "")
            .trim()
            .trim_matches(|ch| ch == ' ' || ch == '.' || ch == ';' || ch == ':')
            .to_string();
        let n = v.chars().count();
        if (8..=220).contains(&n) {
            out.push(v);
        }
        if out.len() >= max_n {
            break;
        }
    }
    out
}

// --- emotions (heuristic, no model) ---------------------------------------

const EMO_POS: &[&str] = &[
    "merci",
    "parfait",
    "super",
    "bien",
    "réussi",
    "reussie",
    "gagné",
    "gagne",
    "validé",
    "valide",
    "bravo",
    "content",
    "fière",
    "fier",
    "excellent",
    "avance",
    "progrès",
    "progres",
    "succès",
    "succes",
    "résolu",
    "resolu",
    "conforme",
    "juste",
    "génial",
    "genial",
];
const EMO_NEG: &[&str] = &[
    "faux",
    "erreur",
    "échec",
    "echec",
    "raté",
    "rate",
    "perdu",
    "perte",
    "non",
    "contredit",
    "bug",
    "cassé",
    "casse",
    "panne",
    "grave",
    "danger",
    "problème",
    "probleme",
    "blocage",
    "bloqué",
    "bloque",
    "refus",
    "refusé",
    "refuse",
    "urgence",
    "urgent",
    "urgente",
    "oublie",
    "oublié",
];
const EMO_URG: &[&str] = &[
    "urgent",
    "urgente",
    "maintenant",
    "vite",
    "immédiatement",
    "immediatement",
    "deadline",
    "échéance",
    "echeance",
    "aujourd'hui",
    "dernier",
];
const EMO_STAKE: &[&str] = &[
    "€", "euro", "euros", "santé", "sante", "médecin", "medecin", "juge", "tribunal", "avocat",
    "impôt", "impot", "amende", "contrat", "signer", "paie", "salaire", "investir", "retraite",
];

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct Emotion {
    pub valence: f64,
    pub eveil: f64,
    pub enjeu: f64,
    pub surprise: f64,
    pub saillance: f64,
}

fn arrondi(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn mots_emo(t: &str) -> HashSet<String> {
    let mut cur = String::new();
    let mut out = HashSet::new();
    for c in t.chars() {
        let u = c as u32;
        if c.is_ascii_lowercase() || (0xE0..=0xFF).contains(&u) {
            cur.push(c);
        } else if !cur.is_empty() {
            out.insert(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.insert(cur);
    }
    out
}

fn compte(ws: &HashSet<String>, liste: &[&str]) -> usize {
    liste.iter().filter(|w| ws.contains(**w)).count()
}

/// Synthetic emotion vector of a line (valence, arousal, stake, surprise, salience).
pub fn emotion_label(text: &str) -> Emotion {
    let t = text.to_lowercase();
    let ws = mots_emo(&t);
    let pos = compte(&ws, EMO_POS) as f64;
    let neg = compte(&ws, EMO_NEG) as f64;
    let valence = arrondi(((pos - neg) / 2.0).clamp(-1.0, 1.0));
    let letters = text.chars().filter(|c| c.is_alphabetic()).count() as f64;
    let caps = text.chars().filter(|c| c.is_uppercase()).count() as f64 / letters.max(1.0);
    let marks = text
        .chars()
        .filter(|c| *c == '!' || *c == '?')
        .count()
        .min(3) as f64;
    let urgent = compte(&ws, EMO_URG) as f64;
    let mut arousal = 0.15 * marks + 0.7 * caps + 0.2 * urgent.min(2.0);
    if text.chars().count() > 300 {
        arousal += 0.15;
    }
    let eveil = arrondi(arousal.min(1.0));
    let money = Regex::new(r"\d+\s?(€|euros?|k€)")
        .expect("regex constante")
        .is_match(&t);
    let date = Regex::new(r"\b(\d{4}-\d{2}-\d{2})\b")
        .expect("regex constante")
        .is_match(&t);
    let mut stake = 0.2 * compte(&ws, EMO_STAKE) as f64;
    if money {
        stake += 0.4;
    }
    if date {
        stake += 0.3;
    }
    let enjeu = arrondi(stake.min(1.0));
    let surprise = if Regex::new(r"contredit|contraire|alors que|mais")
        .expect("regex constante")
        .is_match(&t)
    {
        0.5
    } else {
        0.0
    };
    let saillance = arrondi(
        (0.5 * eveil + 0.3 * enjeu + 0.2 * surprise)
            .max(valence.abs())
            .min(1.0),
    );
    Emotion {
        valence,
        eveil,
        enjeu,
        surprise,
        saillance,
    }
}

// --- constellation (anchors) -----------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Conste {
    pub slug: String,
    pub coeur: String,
    pub charge: f64,
    pub indice: String,
    pub coeur_coupe: String,
}

fn liste_meta(meta: &[(String, String)], cle: &str) -> Vec<String> {
    meta.iter()
        .find(|(k, _)| k == cle)
        .map(|(_, v)| {
            v.trim_start_matches('[')
                .trim_end_matches(']')
                .split(',')
                .map(|s| s.trim().trim_matches(|c| c == '"' || c == '\'').to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Constellated complex: an anchor of the topic (≥ 4 letters) present in the text activates
/// the topic; we pull up the most "charged" journal line (salience).
pub fn constellation(dir: &Path, texte: &str) -> Vec<Conste> {
    let tl = texte.to_lowercase();
    if tl.trim().chars().count() < 4 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for s in sujets::charger_sujets(dir) {
        let note: Note = sujets::lire_note(Path::new(&s.fichier)).unwrap_or_default();
        let ancres = liste_meta(&note.meta, "ancres");
        let hit = ancres
            .iter()
            .filter(|a| a.chars().count() >= 4)
            .find(|a| tl.contains(&a.to_lowercase()));
        let Some(a) = hit else { continue };
        let lignes: Vec<String> = note
            .body
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| l.starts_with("- 20"))
            .collect();
        if lignes.is_empty() {
            continue;
        }
        let mut best = &lignes[0];
        let mut bs = emotion_label(best).saillance;
        for l in &lignes[1..] {
            let sc = emotion_label(l).saillance;
            if sc > bs {
                bs = sc;
                best = l;
            }
        }
        out.push(Conste {
            slug: s.topic.clone(),
            coeur: best.clone(),
            charge: bs,
            indice: a.clone(),
            coeur_coupe: coupe_phrase(best, 200),
        });
    }
    out
}

// --- topic usefulness ------------------------------------------------------

fn titre_sujet(s: &Sujet) -> String {
    s.title.clone()
}

/// Does the answer visibly draw on the topic? (≥ 2 significant words in common
/// with the title, the next step and the last 2 journal lines.)
pub fn response_uses_topic(dir: &Path, slug: &str, reponse: &str) -> bool {
    let ws: HashSet<String> = mots(reponse).into_iter().collect();
    if ws.is_empty() {
        return false;
    }
    let Some(s) = sujets::charger_sujets(dir)
        .into_iter()
        .find(|s| s.topic == slug)
    else {
        return false;
    };
    let note = sujets::lire_note(Path::new(&s.fichier)).unwrap_or_default();
    let j: Vec<String> = note
        .body
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| l.starts_with("- 20"))
        .collect();
    let mut txt = format!("{} {}", titre_sujet(&s), s.prochain_pas);
    for l in j.iter().rev().take(2).rev() {
        txt.push(' ');
        txt.push_str(l);
    }
    let tw: HashSet<String> = mots(&txt).into_iter().collect();
    ws.intersection(&tw).count() >= 2
}

// --- supersession ----------------------------------------------------------

fn fold(s: &str) -> String {
    let s = s.replace('œ', "oe").replace('æ', "ae");
    s.chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' | 'ì' => 'i',
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => 'o',
            'û' | 'ü' | 'ù' | 'ú' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            'ÿ' => 'y',
            other => other,
        })
        .collect()
}

fn sup_stop_extra() -> &'static [&'static str] {
    &[
        "mon",
        "ma",
        "mes",
        "ton",
        "ta",
        "tes",
        "son",
        "sa",
        "ses",
        "notre",
        "votre",
        "leur",
        "leurs",
        "est",
        "sont",
        "suis",
        "sommes",
        "êtes",
        "étais",
        "était",
        "été",
        "être",
        "avoir",
        "ai",
        "as",
        "a",
        "ont",
        "avons",
        "avez",
        "pour",
        "avec",
        "dans",
        "plus",
        "moins",
        "mais",
        "donc",
        "tout",
        "tous",
        "toute",
        "toutes",
        "bien",
        "très",
        "fait",
        "faire",
        "cette",
        "cet",
        "ces",
        "elle",
        "il",
        "nous",
        "vous",
        "quand",
        "combien",
        "encore",
        "depuis",
        "entre",
        "aussi",
        "sans",
        "sous",
        "chez",
        "vers",
        "peut",
        "doit",
        "peuvent",
        "doivent",
        "veulent",
        "alors",
        "quoi",
        "quel",
        "quelle",
        "dont",
        "lors",
        "ainsi",
        "selon",
        "après",
        "avant",
        "jadis",
        "finalement",
        "désormais",
        "remplace",
        "corrige",
        "lieu",
        "passe",
        "nouveau",
        "nouvelle",
        "ancien",
        "ancienne",
        "vrai",
        "maintenant",
        "aujourd",
        "hier",
        "demain",
        "chose",
        "truc",
        "autre",
        "autres",
        "même",
        "mêmes",
    ]
}

/// Content words: lowercase without accents, [a-z0-9]{3,}, minus stop words.
pub fn content_words(text: &str) -> HashSet<String> {
    let t = fold(&text.to_lowercase());
    let re = Regex::new(r"[a-z0-9]{3,}").expect("regex constante");
    let extra = sup_stop_extra();
    let base = crate::capture::stop_pub();
    re.find_iter(&t)
        .map(|m| m.as_str().to_string())
        .filter(|w| !extra.contains(&w.as_str()) && !base.contains(&w.as_str()))
        .collect()
}

/// Supersession marker in a message (e.g. « remplace », « désormais », …).
pub fn sup_mode(texte: &str) -> bool {
    Regex::new(
        r"(?i)\b(?:remplace|remplac[ée]|corrige|correction|d[ée]sormais|n['’]est\s+plus|au\s+lieu\s+de|rectificatif|finalement)\b",
    )
    .expect("regex constante")
    .is_match(texte)
}

/// Live fact (same topic) replaced by `new_text`: ≥ 2 content words in common,
/// single best candidate (no tie). Returns the fact's identifier.
pub fn supersede_target(live: &[(String, String)], new_text: &str) -> Option<String> {
    let nw = content_words(new_text);
    if nw.is_empty() {
        return None;
    }
    let mut best: Option<&str> = None;
    let mut score = 0usize;
    let mut tie = false;
    for (id, texte) in live {
        let fw = content_words(texte);
        let sc = nw.intersection(&fw).count();
        if sc > score {
            best = Some(id.as_str());
            score = sc;
            tie = false;
        } else if sc == score && sc >= 2 {
            tie = true;
        }
    }
    if best.is_some() && score >= 2 && !tie {
        best.map(String::from)
    } else {
        None
    }
}

/// "Clean" cut of a text (observations): normalized spaces, cut at a word.
pub fn obs_cut(s: &str, maxc: usize) -> String {
    let ws = Regex::new(r"\s+").expect("regex constante");
    let s = ws.replace_all(s.trim(), " ").to_string();
    let ch: Vec<char> = s.chars().collect();
    if ch.len() <= maxc {
        return s;
    }
    let head_len = std::cmp::max(1, maxc - 1);
    let head: String = ch[..head_len.min(ch.len())].iter().collect();
    let borne =
        |t: &str| -> String { format!("{} …", t.trim_end_matches([' ', ',', ';', ':', '.'])) };
    if let Some(i) = head.rfind(' ') {
        let k = head[..i].chars().count();
        if k > std::cmp::max(10, (maxc as f64 * 0.4) as usize) {
            let h: String = head.chars().take(k).collect();
            return borne(h.trim_end());
        }
    }
    borne(&head)
}

/// Re-injection block of the session note after compaction: body without frontmatter,
/// cut to ≈ budget_tokens × 4 characters.
pub fn session_note_block(note_text: &str, budget_tokens: usize) -> String {
    let mut t = note_text.to_string();
    if t.starts_with("---") {
        let re = Regex::new(r"\n---\s*\n").expect("regex constante");
        if let Some(m) = re.find(&t[3..]) {
            t = t[3 + m.end()..].to_string();
        }
    }
    let t = t.trim().to_string();
    let lim = std::cmp::max(120, budget_tokens * 4);
    if t.chars().count() > lim {
        obs_cut(&t.replace('\n', " · "), lim)
    } else {
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coupe_a_la_phrase() {
        let s = "La note est prête. Elle part demain matin avant huit heures.";
        assert_eq!(coupe_phrase(s, 30), "La note est prête. …");
        assert_eq!(coupe_phrase(s, 10), "La note…");
    }

    #[test]
    fn decisions_explicites() {
        let t = "Intro.\n- **Décision : garder le wake LIGHT** pour la v1.\nRien d'autre.";
        let d = decision_lines(t, 2);
        assert_eq!(d, vec!["garder le wake LIGHT pour la v1"]);
        assert!(decision_lines("aucune décision ici", 2).is_empty());
    }

    #[test]
    fn emotion_heuristique() {
        let e = emotion_label("Super, c'est rééussi ! Enfin validé 15/01/2027.");
        assert!(e.valence >= 0.0);
        assert!(e.saillance >= 0.0 && e.saillance <= 1.0);
        let e2 = emotion_label("ERREUR GRAVE : échec du déploiement !!");
        assert!(e2.valence < 0.0);
        assert!(e2.eveil > 0.0);
    }

    #[test]
    fn bloc_note_session() {
        let note = "---\ntype: session\n---\n\n## Observations\n- a\n- b";
        let b = session_note_block(note, 50);
        assert!(b.starts_with("## Observations"));
        assert!(!b.contains(" · "));
        // A note over the floor limit (120 chars) is joined with " · " and cut.
        let long = format!(
            "## Observations\n- {}\n- {}",
            "x".repeat(80),
            "y".repeat(80)
        );
        let bl = session_note_block(&long, 10);
        assert!(bl.contains(" · "));
        assert!(bl.chars().count() <= 120);
        assert!(obs_cut("un deux trois quatre cinq six", 12).ends_with('…'));
    }

    #[test]
    fn supplantation_cible_unique() {
        let live = vec![
            (
                "F-AAAAAAAA".to_string(),
                "Le disque dur externe de 2 To pour les sauvegardes".to_string(),
            ),
            (
                "F-BBBBBBBB".to_string(),
                "Le wake contient trois sections".to_string(),
            ),
        ];
        let c = supersede_target(
            &live,
            "Finalement le disque dur externe fait 4 To pour les sauvegardes",
        );
        assert_eq!(c.as_deref(), Some("F-AAAAAAAA"));
        assert!(supersede_target(&live, "Rien à voir avec tout ça").is_none());
        assert!(sup_mode("Finalement, on change"));
        assert!(!sup_mode("On continue comme avant"));
    }

    #[test]
    fn usage_sujet_simple() {
        let dir = std::env::temp_dir().join(format!("anima-parite-{}-{}", std::process::id(), 7));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("demo.md"),
            "---\ntopic: demo\ntitle: Démo du wake\nancres: [anima, constellation]\nlast_touch: 2026-12-23\n---\n\n## Journal\n- 2026-12-20 — Le wake LIGHT contient trois sections.\n",
        )
        .unwrap();
        let u = response_uses_topic(
            &dir,
            "demo",
            "Le wake LIGHT contient trois sections : thème, levier, voix.",
        );
        assert!(u);
        assert!(!response_uses_topic(&dir, "demo", "Bonjour, rien à voir."));
        let c = constellation(&dir, "On parle de la constellation ici");
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].slug, "demo");
        assert_eq!(c[0].indice, "constellation");
    }
}
