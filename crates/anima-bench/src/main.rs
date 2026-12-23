//! `anima-bench lme <longmemeval_s_cleaned.json> [--ngram] [--limit N] [--ks 1,3,6,9,18]`
//!
//! Étale l'étage 0 de LongMemEval_S : BM25 lignes → sessions (recall@k), sans LLM ni clé.

use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        eprintln!("usage : anima-bench lme <longmemeval_s_cleaned.json> [--ngram] [--limit N] [--ks 1,3,6,9,18]");
        return;
    }
    match args[0].as_str() {
        "lme" => {
            let path = args.get(1).cloned().unwrap_or_default();
            let ngram = args.iter().any(|a| a == "--ngram");
            let limit = args
                .iter()
                .position(|a| a == "--limit")
                .and_then(|i| args.get(i + 1))
                .and_then(|s| s.parse::<usize>().ok());
            let ks: Vec<usize> = args
                .iter()
                .position(|a| a == "--ks")
                .and_then(|i| args.get(i + 1))
                .map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect())
                .unwrap_or_else(|| vec![1, 3, 6, 9, 18]);
            let t0 = std::time::Instant::now();
            match anima_bench::run_lme(Path::new(&path), ngram, &ks, limit) {
                Ok((glob, per, nq)) => {
                    println!(
                        "=== anima-bench — LongMemEval_S, BM25 lignes → sessions ({}), n={} ===",
                        if ngram { "mots + 4-grammes" } else { "mots" },
                        nq
                    );
                    let head: Vec<String> = ks.iter().map(|k| format!("@{k}")).collect();
                    let fmt = |m: &std::collections::BTreeMap<usize, f64>| -> String {
                        ks.iter()
                            .map(|k| format!("{:>7.3}", m.get(k).copied().unwrap_or(0.0)))
                            .collect::<Vec<_>>()
                            .join(" ")
                    };
                    println!("  {:<28} {}", "type", head.join(" "));
                    for (t, m) in &per {
                        println!("  {:<28} {}", t, fmt(m));
                    }
                    println!("  {:<28} {}", "GLOBAL", fmt(&glob));
                    println!("  ({:.0}s)", t0.elapsed().as_secs_f64());
                }
                Err(e) => {
                    eprintln!("anima-bench: {e}");
                    std::process::exit(1);
                }
            }
        }
        other => {
            eprintln!("anima-bench: commande inconnue « {other} »");
            std::process::exit(2);
        }
    }
}
