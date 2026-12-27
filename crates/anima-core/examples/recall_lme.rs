//! Mesure de rappel gratuite (aucun appel d'IA) : les 500 questions LongMemEval oracle,
//! une ligne par message, et le rappel@k de la session-réponse sous l'ancien BM25 (v1) et
//! sous le BM25F par champ (v2, sujet 3× / tags 2× / corps 1×).
//!
//!   cargo run --release -p anima-core --example recall_lme -- ~/Projects/memoire-anima/bench-publics/longmemeval_oracle.json
//!
//! Mesure honnête pour ANIMA : dans LongMemEval il n'y a ni sujet ni tags (sujet = ""), donc
//! l'écart v1→v2 vient de la tokenisation (radicaux, mots entiers) et du df par ligne.

use anima_core::lecture::{bm25, Ligne};
use serde_json::Value;
use std::collections::HashMap;

fn radical(w: &str) -> String {
    let n = w.chars().count();
    let coupe = |suf: &str, min: usize| -> Option<String> {
        if w.ends_with(suf) && n >= min {
            Some(w[..w.len() - suf.len()].to_string())
        } else {
            None
        }
    };
    if let Some(x) = coupe("ments", 8) {
        return x;
    }
    if let Some(x) = coupe("ment", 7) {
        return x;
    }
    if let Some(x) = coupe("ing", 6) {
        return x;
    }
    if let Some(x) = coupe("ed", 5) {
        return x;
    }
    if let Some(x) = coupe("es", 6) {
        return x;
    }
    if let Some(x) = coupe("s", 4) {
        return x;
    }
    w.to_string()
}

fn mots(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 3)
        .map(radical)
        .collect()
}

/// L'ancien BM25 (v1) : un sac unique « sujet + texte », df par sous-chaîne, sans radicaux.
fn bm25_v1(lignes: &[Ligne], question: &str, k: usize) -> Vec<usize> {
    let ws = mots(question);
    if ws.is_empty() || lignes.is_empty() {
        return Vec::new();
    }
    let n = lignes.len() as f64;
    let dl: Vec<f64> = lignes
        .iter()
        .map(|l| l.texte.split_whitespace().count().max(1) as f64)
        .collect();
    let avgdl = dl.iter().sum::<f64>() / n;
    let mut df: HashMap<&str, f64> = HashMap::new();
    for w in &ws {
        let d = lignes
            .iter()
            .filter(|l| {
                format!("{} {}", l.sujet, l.texte)
                    .to_lowercase()
                    .contains(w.as_str())
            })
            .count() as f64;
        df.insert(w.as_str(), d);
    }
    let mut scores: Vec<(f64, usize)> = lignes
        .iter()
        .enumerate()
        .filter_map(|(i, l)| {
            let txt = format!("{} {}", l.sujet, l.texte).to_lowercase();
            let mut sc = 0.0;
            for w in &ws {
                let f = txt.matches(w.as_str()).count() as f64;
                if f == 0.0 {
                    continue;
                }
                let d = *df.get(w.as_str()).unwrap_or(&0.0);
                let idf = ((n - d + 0.5) / (d + 0.5) + 1.0).ln();
                sc += idf * (f * 2.5) / (f + 1.5 * (0.25 + 0.75 * dl[i] / avgdl.max(1.0)));
            }
            if sc > 0.0 {
                Some((sc, i))
            } else {
                None
            }
        })
        .collect();
    scores.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scores.into_iter().take(k).map(|(_, i)| i).collect()
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("chemin du JSON LongMemEval oracle");
    let raw = std::fs::read_to_string(&path).expect("fichier LME lisible");
    let v: Value = serde_json::from_str(&raw).expect("JSON LME valide");
    let arr_all = v.as_array().expect("tableau");
    let lim: usize = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(arr_all.len());
    let arr = &arr_all[..lim.min(arr_all.len())];
    let ks = [1usize, 3, 5, 12];
    let mut tot = 0usize;
    let mut h1 = vec![0usize; ks.len()];
    let mut h2 = vec![0usize; ks.len()];
    let mut any2 = 0usize;
    let mut hs1 = 0usize;
    let mut hs2 = 0usize;
    for q in arr {
        let question = q["question"].as_str().unwrap_or("");
        let sess = q["haystack_sessions"]
            .as_array()
            .expect("haystack_sessions");
        let ids = q["haystack_session_ids"]
            .as_array()
            .expect("haystack_session_ids");
        let ans: Vec<&str> = q["answer_session_ids"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| x.as_str()).collect())
            .unwrap_or_default();
        let mut lignes = Vec::new();
        for (si, s) in sess.iter().enumerate() {
            let id = ids[si].as_str().unwrap_or("").to_string();
            for m in s.as_array().expect("session") {
                let t = m["content"].as_str().unwrap_or("").to_string();
                lignes.push(Ligne {
                    date: String::new(),
                    sujet: String::new(),
                    texte: t,
                    repere: id.clone(),
                    genre: "tour",
                    tags: Vec::new(),
                    poids: 1.0,
                });
            }
        }
        tot += 1;
        // au niveau session : les 12 sessions distinctes des 40 premiers picks
        for (tag, f) in [
            ("v1", bm25_v1 as fn(&[Ligne], &str, usize) -> Vec<usize>),
            ("v2", bm25),
        ] {
            let p = f(&lignes, question, 40);
            let mut seen: Vec<&str> = Vec::new();
            for &i in &p {
                let r = lignes[i].repere.as_str();
                if !seen.contains(&r) {
                    seen.push(r);
                }
                if seen.len() == 12 {
                    break;
                }
            }
            if seen.iter().any(|r| ans.contains(r)) {
                if tag == "v1" {
                    hs1 += 1;
                } else {
                    hs2 += 1;
                }
            }
        }
        for (ki, k) in ks.iter().enumerate() {
            let p1 = bm25_v1(&lignes, question, *k);
            if p1.iter().any(|&i| ans.contains(&lignes[i].repere.as_str())) {
                h1[ki] += 1;
            }
            let p2 = bm25(&lignes, question, *k);
            if p2.iter().any(|&i| ans.contains(&lignes[i].repere.as_str())) {
                h2[ki] += 1;
            }
            if ki == 2 && p2.iter().any(|&i| ans.contains(&lignes[i].repere.as_str())) {
                any2 += 1;
            }
        }
    }
    println!("questions: {tot}");
    println!(
        "session@12  v1 {:5.1}%   v2 {:5.1}%   ({}/{} → {}/{})",
        100.0 * hs1 as f64 / tot as f64,
        100.0 * hs2 as f64 / tot as f64,
        hs1,
        tot,
        hs2,
        tot
    );
    for (ki, k) in ks.iter().enumerate() {
        println!(
            "recall@{k}  v1 {:5.1}%   v2 {:5.1}%   ({}/{} → {}/{})",
            100.0 * h1[ki] as f64 / tot as f64,
            100.0 * h2[ki] as f64 / tot as f64,
            h1[ki],
            tot,
            h2[ki],
            tot
        );
    }
    let _ = any2;
}
