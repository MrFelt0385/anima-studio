# Research notes — ANIMA Studio

*What was measured, what worked, what failed, and how to reproduce it.*

The bench is **LongMemEval_S** (500 questions, full haystack, 6 question types). Reader:
DeepSeek (v4.1 flash), official yes/no judge, temperature 0. Numbers below are exact.
Everything that failed is kept.

## Protocol (agreed before spending a token)

1. **Stage 0 — free.** Any hypothesis is first tested without an LLM (coverage, recall@k,
   oracle checks). No stage 0 signal, no spend.
2. **Stage 1 — 120 paired questions** (20 per type, seed 42), same reader, same judge, same
   question sample for baseline and variant. Threshold: **+4 points / 100** and McNemar
   p < 0.10. Costs ~1.5 M tokens.
3. **Stage 2 — 500 questions** only if stage 1 passes.
4. Every test is written to a register *before* it is run (hypothesis, cost, stopping rule).

## Established (do not re-test)

| # | What | Result |
|---|---|---|
| A1 | verbatim anchor lines instead of truncation (3 sessions) | 0.518 → **0.656** |
| A2 | 5 sessions per question | 0.736 |
| A3 | 8 sessions | 0.762 (ceiling) |
| A4 | selector `b + 0.5·dense` (BM25 max-line + dense) | recall@1 **0.846**, @3 **0.944** |
| A6 | temporal prompt (dates) | 0.684 vs 0.64 |
| A7 | **SEL5 + temporal prompt = 0.772 (386/500)** | best pipeline |
| A8 | enriched query (date / 5W) | degrades (0.944 → 0.912 @3) |
| A9 | recency | 4.2 % @1 |
| A10 | all-gold coverage: top1 0.284, top3 0.748, **top5 0.816** | — |
| A12 | LIGHT wake (THEME+LEVIER+VOIX) ≈ FULL | 86.5 % vs 86.0 % |
| A13 | session note + packet | 0.85 (summary alone 0.62) |
| A14 | **coverage × reading law**: covered 86.5 % (n=408) vs uncovered 35.9 % (n=92); 0.816×0.865 + 0.184×0.359 = 0.773 ≈ 0.772 measured | bottleneck = reading |

Oracle context upper bound: **0.858** (429/500). Baseline simple pipeline: 0.472.

## Stage 0 (free, 2026-12-23)

- **E0-1/E0-3 — context windows ±N.** First measured on truncated lines (artifact), then
  redone on the real text: ±0 67.7 % (7 % of text) · ±1 81.9 % · ±2 85.4 % (35 %) · ±3 86.9 %
  · ±5 89.2 % · full 92.1 %. *The elbow is at ±2.*
- **E0-4 — lexical constellation** (top1 + Jaccard neighbours): all-gold k=5 .816 → .842
  (+2.6). Dense neighbours were worse (.774). → stage 1 candidate.
- **E0-5 — adaptive k** (threshold on top-1 score): k mean 2.53, all-gold .746 vs .748 for
  fixed k=3 → no gain.
- **E0-6 — abstention door** (30 unanswerable questions): SEL5+T already right on 26/30 →
  maximum upside +4 questions (+0.8 pt). Low interest.
- **E0-7 — n-grams (character 4-grams).** BM25 lines: words .758/.920 → words+char4
  **.832/.932**; word bigrams .778/.914 (nothing). Selector b+d0.5: .846/.944 → **.888/.952**
  (+4.2 @1); all-gold top5 .816 → **.846**. → stage 1 candidate.

## Stage 1 (120 paired questions, baseline SEL5+T = 0.817 = 98/120)

