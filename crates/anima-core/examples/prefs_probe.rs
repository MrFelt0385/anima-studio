//! Sonde : lit des phrases sur stdin, affiche la marque et la nature de préférence
//! reconnues par `anima_core::preferences::extraire`.
use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let l = line.unwrap_or_default();
        if l.trim().is_empty() {
            continue;
        }
        match anima_core::preferences::extraire(&l) {
            Some((m, n)) => println!(
                "{}\t{}\t{}",
                m,
                n,
                l.replace('\t', " ").chars().take(160).collect::<String>()
            ),
            None => println!(
                "-\t-\t{}",
                l.replace('\t', " ").chars().take(160).collect::<String>()
            ),
        }
    }
}
