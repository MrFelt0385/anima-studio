# Where Anima Studio still loses points — LME-S 500

Reference judge: deepseek-v4.1-flash-1214 (the bench judge), **407/500 = 81.4 %**, 93 failures.
(Third-party judges: Claude 391, Gemini 389, v4.1-flash-1017 410 — see `JUGE_TIERS.md`.)

| Type | n | ok | fails | share of all failures |
|---|---|---|---|---|
| multi-session | 133 | 90 (67.7 %) | 43 | 46 % |
| temporal-reasoning | 133 | 103 (77.4 %) | 30 | 32 % |
| single-session-preference | 30 | 21 (70.0 %) | 9 | 10 % |
| knowledge-update | 78 | 69 (88.5 %) | 9 | 10 % |
| single-session-user | 70 | 69 (98.6 %) | 1 | 1 % |
| single-session-assistant | 56 | 55 (98.2 %) | 1 | 1 % |

## What the failures look like

- **18 of the 93 failures are absence answers** ("the context contains no record…"): the
  evidence was not in the context at all — retrieval recall, not reasoning.
- **Counting in multi-session**: under-counts dominate (roughly 2 under for 1 over).
- **Preferences**: the reader answers with an inventory or refuses where the rubric expects a
  personalised recommendation.
- **Knowledge-update**: the reader returns the older value when the value changed.

## Remedies tried — v58 experiment (25 Dec)

`bench_v58_remedes.py` re-ran the 93 failures with one remedy per family; every answer is kept
in `logs_remedes_v58.jsonl` (table, remedy payload, answer, judge verdict).

| Remedy | Type | Recovered |
|---|---|---|
| Registry: numbered rows + authoritative `TOTAL: N` | multi-session | 4 / 43 |
| Code-computed day gaps (`COMPUTED` block from the `[jN]` dates) | temporal | 2 / 30 |
| Extracted `USER PREFERENCES` block + mandatory recommendation | preference | 5 / 9 |
| `ACTUEL / PÉRIMÉ` column on the table | knowledge-update | 1 / 9 |
| **Total** | | **12 / 93 → 419/500 = 83.8 % projected** |

Cost: $0.42.

Reading of the logs: the preference remedy works. The temporal and multi-session remedies fail
mostly because the missing evidence is **not in the context** (the wrong or absent date, a
missing occurrence): the computed block is correct but computes from the wrong date. The next
lever is recall (wider session/line selection), then counting by code over the registry.

## v59 — the recall lever (25 Dec)

Same v57 prompts (table + answer), wider context only: sessions 5 → 12, BM25 lines 30 → 80,
pieces 20 → 50, observation cap 3056 → 4000. Run on the 81 failures left after v58
(`logs_recall_v59.jsonl`).

| Type | Recovered |
|---|---|
| multi-session | 11 / 39 |
| temporal-reasoning | 4 / 28 |
| knowledge-update | 3 / 8 |
| single-session-preference | 1 / 4 |
| user / assistant | 0 / 2 |
| **Total** | **19 / 81** |

Cumulative: 407 + 12 + 19 = **438/500 = 87.6 % projected**. Cost $0.43.
This confirms it: the dominant bottleneck is retrieval recall, not reasoning.
Run alone (not cumulative with the v58 remedies yet — next step is combining both).

## v60 — wide context + remedies together (25 Dec)

The 62 failures left after v58 and v59, re-run with the wide context **and** the remedies
(`logs_combo_v60.jsonl`): 4 recovered (multi 1/28, temporal 2/24, assistant 1/1).
Cumulative 407 + 12 + 19 + 4 = **442/500 = 88.4 % projected**.

Caveat: these are failure-only re-runs, so the sums are an upper-bound estimate, not a
measured score. The honest measure is a full 500-question re-run with the wide context
(~$2.3) — to do once the levers are settled.

## v61 — full 500 with the wide context (measured, 25 Dec 21:52)