| # | Hypothesis | Result | McNemar | Verdict |
|---|---|---|---|---|
| E1-1 | ±2 context windows | **−9.2 pts** (87/120) | p = 0.027 | rejected — cheaper costs accuracy |
| E1-2 | constellation | +1.7 pts (100/120) | p = 0.804 | not confirmed |
| E1-3 | session drawers | **−2.5 pts** (95/120), 17 598 tok/q | p = 0.678 | not confirmed, and not cheaper |
| E1-5 | SEL5+T + 4-grams | **0.0 pt** (98/120), 7 gained / 7 lost | p = 1.000 | null — coverage gains did not convert |
| E1-6 | reader-written SQL over the raw haystack (FTS5 + LIKE, ≤3 rounds) | **−2.5 pts** (95/120), 2.3 queries/q | p = 0.720 | not confirmed — loses on assistant-recall questions (−45 pts there), gains on preference (+20) and temporal (+10) |
| E1-7 | reader prompt v2 — explicit counting, latest-date arbitration, preference answers, time arithmetic (from the v37 failure autopsy) | **0.0 pt** (98/120), 3 gained / 3 lost | p = 1.000 | not confirmed — the reader does not follow added method rules |
| E1-8 | evidence-pieces block: the 20 BM25-top lines of the haystack, dated and role-tagged, appended newest→oldest | **+1.9 pts** (mean 0.825 vs 0.806, 3 passes each) | t = 1.12, McNemar p = 0.45 | not confirmed — gains on multi-session (+10) and preference (+8), loses on temporal (−10) |
| E1-9 | E1-8 + every date annotated with its day ordinal `[jN]` (date arithmetic = integer subtraction) | **+1.5 pts** over 6 passes vs 6 (0.826 vs 0.811) | t = 1.03, p = 0.307 (question-level); pass-level p = 0.126 | not confirmed — 3-pass reading was +2.8 (p=0.105); the gain shrank with more passes. Temporal recovered in 3-pass reading only |
| E1-10 | E1-9 + reader prompt v2 (count aloud, latest date wins, preference answer, write the subtraction) — and PASSES THE BAR | **+4.3 pts** over 6 passes vs 6 (0.854 vs 0.811) | t = 2.46, p = 0.015 (question-level); pass-level t = 4.32, p = 0.0015; majority McNemar 7↑/2↓ (p = 0.18) | **stage-1 pass** — all six types up except single-session-user (flat); temporal 0.79→0.83, multi-session 0.60→0.69, preference 0.68→0.76, knowledge-update 0.83→0.87. Next: confirmation on a fresh sample |
| E1-10 (confirmation) | fresh sample seed 7, 120 questions, 3+3 passes — observations rebuilt | **+2.2 pts** (0.800 vs 0.778; p = 0.319) | pooled 240 questions (s42 + s7): **+3.3 pts, t = 2.31, p = 0.022** | partially confirmed — direction holds in both samples (+4.3 then +2.2); the effect is real but nearer +2–3 pts than +4 |
| E1-11 | two-pass reading — call 1 writes an EVIDENCE TABLE (date | speaker | verbatim quote | value | status), call 2 answers from the table + the E1-10 context | **s42: +6.9 pts** (0.881 vs 0.811; t=3.05, p=0.003; majority 11↑/2↓, p=0.023) — **s7: +6.1 pts** (0.839 vs 0.778; t=2.74, p=0.007; 11↑/2↓) | confirmed on both samples | the models' #1 mechanism works: making the reader write its own evidence rows before answering. vs E1-10 alone: +2.6 (p=0.12). All six types up |
| E1-12 | question-type routing — the 2nd-pass prompt switches by detected type (count / preference / time / update), regex router | **−3.3 pts** vs E1-11 (0.847 vs 0.881; t=−1.87, p=0.064) | regex router agrees with the gold type only 58% (pref) and 75% (time) | dead — the router mis-routes |
| E1-12b | same routing with the ORACLE type label (upper bound) | **−0.3 pts** vs E1-11 (0.878 vs 0.881; p=0.89) | — | dead — even perfect routing adds nothing on top of the two-pass table |
| E1-13 | exhaustive sweep for counting questions — every user line of all 48 sessions matching a question term, dated, in a BALAYAGE block (47 questions tagged) | **−0.3 pts** vs E1-11 (0.878 vs 0.881; p = 0.84) | swept questions 0.88→0.84, others 0.88→0.90 | dead — more evidence did not fix miscounting on top of the table |
| E1-14 | wider selection k=8 sessions (on top of E1-11) | +0.8 pts (0.889 vs 0.881; t=0.65, p=0.515) | — | no effect |
| E1-15 | verification pass — a third call re-checks the answer against the table (count, latest date, subtraction) | −0.6 pts (0.875 vs 0.881; p = 0.75) | — | no effect |
| E1-16 | role-aware packing — assistant turns truncated to 250 chars in ECHOS (on top of E1-11) | −1.9 pts (0.861 vs 0.881; t=−1.54, p=0.127) | — | negative, not kept |
| E1-17 | pre-computed count/date table — the core counts the evidence-table rows and dates and hands the numbers to the reader | −0.3 pts (0.878 vs 0.881; p = 0.76) | — | no effect |
| E1-18 | two clocks — relative dates resolved against the message date and annotated inline (yesterday → yesterday(2023-05-19)) | −0.8 pts (0.872 vs 0.881; t=−0.65, p = 0.52) | — | no effect |
| E1-19 | answer from the evidence table ONLY (no context) — the reader "around the answer, not the archive" | −2.5 pts (0.856 vs 0.881; t=−1.38, p = 0.17) | — | the context is still needed; but a pass costs 0.09 $ |
| E1-20 | verdict per row — the table adds a verdict column (INCLUS / PERIME / DOUBLON / PLAN / HORS-SUJET) and a RETENU: N line | −1.7 pts (0.864 vs 0.881; t=−1.42, p = 0.16) | — | no effect |
| E1-21 | quote extended to 40 words (format tweak of E1-11) | −2.2 pts (0.858 vs 0.881; t=−1.38, p = 0.17) | — | worse |
| E1-22 | status extended to 4 values (FAIT / PLAN / HYPOTHETIQUE / CORRIGE) | −0.9 pts (0.872 vs 0.881; p = 0.44) | — | no effect |
| E1-23 | GOÛTS block — deterministic regex on user turns (like / love / prefer…), injected for suggestion questions, plus "never answer no record" | +0.3 pts (0.883 vs 0.881; p = 0.84) | preference subset 0.75→0.82 (n=20) | rejected globally; the preference subset moves only |
| E1-24 | [jN] subtraction only — tell the reader to subtract the two day integers, never calendar dates | −1.4 pts (0.867 vs 0.881; p = 0.13) | temporal 0.87→0.83 | rejected |
| E1-25 | substring gate — drop evidence rows whose quote is not a substring of the context | −0.3 pts (0.878 vs 0.881; p = 0.76) | 0.05 rows dropped per question | rejected (the reader copies verbatim anyway) |
| E1-26 | ingestion LEDGER (entity \| attribute \| value \| event_date \| kind \| quote \| session_date, one line per mention, 1 flash call per 60k-char chunk) and the question's dossier replaces THEME | −3.9 pts (0.842 vs 0.881; t=−2.00, p = 0.047) | multi −0.15, temporal −0.07 | rejected — the ledger duplicates items ("acoustic guitar" vs "Yamaha FG800 acoustic guitar") so counting gets worse |
| E1-27 | same ledger dossier ADDED next to THEME instead of replacing it | −1.4 pts (0.867 vs 0.881; p = 0.46) | multi −0.12, knowledge +0.05 | rejected |
| E1-28 | cleaned ledger dossier — dedup by (entity, attribute, value, session_date) + values merged when one is a substring of another, cap 30, still replaces THEME | −3.1 pts (0.850 vs 0.881; t=−1.58, p = 0.12) | — | rejected — cleaning did not rescue the ledger |

