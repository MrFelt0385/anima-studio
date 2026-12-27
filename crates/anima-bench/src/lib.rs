//! ANIMA Studio benchmarks — reproducible tier 0 (no LLM, no key):
//! LongMemEval_S, BM25 lines → sessions (recall@k), 4-gram option.
//!
//! Faithful port of the Python benchmark (`bench-publics/retrieval_eval.py` + `ngram_eval.py`):
//! same stop words, same tokenization (NFD → ASCII), same BM25 (k1=1.2, b=0.75,
//! expansion of the top 5 added terms), same top 30 lines.

pub mod vault;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::OnceLock;

const STOP: &str = "a an the and or but if of to in on at for with from by is are was were be been being am do does did have has had will would can could should may might this that these those it its he she they them his her their you your i me my we our as so not no up out about into over after before what when where who whom which how why";

fn stop() -> &'static HashSet<&'static str> {
    static S: OnceLock<HashSet<&'static str>> = OnceLock::new();
    S.get_or_init(|| STOP.split_whitespace().collect())
}

/// NFD → ASCII (approximation of common Latin accents; the rest is dropped, like `encode("ascii","ignore")`).
pub fn fold_ascii(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let lc = c.to_lowercase().next().unwrap_or(c);
        if lc.is_ascii() {
            out.push(lc);
            continue;
        }
        let r = match lc {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            _ => continue,
        };
        out.push(r);
    }
    out
}

/// Benchmark tokenization: [a-z0-9]+ after fold, excluding stop words, length > 1.
pub fn tok(s: &str) -> Vec<String> {
    let f = fold_ascii(s);
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in f.chars() {
        if ch.is_ascii_alphanumeric() {
            cur.push(ch);
        } else if !cur.is_empty() {
            flush(&mut out, &cur);
            cur.clear();
        }
    }
    if !cur.is_empty() {
        flush(&mut out, &cur);
    }
    out
}

fn flush(out: &mut Vec<String>, w: &str) {
    if w.len() > 1 && !stop().contains(w) {
        out.push(w.to_string());
    }
}

/// 4-gram variant (like the Python benchmark): word + 4-character slices of the padded word
/// `^word$` (edges count: "^dec", "ion$").
pub fn tok_combo(s: &str) -> Vec<String> {
    let ws = tok(s);
    let mut out = Vec::with_capacity(ws.len() * 6);
    for w in &ws {
        let tp: Vec<char> = format!("^{w}$").chars().collect();
        if tp.len() >= 4 {
            for i in 0..=tp.len() - 4 {
                out.push(tp[i..i + 4].iter().collect::<String>());
            }
        }
    }
    out.extend(ws);
    out
}

/// BM25 (k1=1.2, b=0.75) over tokenized lines, optional expansion (like the Python benchmark).
pub fn bm25_idx(
    docs: &[HashMap<String, u32>],
    df: &HashMap<String, u32>,
    n: usize,
    avgdl: f64,
    qt: &[String],
    k: usize,
    expand: usize,
) -> Vec<usize> {
    let avg = if avgdl > 0.0 { avgdl } else { 1.0 };
    let score = |terms: &[String]| -> Vec<(f64, usize)> {
        let mut sc = Vec::with_capacity(docs.len());
        for (i, c) in docs.iter().enumerate() {
            let dl: u32 = c.values().sum();
            let mut s = 0.0f64;
            for t in terms {
                if let Some(&f) = c.get(t) {
                    let dft = *df.get(t).unwrap_or(&0) as f64;
                    s += (1.0 + (n as f64 - dft + 0.5) / (dft + 0.5)).ln() * f as f64 * 2.2
                        / (f as f64 + 1.2 * (1.0 - 0.75 + 0.75 * dl as f64 / avg));
                }
            }
            sc.push((s, i));
        }
        sc.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
        sc
    };
    let mut sc = score(qt);
    if expand > 0 {
        let mut add: Vec<(String, u32)> = Vec::new();
        for &(s, i) in sc.iter().take(3) {
            if s <= 0.0 {
                break;
            }
            for (w, cnt) in docs[i].iter() {
                let dw = *df.get(w).unwrap_or(&0) as f64;
                if !qt.contains(w)
                    && dw <= 0.15 * n as f64
                    && w.chars().count() > 3
                    && !w.chars().all(|c| c.is_ascii_digit())
                {
                    add.push((w.clone(), *cnt));
                }
            }
        }
        add.sort_by(|a, b| {
            let ka =
                -(a.1 as f64) * (1.0 + n as f64 / (*df.get(&a.0).unwrap_or(&0)).max(1) as f64).ln();
            let kb =
                -(b.1 as f64) * (1.0 + n as f64 / (*df.get(&b.0).unwrap_or(&0)).max(1) as f64).ln();
            ka.total_cmp(&kb)
        });
        let mut q2 = qt.to_vec();
        for (w, _) in add.iter().take(expand) {
            q2.push(w.clone());
        }
        sc = score(&q2);
    }
    sc.into_iter()
        .filter(|(s, _)| *s > 0.0)
        .map(|(_, i)| i)
        .take(k)
        .collect()
}

fn dedup(v: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    v.into_iter().filter(|w| seen.insert(w.clone())).collect()
}