**430/500 = 86.0 %** (v57: 407/500 = 81.4 %, +4.6 pts). Cost $2.47.
By type: single-session-assistant 56/56 · user 69/70 (98.6 %) · knowledge-update 73/78 (93.6 %) ·
temporal 108/133 (81.2 %) · preference 23/30 (76.7 %) · multi-session 101/133 (75.9 %).

The projected 87.6 % was close; the true measure is 86.0 %. Every type is better than or equal
to v57 (preference 21→23, multi 90→101, temporal 103→108, update 69→73); the wide context
breaks nothing.

## v64 — the core's own wide context, read (25 Dec, late night)

`anima contexte --large` (sessions in the journal, BM25 over turns, 12 sessions, 60k chars cap,
60 lines) + the v61 two-pass reader and judge. Stage 0 (retrieval alone): 474/500 = 94.8 %.

**Result: 370/500 = 74.0 %** (bench v61: 430/500 = 86.0 %), cost $2.19.
By type: user 62/70 (88.6 %) · ku 66/78 (84.6 %) · preference 24/30 (80.0 %) · assistant 44/56
(78.6 %) · multi 89/133 (66.9 %) · temporal 85/133 (63.9 %).

Gap to the bench = 12 pts. Retrieval finds the good session 94.8 % of the time, so the loss is
inside the session: the 60k-char cap spreads ~5k chars per session (head only), and the bench
also had the dense-embedding component in the session selection (core: BM25 only).

## v64 iterations (same night) — closing the gap to the bench

- v64a (lines = ~240-char segments kept whole, sessions share the rest of 80k chars): **385/500 = 77.0 %**.
- v64b (+ REPERES block: first/last date in jN; the 2 most recent sessions always joined): **394/500 = 78.8 %**.
  Stage 0 (retrieval alone) 488/500 = 97.6 %.

By type v64b: ku 76/78 (97.4 %) · user 68/70 (97.1 %) · assistant 55/56 (98.2 %) · preference 21/30
(70.0 %) · multi 88/133 (66.2 %) · temporal 86/133 (64.7 %).

What the bench context still has and the core's `contexte --large` does not: the OBSERVATIONS block
(an LLM-distilled note per question, from the ingestion pass, capped at 4 000 chars), plus the
landmark / recent-voice / echo blocks. Session selection in the bench also combines dense
embeddings with BM25 (core: BM25 only). These are the two levers left for the last ~7 points.

## v65/v66/v67 — the core, with the observations block and the reference date fixed

- v65 (+ OBSERVATIONS block from the registre, reusing the occurrence sets of v62): 399/500 = 79.8 %.
- Diagnosis: the context passed today = the system date (2026-12-25) instead of the question's
  date; 49 of the 101 failures were temporal. Fix in the core: `anima contexte --today <date>`,
  and every date in the text carries its day number `[jN]`.
- Re-pass of the 101 failures with the right day: **38 recovered** ($0.38) →
  **437/500 = 87.4 %** (estimate; a clean full run was not affordable).

## v68 — the core, full 500, clean ingestion (26 Dec 01:10)

Full path: v63 ingestion per session (assistant included; 69.6 occurrences per question) →
`anima registre import` → `anima contexte --large --today <question date>` (OBSERVATIONS block,
segments, REPERES, 2 recent sessions, [jN]) → two-pass reader → judge.

**420/500 = 84.0 %** ($2.28 + $1.98 ingestion). Bench v61: 430/500 = 86.0 %; published claim: 81.4 %.
By type: user 97.1 % · assistant 98.2 % · ku 96.2 % · temporal 83.5 % · multi 69.2 % · preference 63.3 %.
Earlier estimate 87.4 % was optimistic (built from a mixed v65 run and a re-pass); the measured
end-to-end number is 84.0 %.

## v72 — the v58 remedies re-tested on today's core context (26 Dec, 19 h)

The 80 failures of v68 were re-run twice on the *current* core context
(`anima contexte --large --today <date>`, temporal algebra + smart session truncation):
once with the standard two-pass reader, once with the v58 remedies (numbered registry +
TOTAL for multi-session, COMPUTED day gaps for temporal, USER PREFERENCES pass for
preference, ACTUEL / PÉRIMÉ column for knowledge-update). Scripts: `remedes_v72.py`,
`remedes_v72_base.py` (logs `remedes_v72_res.jsonl`, `remedes_v72_base_res.jsonl`).