**Lessons.** (1) The selector can get better without the final answer getting better: the
reading side is the bottleneck. (2) Cheap wins came from *what the reader sees* (verbatim
anchors, dates), not from *how many sessions* are retrieved. (3) A free stage 0 is worth
running before paying for stage 1, but it does not predict stage 1: of nine stage-1
hypotheses, one passed the bar (E1-10); confirmation on a fresh sample: +2.2 pts (p=0.32), pooled +3.3 pts (p=0.022) — real but modest. Ten tested now: E1-11 (two-pass evidence table written by the reader) is the clear winner, +6.9 and +6.1 pts on the two samples. (4) Letting the reader write its own SQL over the raw haystack
(the recursive-language-model idea) does not beat the fixed context: −2.5 pts (p = 0.72).
It helps on preference (+20) and temporal (+10) questions and loses on assistant-recall
questions (−45) — the fixed blocks (observations, recent sessions) carry what a bare
SQL session does not recover. (5) Telling the reader the method (count then answer, latest date wins, write the
subtraction) changes nothing: +0.0 pt (p = 1.00). The failure has to be fixed in the
context or the data, not in the instructions.
(6) Baseline noise, measured on 6 identical reruns with the cached observations:
97, 97, 96, 101, 96, 97 / 120 (mean 0.811, sd 1.9 questions — spread 96–101);
7 questions out of 120 flip from run to run. A single pass can be 2 pts off:
no single-pass comparison is reliable, take 3+ passes and compare the means.

## Reproduce

```bash
# stage 0, deterministic, no key, ~2–7 s on the 277 MB file
cargo run --release -p anima-bench -- lme longmemeval_s_cleaned.json
cargo run --release -p anima-bench -- lme longmemeval_s_cleaned.json --ngram
# → words 0.758 / 0.920 / 0.956 / 0.970 / 0.976 (recall@1,3,6,9,18)
# → +4-grams 0.832 / 0.932 / 0.962 / 0.972 / 0.986
```