/// One question: haystack lines (like `prep_lme`), line → session mapping.
fn lines_of(q: &serde_json::Value) -> (Vec<String>, Vec<usize>, Vec<String>) {
    let sess_arr = q["haystack_sessions"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let dates = q["haystack_dates"].as_array().cloned().unwrap_or_default();
    let mut sids: Vec<String> = q["haystack_session_ids"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    if sids.is_empty() {
        sids = (0..sess_arr.len()).map(|i| i.to_string()).collect();
    }
    let mut lines = Vec::new();
    let mut ls = Vec::new();
    for (si, sess) in sess_arr.iter().enumerate() {
        let day = dates
            .get(si)
            .and_then(|d| d.as_str())
            .unwrap_or("")
            .replace('/', "-");
        for t in sess.as_array().cloned().unwrap_or_default() {
            let role = t["role"].as_str().unwrap_or("?");
            let content: String = t["content"]
                .as_str()
                .unwrap_or("")
                .chars()
                .take(240)
                .collect();
            lines.push(format!("{day} — {role}: {content}"));
            ls.push(si);
        }
    }
    (lines, ls, sids)
}

/// `(global: {k: f64}, par_type: {type: {k: f64}}, n)` — the shape of an LME run.
pub type LmeResult = (
    BTreeMap<usize, f64>,
    BTreeMap<String, BTreeMap<usize, f64>>,
    usize,
);

/// Runs the benchmark: recall@k (session) per type + overall, for the chosen tokenization.
/// Returns `(global: {k: f64}, par_type: {type: {k: f64}}, n)`.
pub fn run_lme(
    path: &Path,
    ngram: bool,
    ks: &[usize],
    limit: Option<usize>,
) -> Result<LmeResult, String> {
    let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let arr: Vec<serde_json::Value> = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
    let mut glob: BTreeMap<usize, f64> = ks.iter().map(|&k| (k, 0.0)).collect();
    let mut per: BTreeMap<String, BTreeMap<usize, f64>> = BTreeMap::new();
    let mut nq = 0usize;
    let max_n = limit.unwrap_or(arr.len());
    for (qi, q) in arr.iter().enumerate() {
        if qi >= max_n {
            break;
        }
        let qtype = q["question_type"].as_str().unwrap_or("?").to_string();
        let gold: HashSet<String> = q["answer_session_ids"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let (lines, ls, sids) = lines_of(q);
        let mut docs: Vec<HashMap<String, u32>> = Vec::with_capacity(lines.len());
        let mut df: HashMap<String, u32> = HashMap::new();
        let mut tot = 0usize;
        for l in &lines {
            let toks = if ngram { tok_combo(l) } else { tok(l) };
            let mut c: HashMap<String, u32> = HashMap::new();
            for w in toks {
                *c.entry(w).or_insert(0) += 1;
            }
            for k in c.keys() {
                *df.entry(k.clone()).or_insert(0) += 1;
            }
            tot += c.values().sum::<u32>() as usize;
            docs.push(c);
        }
        let n = docs.len();
        let avgdl = if n == 0 { 0.0 } else { tot as f64 / n as f64 };
        let qq = q["question"].as_str().unwrap_or("");
        let qt = dedup(if ngram { tok_combo(qq) } else { tok(qq) });
        let ii = bm25_idx(&docs, &df, n, avgdl, &qt, 30, 5);
        let mut rank: Vec<usize> = Vec::new();
        for &i in &ii {
            if i < ls.len() {
                let si = ls[i];
                if !rank.contains(&si) {
                    rank.push(si);
                }
            }
        }
        let e = per
            .entry(qtype)
            .or_insert_with(|| ks.iter().map(|&k| (k, 0.0)).collect());
        for &k in ks {
            let hit = rank
                .iter()
                .take(k)
                .any(|&si| sids.get(si).map(|s| gold.contains(s)).unwrap_or(false));
            if hit {
                *glob.entry(k).or_insert(0.0) += 1.0;
                *e.entry(k).or_insert(0.0) += 1.0;
            }
        }
        nq += 1;
    }
    let nf = nq.max(1) as f64;
    for v in glob.values_mut() {
        *v /= nf;
    }
    // per-type denominator
    let mut counts: BTreeMap<String, f64> = BTreeMap::new();
    for q in arr.iter().take(max_n) {
        *counts
            .entry(q["question_type"].as_str().unwrap_or("?").to_string())
            .or_insert(0.0) += 1.0;
    }
    for (t, v) in per.iter_mut() {
        let c = counts.get(t).copied().unwrap_or(1.0).max(1.0);
        for x in v.values_mut() {
            *x /= c;
        }
    }
    Ok((glob, per, nq))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tok_et_4_grammes() {
        assert_eq!(
            tok("The farmer's CAT — 2023"),
            vec!["farmer", "cat", "2023"]
        );
        let g = tok_combo("décision");
        assert!(
            g.contains(&"^dec".to_string())
                && g.contains(&"ion$".to_string())
                && g.contains(&"decision".to_string())
        );
        assert!(tok("a an the").is_empty());
    }

    #[test]
    fn bm25_base_et_expansion() {
        let docs: Vec<HashMap<String, u32>> = vec![
            [("wake".to_string(), 2u32), ("budget".to_string(), 1)]
                .into_iter()
                .collect(),
            [("vault".to_string(), 1u32)].into_iter().collect(),
        ];
        let mut df: HashMap<String, u32> = HashMap::new();
        for d in &docs {
            for k in d.keys() {
                *df.entry(k.clone()).or_insert(0) += 1;
            }
        }
        let r = bm25_idx(&docs, &df, 2, 2.0, &["wake".to_string()], 5, 0);
        assert_eq!(r, vec![0]);
    }
}