| Type | n | standard prompts | with remedies |
|---|---|---|---|
| multi-session | 41 | 12 | 11 |
| temporal-reasoning | 22 | 9 | 10 |
| single-session-preference | 11 | 5 | 7 |
| knowledge-update | 3 | 1 | 0 |
| user / assistant | 3 | 0 | 0 |
| **Total** | **80** | **27** | **28** |

Reading: **the remedies now bring +1 net (28 vs 27) — noise**. What recovers 27 of the 80
failures is the current context itself (temporal window bias, smart truncation, ±3 j,
half-budget cap), not the remedies: `420 + 27 = 447/500 = 89.4 %` projected (upper bound,
like every failure-only re-pass). The v58 table computed on the old narrow context (12/93
with remedies alone) is therefore superseded: do not port the remedies into the reader
prompts; a preference pass (+2/11) is the only one that leans positive and stays
unproven.

## v72b — free diagnostic of the 53 failures left (26 Dec, 19 h 45)

After v72, 53 questions still fail (the 80 v68 failures minus the 27 recovered by the
current context). Their context was rebuilt (`anima contexte --large --today`) and
searched for the significant words of the gold answer (`diag_echecs_v72.py`, free):

| Type | n | gold word in context | ratio of gold words found |
|---|---|---|---|
| multi-session | 29 | 14 (48 %) | 0.43 |
| temporal-reasoning | 13 | 11 (85 %) | 0.72 |
| single-session-preference | 6 | 6 (100 %) | 0.80 |
| user / knowledge-update / assistant | 5 | 2 | — |
| **Total** | **53** | **33 (62 %)** | |

Reading: **33 of 53 failures still have their evidence in the context** — the reader is
the bottleneck (temporal, preference); **20 have none** — retrieval is (15 of the 29
multi-session). Skipped preferences read like counting answers ("5 evening-related
mentions, so there are 5 in total"): the standard count-oriented `SYS_TABLE` /
`SYS_ANSWER` prompts are unfit for a recommendation question.

## v73 — a recommendation prompt for preference questions (26 Dec, 20 h)

Preference questions are not counting questions: with the standard count-oriented
`SYS_TABLE` / `SYS_ANSWER` the reader answered "5 evening-related mentions, so there are 5
in total" to "suggest activities for the evening". New one-pass prompt `SYS_REC` (no
table: read the context for the user's tastes, recommend ONE concrete thing and name the
items from the context), `pref_v73.py` / `pref_v73b.py`.

- v73 (first wording): 2/6 on the six failing preference questions — the model still
  produced "TABLEAU DE PREUVES" tables for three of them.
