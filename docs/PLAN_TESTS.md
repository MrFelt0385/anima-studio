# Test plan — the campaign after 27 Dec

Written 27 Dec, on demand: a logical order so every result can be compared to the
others. **Nothing is launched until the credits are recharged.** The ingestion that was
running is local (Qwen3.5-9B, no credits) and finishes on its own.

## 0. Rules of comparability — for every test

- **Reader**: deepseek-v4.1-flash-1214. **Judge**: same model, official LongMemEval
  prompt, temperature 0. **Third-party judges**: Claude Sonnet 5.6, Gemini 4 Neon +
  strict consensus. Never mix a result from another reader or another judge.
- **Game**: LongMemEval_S, 500 questions. Stage-1 sample: the paired 120 (s42 / s7).
- **Noise**: ≥ 3 passes per condition. Measured sd = 1.9 questions, 7 of 120 flip
  from one run to the next. A single pass can be 2 pts off — not a result.
- **A re-run on the failures only is an upper bound, never a measure.** The only proof
  is a full 500-question run. (Every « projected » number in `LME_PRIORITES.md` is one.)
- **One change at a time**, success criterion written before the run (e.g. +3 pts,
  paired McNemar p < 0.05).
- **Logs**: one jsonl per question (`qi, type, question, gold, ans, j, juge_brut,
  ctx_len`) + a manifest per run (protocol, model, date, seed, cost). Same file names
  pattern as before (`logs_core_vNN.jsonl`).

## 1. Step 0 — the log analysis (free, before any spend)

Done on `logs_core_v68.jsonl` (420/500, 80 failures):

- by type: multi-session 41 · temporal 22 · preference 11 · update 3 · user 2 ·
  assistant 1.
- **34 of the 80 are counting questions** (« how many … »): 31 multi-session, 2
  temporal, 1 update. Counting accuracy 178/212 = 0.84.
- only **4** failures are « absence » answers (no record in the context).
- `ctx_len` is the same for failures and successes (79 031 vs 78 870) — not a size
  problem.
- carried over from the v72b diagnostic (53 failures left after the context re-pass):
  **33 have their evidence in the context** (reader bottleneck), **20 have none**
  (retrieval), 15 of those 20 multi-session.

To keep: a causal family per failure (counting / date / preference / absence /
reading), re-done at the end of every 500 run.

## 2. The order of the tests

| # | test | what it answers | cost |
|---|---|---|---|
| **T1** | **run 500, moteur actuel (v82)** — main + ajouts du matin et de la nuit, occurrences Qwen locales, juge lecteur, puis juges tiers | où on en est, comparable au 0.840 | ~2.3 $ + 0.37 + 1.36 |
| **T2** | **oracle du protocole actuel** (#40) | le plafond d'aujourd'hui (l'oracle 0.858 est daté : avant E1-11) | ~2 $ |
| **T3** | **préférences** : le prompt SYS_REC v73c (29/30 vs 19/30) | un levier déjà connu, à confirmer dans le protocole complet | ~0.1 $ |
| **T4** | **comptage** : TallyMem avec dédup (#45) | 34 des 80 échecs ; la sélection est le problème, pas le comptage | ~0.5 $ |
| **T5** | **vote best-of-N** (#41) — stage 1 d'abord | le levier de SodaMem (92.8 %, même lecteur, N=3) | ~0.5 $ / condition |
| **T6** | **boucle outillée** planner-reader (#43) | le cran au-dessus de la table de preuves | ~0.5 $ / condition |
| **T7** | **escalade de lecteur** (#42) | notre moteur lu par un modèle fort ; puis les questions incertaines | selon modèle |
| **T8** | **A/B moteur seul** : #27 liens/entités (multi-hop) | est-ce que l'expansion paie | 1 run de plus |
| **T9** | **combinaison V3** → run 500 final + juges tiers | le score que l'on publie | ~2.3 $ + tiers |

Reading order: T1 measures the base (nothing else can be compared without it). T2 gives
the ceiling, so the gap to 90 % is a number and not a feeling. T3–T7 are the levers, one
at a time, each on the paired sample first. T9 is the only run whose number gets
published.

## 3. What we do not do

- no « projected » number presented as a score;
- no conclusion on a single pass;
- no comparison with a published figure built on another reader (Zep gpt-5.4, ContextStream
  Opus 5.5…) — only with SodaMem, same reader, and with our own history;
- no re-test of the dead list (`docs/RESEARCH.md` stage-1 table: routing, sweep, k=8,
  verification pass, pre-computed tables, two clocks, table-only, verdict per row,
  quote 40, 4 statuses, substring gate, ledger, SQL reader, 4-grams, constellation,
  ±N windows, prompt v2, enriched query, recency, abstention).