The Rust bench is a faithful port of the Python Stage-0 scripts (`bench-publics/`,
kept in the French working repository): same stop words, same NFD→ASCII tokenization,
same BM25 (k1=1.2, b=0.75, 5-term expansion), same top-30 lines. Both produce identical
digits.

## Full LongMemEval-S run (25/12, n=500)

Configuration: the E1-11 two-pass pipeline (evidence table then answer), reader = deepseek-v4.1-flash, official judge prompt with the same model, observations built for all 500 questions (`diag_full/obs`).

**407 / 500 = 81.4%**

| type | n | acc |
|---|---|---|
| single-session-assistant | 56 | 0.982 |
| single-session-user | 70 | 0.986 |
| knowledge-update | 78 | 0.885 |
| temporal-reasoning | 133 | 0.774 |
| single-session-preference | 30 | 0.700 |
| multi-session | 133 | 0.677 |

Reference points (published, different readers/judges): full-context baseline 60.2% (GPT-4o); Zep 90.2% (gpt-5.4 reader and judge) / 71.2% (independent, GPT-4o); Mastra OM 94.87% (gpt-5-mini); supermemory 94.0% (Sonnet 5.5); Mem0 94.4%; ContextStream 96.8% (Opus 5.5); agentmemory 96.2%; ByteRover 92.8%.

## State after the « stars » cycle (25/12)

Full LongMemEval-S, n=500, E1-11 two-pass pipeline, reader deepseek-v4.1-flash, official judge prompt with the same model: **407/500 = 81.4%** (single-session-user 98.6 · assistant 98.2 · knowledge-update 88.5 · temporal 77.4 · preference 70.0 · multi-session 67.7).

Everything tried on top of E1-11 since (routing, sweep, k=8, verification, role packing, pre-computed counts, two clocks, table-only, verdict per row, quote 40 words, 4 status values, GOÛTS block, [jN]-only subtraction, substring gate, ingestion ledger replace/add/cleaned) was neutral or negative. Only E1-11 pays; the ledger path (E1-26/27/28) fails because the extraction injects duplicates on counting questions.

Threshold used during the « stars » cycle (« polishing »): any positive effect is kept. Under it the only candidate is the GOÛTS block: +0.3 pt overall (0.883 vs 0.881, p = 0.84), preference subset 0.75 → 0.82 (n=20).

Not kept: ingestion ledger; call-1 sharding (6–10 $ per run for an expected +2 pts); anticipatory cards; frontier reader (out of budget).

## E1-29 — the engine's own context, end to end (26 Dec)

The reading ledger the earlier cycles rejected ("ingestion ledger: not kept") came back as the
occurrence registry, and it is what closed the gap between the bench protocol and the product.

| Step | What changed | Score (LongMemEval-S, 500 q) |
| --- | --- | --- |
| v62 | core path: LLM extraction → `anima registre import` → registry read | 139/500 = 27.8 % |
| v64 | `anima contexte --large`: BM25 sessions, lines, 60k-char budget | 370/500 = 74.0 % |
| v64a | lines = ~240-char segments kept whole; budget shared over sessions | 385/500 = 77.0 % |
| v64b | + REPERES (first/last date, jN) + the 2 most recent sessions | 394/500 = 78.8 % |
| v65 | + OBSERVATIONS block (facts + occurrences from the registry) | 399/500 = 79.8 % |
| v68 | + clean ingestion (per-session, assistant included, 69.6 occ/q) + `--today` (question date) + dates `[jN]` | **420/500 = 84.0 %** |

The bug that cost the most: the context took the system date as "today", so every relative
duration (weeks/months ago) was computed from the wrong day (49 of 101 failures were temporal).

Remaining: multi-session 69.2 % and preference 63.3 %. The ingestion only sees 6–12 of the 53
sessions per question; a full-haystack ingestion would cost ~16 $ and ~5 h. Not run.

## Reader diagnostics (26 Dec) — what the reader actually receives

A strict check on the 24 temporally framed questions (longest non-stop-word of the gold
answer present in the context) gave 21/24, not 24/24: the earlier proof check only looked
at the *prefix* of the gold turns, which survives any truncation. Three answers were
absent: the sessions were cut to their first ~3 300 chars (80 000-char budget shared over
20 sessions), losing mid-session turns (chocolate cake, the Metropolitan, the Episcopal
Church).

Fix: when a session is longer than its share, keep half as the head (chronology) and fill
the rest with the session's BM25-best segments (chronological, `…` between cuts). Sweep on
the same 24 (keyword present in the context): default 21/24 · `--sessions 12` 20 · `--sessions 8`
22 · `--sessions 5` 20 · `--sessions 8 --k 40` 19 · `--k 60` 20 · `--sessions 3` 20 · `--sessions 4 --k 60` 20.
The Episcopal Church stays out in every setting: the question shares no word with the turn
(`religious activity` vs `Maundy Thursday service`).

