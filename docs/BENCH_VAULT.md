# Bench harness on your own vault — one command

`anima-bench vault <dossier>` runs the three steps on a folder of Markdown notes:
**extract → rebuild → measure**. No model, no key, no network: it is free and reproducible.

```bash
cargo run --release -p anima-bench -- vault "/path/to/vault" [--limit N] [--ks 1,3,6,9,18] [--question titre|corps]
```

## 1. extract

Walk the folder (hidden directories skipped), read every `.md`. The frontmatter is parsed for
`title`, `tags`, `created` (or `last_touch` / `date`); the title falls back to the first `# `
heading then the file name; the subject is the note's folder (`vault` at the root).

## 2. rebuild

A throw-away ANIMA home (`$TMPDIR/anima-bench-vault-<pid>`, deleted at the end — set
`ANIMA_BENCH_GARDER=1` to keep it). One fact per note goes through the arbiter
(`arbitre::soumettre`, `source = s:vault/<path>`, `valide_du` = the note's date), then the
contexte lines are rebuilt from the journal (`lecture::lignes`). Notes the arbiter refuses
(usually `contradiction_recente` — the vault holds old notes that contradict newer ones) are
counted, not hidden.

## 3. measure

`--limit N` questions (default 100), taken at a fixed stride (deterministic), `bm25` of
`lecture` → the gold line is in the top-k. The question is:

- `--question titre` (default): the note's title;
- `--question corps`: the 8 longest words of the body (the title is not used).

## Measured on 27 Dec 2026

`Hermes/Memory` (the live topic memory, 522 notes → 491 facts, 31 refused), 50 questions:

| mode | @1 | @3 | @6 | @9 | @18 |
|---|---:|---:|---:|---:|---:|
| titre | 0.740 | 0.880 | 0.920 | 0.940 | 0.980 |
| corps | 0.960 | 1.000 | 1.000 | 1.000 | 1.000 |

Whole vault (1,762 notes → 1,580 facts, 182 refused), 45 questions, `titre`:
`@1 0.711 · @3 0.844 · @6 0.867 · @9 0.889 · @18 0.889`.

**Read these numbers for what they are**: a self-retrieval check of the vault (the title is
in the indexed text, so `titre` is easy), not a LongMemEval score. The useful part is the
harness itself — one command, any vault, no key. The 31 / 182 refusals are the arbiter doing
its job on the vault's historical notes.

## What it does not do (needs a reader, so paid)

Answer a question and judge the answer; the score-vs-bytes curve. The harness stops at
retrieval recall, the same tier 0 as `anima-bench lme`.