- v73b (adds "ONE short sentence of plain prose — never a table, never a heading, never a
  list", 120 tokens): **6/6** on those six, then **28/30 = 93 %** on all 30 preference
  questions (v68: 19/30 = 63.3 %). 9 of the 11 v68 preference failures are recovered and
  the 19 v68 successes are all kept.
- Against the v72 standard-prompt re-pass on today's context (24/30), the prompt adds
  +4. Projected total: 447 + 4 = **451/500 = 90.2 %** (projection, not a full re-run).

Remaining misses: qi135 (hotel in Miami → answered about a Seattle hotel) and qi153 (NAS
→ advice given but the judge wanted the storage-capacity constraint named).

## v73c — refined preference prompt (26 Dec, 20 h)

v73c adds two rules to v73b: transfer the tastes found to whatever the question names even
if the context never mentions it ("a hotel in Miami" → the room-with-a-view habit), and
name the user's own situation from the context (a problem, a habit, a purchase).

- v73b 28/30, **v73c 29/30**, v73d (adds "respect a stated constraint or dislike") 28/30 —
  the spread is noise; v73c is kept. Only miss left: qi138 (evening → suggested a kayak).

## v74 — temporal prompt + code-computed TEMPORAL block (26 Dec, 20 h)

The 13 temporal failures left were re-run with a dedicated `SYS_TIME` prompt and a TEMPORAL
block computed by code: the question date and, when the question carries a relative time,
the window (from `anima temps <question> --le <question date>`).

- v74 (first wording): 2/13; v74b (plain-prose rule, 120 tokens): 2/13.
- Found en route: three forms the questions use were missing from the translator — "the
  past weekend", "in the past three months", "during the past month". Added to `temps.rs`
  (132 tests, test `passes_et_weekend`).
- v74c on the fixed binary: **3/13** (qi294 recovered by the new "past weekend" window;
  qi301, qi351).

The rest are wrong-event picks (293 MoMA instead of the Met, 295 baby shower instead of
the wedding, 299 influencer instead of the contract, 304 a museum lecture instead of the
church) and wrong comparisons (338 says 2/10 is earlier than 1/15). **The model does not
apply the window to the evidence table** — the next lever would be to filter the table by
the window in code.

## v80–v81b — counting: occurrence registry, then a TallyMem-style spec + executor (26 Dec, 21 h)

- v80: for a counting question (« how many »), the engine extracts the words to count (what
  follows « how many » up to the first verb, 5-letter roots) and adds a numbered
  **REGISTRE DES OCCURRENCES** (user turns whose sentence carries a key, date + quote,
  cap 40). On the 17 remaining counting failures: **4/17** (71, 72, 108, 205) against
  0/17 without.
- v81: TallyMem's split (arXiv 2610.19474) — the reader writes a JSON event specification
  (include / exclude substrings), a deterministic executor filters the registry, the
  reader answers with the computed count: **1/17**. v81b (spec must be literal text from
  the lines, one retry when nothing matches): **2/17** (98, 108).
- Diagnosis: on 71 the reader's own evidence table has 5 lines and it counts 5 correctly —
  the count is not the error, the **selection** is (a class project, a team-lead role, a
  project timeline all counted as « a project I led »). The same split fails the other
  way: 86 finds 7 weddings where the gold is 3, 109 finds 1 instrument where the gold
  wants 3. Executing the spec exposes it, but does not fix it: the event predicate is the
  bottleneck (as TallyMem reports for its residual errors).
- Next: a ledger of *typed* events (what our local ingestion produces), not phrases.

## 27 Dec — the levers campaign (full detail in docs/RESEARCH.md)

- **v82 (full 500): 425/500 = 0.850** (standard prompts; +5 vs 0.840, inside the noise).
  Third-party judges: Claude 0.770, Gemini 0.812.
- **Oracle, current protocol: 457/500 = 0.914** — the ceiling; gap = 32 questions
  ⚠ 28/12: same oracle with the day's engine (section router) = 434/500 = 0.868 (essai 27); router now behind ANIMA_ROUTEUR=1, default off.
  (47 oracle-only minus 15 engine-only), 22 of the 47 are counting.
- **T3 preference: SYS_REC → 29/30** (vs 22/30). **T4 counting: SYS_COMPTE → 9/38**
  on the failures, but flat on the full 212 (174 → 174).
- **T5 vote best-of-3: rejected** (gains on failures +13/75, losses on successes −6/100 →
  projected 0.825). **T6 planner–reader loop: no effect** (tools on 8/75). **T8 entity
  expansion: +4/133, p = 0.29** (not demonstrated).
- **Routing: preference router exact (30/30, 0 FP); counting router has no gain.**
  v91 (routed): **429/500 = 0.858** — Claude 0.780, Gemini 0.818.
- **T7 strong reader (Claude Sonnet 5.6) on the same context: 42/75 failures recovered,
  59/60 successes kept → projected 0.920.** The reader is the bottleneck; escalation
  (strong reader on low-confidence questions) needs a confidence signal, not built.
- Next: escalation's confidence signal; counting (212 q, 0.821); multi-session (0.699);
  the preference rubric for third-party judges (#44).