LLM targeted run, same 24: 17/24 before, 17/24 (best segments only), 16/24 (head + segments),
17/24 (head + segments, `--sessions 8`) — all within the reader's run-to-run noise
(7 of 120 questions flip per run in the 500-question measurement). Conclusion cannot rest
on a single pass: take 3 passes per configuration. The open lever is the query side
(expansion: religious activity → service/church/Thursday), which the LongMemEval paper
measures at +6.8 to +11.3 pts on temporal questions.

## Query expansion (26 Dec) — the lever that moved the reader

The reader cannot use what is absent: with a bare BM25 the question "religious activity"
shares no word with the turn that answers ("Maundy Thursday service at the Episcopal
Church"). A cheap LLM expansion (one call, ≤ 80 output tokens, 8-12 words: synonyms,
places, verbs) appended to the question before `anima contexte` brings the answer back:
keyword-in-context 21/24 → 22/24 (Episcopal enters; "church, service, worship…").

Targeted LLM run on the same 24: six passes with expansion (18, 17, 19, 20, 18, 16) →
mean 18.0/24 against seven passes without it (17, 17, 16, 17, 18, 17, 18) → mean 17.14/24.
Permutation test on the means: p = 0.23 — the difference (+0.86 question) is NOT
statistically demonstrated; the only structural gain is « religious activity » (0→1 in
every pass). A BM25-weakness trigger was looked for and NOT found: matched segments and
top BM25 score do not separate the gains (mean 196 matched) from the losses (109) or the
unchanged (225 / 289). So no cheap trigger; expansion is either applied everywhere
(≈ 0.0005 $ per question) or not at all.

Where it lives: not in the deterministic engine — the caller (the agent) expands the
question and passes the expanded string to `anima contexte`; the window from the temporal
translator still applies. Scripts: `bench/scripts/expansion_test.py`,
`bench/scripts/cible_temps_llm_exp.py`. Next: 3 more passes per arm (0.4 $) to clear the
noise, and an expansion limited to questions where the first BM25 pass is weak.

## Temporal memory designs — what the field does about event dates (26 Dec)

- **SodaMem — Evidence-Grounded Temporal Graph Memory for LLM Agents** (arXiv
  2608.08055, Aug 2026): 92.8 % on LongMemEval-S (464/500, best of N=3) at $0.00161 per
  question with deepseek-v4-flash — the same reader model as our bench. FactEvents typed
  with mandatory provenance spans; three temporal axes — **mention time, occurrence time,
  validity**; a timeline-resolution layer that resolves relative dates at ingest; typed
  SUPERSEDES / CONTRADICTS / UPDATES edges; a validity gate (hard) but a **soft time
  window as a ranking bonus** (β = 0.3), not a filter; multi-tunnel recall (graph + BM25 +
  dense) fused by connection density; a **planner–reader loop** with tools (search,
  inspect, session_expand, timeline, count, compute) and a separate reader that cites
  evidence. Repo: github.com/SodaMem/SodaMem.
- **Beyond Dialogue Time: Temporal Semantic Memory for Personalized LLM Agents** (arXiv
  2601.07468): names the failure we hit — memories organised by dialogue time instead of
  their actual occurrence time, plus « temporal fragmentation » of point-wise memories.
- **Zep** (arXiv 2501.13956): bi-temporal knowledge graph (valid time + ingestion time),
  LongMemEval up to +18.5 %.

Reading for ANIMA: the event-date registry added today in `lecture.rs` is SodaMem's
*occurrence time* axis. The missing pieces it names are (1) resolving relative dates at
ingest, not at read time, (2) validity closure and supersession edges, (3) a planner–reader
loop with tools (session_expand, timeline, count, compute), (4) a dense tunnel next to
BM25.

## Counting — what the field says (26 Dec)

- **TallyMem — When Agent Memory Needs to Compute: Evidence Access and Executable
  Aggregation** (arXiv 2610.19474, Oct 2026): a reader given all 150 steps of a trajectory
  still miscounts five of eight action types; on a fully visible history accuracy falls
  from 100 % at ~14 events to 80 % at ~53 (the *aggregation load*). TallyMem separates
  deciding WHAT to count from counting: before the question it builds an **event ledger**
  from the trajectory; at question time a model writes an **event specification** (scope,
  event predicate, operation) and a **deterministic executor** evaluates it over the
  whole ledger; count / list / first / last + supporting step IDs join the evidence.
  Gains: +13.8 points exact match on MINTEval (Qwen3-32B 35.2 → 49.0), controlled probe
  82.8 → 93.8 %, AMA-Bench +1.3. Residual errors are mostly bad event specifications.
- **Understanding Counting Mechanisms in Large Language and Vision-Language Models**
  (CVPR 2026): counting is a separate, fragile ability (tokenisation, item aggregation).
- **Same Ranking, Different Winner: How Scoring Targets Shape LLM Memory Benchmarks**
  (EMNLP 2026 findings): which stored form gets retrieval credit (raw turn / extracted
  fact / canonical) silently changes benchmark conclusions — state the scoring target.

For ANIMA: our numbered REGISTRE DES OCCURRENCES is the ledger; the missing half is the
spec + deterministic execution — the reader says what to count (key, exclusions,
operation), code counts over the ledger, the reader answers with the count and the IDs.

## Literature pointers (27 Dec) — outside work worth knowing

A reading of « The Hedonic Treadmill of Agentic Memory » (Parth, @parthmig, X article,
26 Dec 2026: https://x.com/parthmig/status/2136893737414295684) that lines up with what
we measured — and where it does not.

- **Keep the raw log, make every layer above it swappable.** The article's answer to
  « how do you know today what will matter later? » is that you cannot; make a wrong
  guess cheap to fix. Same as our journal-as-truth.
- **MemGPT (Packer et al., 2023): 32.1 % correct with a summary of the history vs
  92.5 % when the agent can search the full history.** A summary is a guess; search is
  not. (Their headline number — not re-run here.)
- **Three tiers proposed:** a small always-loaded cache of facts, an index into the log,
  the full log at the bottom → our wake packet + index + journal.
- **« Dreaming » (Anthropic, agent memory post):** between sessions, re-read transcripts,
  fix wrong notes, file the rest (sometimes into a wiki). Same idea as our consolidation
  cycle (issue #11).
- **Counterpoint — Hatchery, « The bitter lesson for agent memory »:** a pre-written
  summary is a guess about future questions and loses what it did not guess. In their
  test a dreamed wiki on top of raw logs helped Sonnet 5.5 and did nothing for
  Opus 5.5. → keep the raw log as the safety net.
- **Keyword search:** Hugging Face recall-eval — keyword search misses the answer in its
  top 30 for 19–33 % of questions → an argument for the hybrid retrieval (issue #9).
- **Adaption, better agent memory:** the biggest gains were on facts that had changed
  and on user preferences → our supersession chains (#10) and TypeFait::Preference (#8).
- **Opus 4.7 / 5:** merely mentioning that a memory folder exists gave a real boost, and
  strict rules (« save only your failures ») hurt. Reliable workflows still need a
  system; over-engineering memory does not.
- **Small idea to keep:** when nothing is relevant, the tool should say so instead of
  returning the closest match.
- **Still to read:** Letta « Why memory isn't a plugin »; Anthropic « context
  engineering » (context rot); Google « sleep framework » (weights = shared knowledge,
  token-space text = yours).


## v82 — the engine after the 27/12 additions (full 500, 27 Dec)

Configuration: `anima contexte --large --today <date>` on main — entities, stemming,
preferences, temporal window, date and occurrence registries, local occurrences
(Qwen3.5-9B, 46 per question) — two-pass reader, judge = reader model, official prompt.

**425/500 = 0.850** (v68: 420/500 = 0.840; +5). By type: knowledge-update 73/78 (0.936, −2)
· multi-session 95/133 (0.714, +3) · single-session-assistant 51/56 (0.911, −4) ·
single-session-preference 22/30 (0.733, +3) · single-session-user 68/70 (0.971, 0) ·
temporal 116/133 (0.872, +5). Paired: 33 gained / 28 lost — net +5, inside the noise.
Cost 2.45 $; context 76,621 chars ≈ 19,200 tokens per question.

Third-party judges on the same answers: **Claude Sonnet 5.6 385/500 = 0.770**
(preference 2/30) · **Gemini 4 Neon 406/500 = 0.812** (preference 12/30). Gemini needs
`max_tokens ≥ 400`: with 80 the reasoning fills the budget and 462/500 answers come back
empty (that first run cost 0.94 $ for nothing).

**Oracle, current protocol** (gold sessions only, same reader, same two-pass):
**457/500 = 0.914** — knowledge-update 76/78 · multi-session 110/133 (0.827) ·
assistant 56/56 · preference 24/30 (0.800) · user 68/70 · temporal 123/133 (0.925).
> ⚠ 28/12 — même oracle avec le moteur du jour (routeur de section actif) : **434/500 = 0.868**
> (essai 27 : 37 perdues, 14 gagnées contre ce 457 ; contexte 41 784 → 19 151 chars). Le routeur
> repasse derrière `ANIMA_ROUTEUR=1` (défaut : sans routeur, comportement du 27/12).

The old 0.858 oracle predates the evidence table: the ceiling of today's protocol is
0.914, and the engine is 32 questions below it (15 of the gap in multi-session).

Two targeted prompts on the exact v82 context (one change each):
- preference, SYS_REC (v73c): **29/30** vs 22/30 standard → +7;
- counting, SYS_COMPTE (v80) on the 38 counting failures: **9/38 recovered** → +9.

Projection if both were routed: 425 + 7 + 9 = **441/500 = 0.882** (upper bound, not a
measure). Costs: T1 2.45 $ · Claude 0.38 · Gemini 1.40 · oracle 1.41 · T3 0.07 · T4 0.19
(+0.94 lost on the broken Gemini run).


## T5 — best-of-3 vote (27 Dec, stage 1)

Answer sampled 3× at T=0.6 on the same table and same context; a voter (T=0) picks the
majority answer; judged with the official prompt.

- 120-question sample (75 v82 failures + 45 random successes): vote **56/120 = 0.467**
  vs 45/120 = 0.375 for v82 on the same questions → 13 gained, 2 lost (0.64 $).
  But the sample is biased (62 % failures against 15 % in the 500).
- 100 random successes of the v82: vote **94/100** → **6 lost** (0.58 $).
- Projected to 500: 425 + 13 − 25.5 ≈ **412 = 0.825**. The samples differ on 85/120
  (voting is always triggered); the reader is not stable on answers it got right.
  **Rejected as a lever** — a cast vote loses on the successes more than it gains on the
  failures. Cost 1.22 $.


## T6 — tool-using planner–reader loop (27 Dec, stage 1)

The 75 v82 failures: same context, same table, same answer prompt, same judge, plus a
planner that could call up to 2 tools per round for 2 rounds (`chercher` / `compter` /
`date`), then the table and the answer were recomposed with the tool results.

**15/75 = 0.200** — but the planner asked for a tool on only **8/75** questions:
**2/8 with tools** (25 %) vs **13/67 without tools** (19 %, purely re-judging noise —
re-running the same prompt at T=0 flips the judge on ~17 % of the questions sitting on
the boundary). No measurable effect; the planner rarely sees that something is missing.
Cost 0.53 $.


## T8 — A/B entity expansion in the large context (#27), 27 Dec

The 133 multi-session questions, same home, same reader, same judge; A = `--large`
(entity co-mention expansion), B = `--large --sans-liens` (new flag path:
`contexte_large_pour_avec(..., expansion)`).

**A 96/133 = 0.722 · B 92/133 = 0.692** → +4 net (6 gained, 2 lost), McNemar exact
p = 0.29 — not demonstrated. Context size differs by only ~90 chars on average: entity
expansion adds a handful of lines. Typed-link expansion (`liens::from_events`) has no
matter on this bench (no typed facts in the haystack) — #27 stays open for that half.
Cost 1.20 $.


## Routing the targeted prompts (27 Dec) — the router is the hard half

Two prompts that pay on the v82 context: SYS_REC on preference questions (29/30 vs 22/30)
and SYS_COMPTE on counting (9/38 failures recovered). Can a router pick the right one?

- **preference** — positive motif (recommend\w* | suggest\w* | advice | tips | any ideas |
  what should I | what do you think | do you think | could there be | what would you)
  minus a past-tense motif (you recommended/suggested | remind me | what was the name |
  previous chat | last time) → **30/30, 0 false positive on the 500** (precision 1.0,
  recall 1.0). E1-12's regex agreed only 58 %: it matched "would / like / favorite",
  and the assistant-typed "the restaurant you recommended" looks like a preference too —
  the past marks it.
- **counting** — form-based (how many | how much | total number | number of) →
  **212 questions**, spread across types (multi-session 111, temporal 55, KU 43, …): the
  gold type is not the unit. The numbered occurrence registry is in the context
  (checked 3/3).
- **what routing costs** — SYS_COMPTE on 60 random v82 counting successes → 59/60
  (1 loss) → ~3 losses projected on the 174. Net **+6** (+9 − 3) instead of +9.
- **full routing projection** — 425 + 7 + 6 = **438/500 = 0.876** (0.882 before loss cost).

Literature: Adaptive-RAG (a classifier in front of the pipeline), query routing for RAG
(arXiv 2505.23052), Mem0 context engineering (LLM-based intent classification) — same
principle, a cheap router measured by its precision. Here rules suffice for preference,
and counting is a form of the question, not a type.


## T9 — the router in front of the protocol (27 Dec, full 500)

Routes: preference 30 (SYS_REC, one pass) · counting 212 (SYS_COMPTE) · standard 258
(the v82 protocol). Same context, same reader, same judge.

**429/500 = 0.858** (v82: 425 = 0.850). Paired: 13 gained, 9 lost, McNemar p = 0.52.

- **preference 22 → 29** (+7) — the whole gain is here, zero loss on the 30.
- **counting 174 → 174** (5 gained, 5 lost) — the T4 +9 did not reproduce; the count is
  stable at the aggregate with the registry prompt (v90: 59/60 on 60 random successes).
- **standard 229 → 226** (1 gained, 4 lost) — re-judging noise.

Cost 2.27 $. Note: the reader judge is indulgent on preferences (29/30); the third-party
judges on the same answers are not (T3: Claude 10/30, Gemini 21/30).

Third-party judges on the same v91 answers: **Claude 390/500 = 0.780** (preference 10/30)
· **Gemini 409/500 = 0.818** (preference 19/30) — both up vs v82 (385, 406), and both see
the preference jump (2→10, 12→19).


## T7 — strong reader on the engine's own context (27 Dec)

Claude Sonnet 5.6 reads through the v82 context and the same two-pass protocol (evidence
table then answer); the judge stays the cheap reader (official prompt).

- **the 75 v82 failures: 42 recovered = 56 %.** By type: preference 8/8 · temporal 10/17
  · knowledge-update 3/5 · multi-session 19/38 (50 %) · assistant 1/5 · user 1/2.
- **60 random v82 successes: 59/60 kept (1 loss, 1.7 %)** → ~7 losses projected on 425.
- **projection: 425 + 42 − 7 = 460/500 = 0.920** (oracle 0.914). The reader is the
  bottleneck, not the context.
- cost: ~0.145 $/question at this context size → 500 questions ≈ 72 $; escalation (the
  strong reader only on the questions the cheap one is unsure about) is the only way to
  make it affordable, and needs a confidence signal (not built yet).
- first attempt lost 17.29 $: with `max_tokens=70` the model's reasoning filled the budget
  and 81/120 answers came back empty (same trap as Gemini at 80); rerun with 400 tokens.
  Lesson for the bench scripts: always a `if __name__ == "__main__":` guard — an import
  reran the whole run once.


## The 27 Dec campaign — what it taught (one page)

What the engine is worth today, with its own context and the cheap reader: **429/500 =
0.858** (standard prompts 425 = 0.850). Third-party judges on the same answers: Claude
0.780, Gemini 0.818. The ceiling of the current protocol (gold sessions): **457 = 0.914** (28/12, routeur actif: 434 = 0.868 — voir essai 27).

Two things paid:

1. **The preference router + SYS_REC**: 22 → 29 on the 30 preference questions, seen by
   all three judges (reader 29, Claude 10, Gemini 19). +7 questions, the only lever that
   moved the total.
2. **A strong reader on the same context** (Claude Sonnet 5.6): 42 of the 75 v82 failures
   recovered (56 %), 59 of 60 successes kept → **projected 460/500 = 0.920**. The reader
   is the bottleneck, not the context.

What did not pay (all measured, all written):

- best-of-3 vote: +13 on the failures, −6/100 on the successes → projected 0.825;
- tool-using planner–reader: tools requested on 8/75, no effect (re-judging noise ~17 % on
  boundary questions);
- entity expansion in `--large` (#27): +4/133, McNemar p = 0.29;
- SYS_COMPTE on counting: 9/38 on the failures but 174 → 174 on the 212 in the full run;
- routing the counting prompt: flat; the counting subset stays at 0.821.

Numbers to quote with care: +4 on the full run is inside the judge noise (McNemar p = 0.52);
the 0.920 is a **projection** (42/75 and 59/60), not a full run.

Cost of the campaign: ~51 $ of 57 $, of which 17.29 $ lost on one strong-reader run
(`max_tokens=70` let the reasoning fill the budget: 81/120 empty answers) and one
accidental rerun (a module-level `if __name__` guard was missing).

What is left: escalation (the strong reader only on low-confidence questions — needs a
confidence signal), counting (212 questions, 0.821), multi-session (0.699), the preference
answer rubric for third-party judges (#44), the audit (#39).
