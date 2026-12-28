# Engram — conditional memory and its table: what it is, what ANIMA could take

*28 Dec 2026. Sources: DeepSeek-AI & Peking University, « Conditional Memory via Scalable
Lookup: A New Axis of Sparsity for Large Language Models », arXiv 2601.07372 (v1 12 Jan
2026, v2 12 Jul 2026); code `github.com/deepseek-ai/Engram`; vLLM docs `features/engram`;
SemiAnalysis / InferenceX, 18 Sep 2026; EngramEdit arXiv 2610.10533 (7 Oct 2026);
« Let the Gate Decide » arXiv 2610.35985 (26 Oct 2026). Name collision: `engram.so` /
`softmaxdata/engram` is another thing (§7).*

**The question.** Is the notion of engram — and above all how its table works — useful for
ANIMA Studio?

**The short answer.** The table, no: its rows are learned inside a transformer; ANIMA has
no model and no training, and its memory is a journal, not a table of weights. What
surrounds the table, yes: (1) a **gate** that scales every retrieved memory by its fit
with the current context and silences it when it does not fit — **tested 29 Dec and
rejected at stage 1** (dropping weak lexical lines costs 10 points, §6 bis); (2) an
**allocation rule** — the budget split between static memory and the reader's computation
has an optimum, and it is set by the question type; (3) a strong external confirmation of
our two theses (verbatim lookup beats reconstruction; the memory answers, the model
narrates).

## 1. The notion

An « engram » is, in neuroscience, the physical trace a memory leaves in the brain
(Richard Semon, 1904; K. Lashley; the engram-cell work of Josselyn, Köhler & Tonegawa since
2015): a small set of neurons activated at learning, reactivated by the right cue, and
sufficient to bring the memory back. The word means « the trace » — it does not by itself
say how a machine should store one.

In AI in 2026 the name is carried by three unrelated things: DeepSeek's **Engram** module
(the one that has a *table*, and the subject of this note); a persistent-memory product
`engram.so` / `github.com/softmaxdata/engram`; and a memory submodule inside the SelfClaw
runtime. Only the first is a new mechanism; the second is the nearest neighbour to ANIMA as
a product (§7).

## 2. What DeepSeek's Engram is

A module plugged into chosen layers of a transformer. It separates two kinds of work:
**conditional computation** (MoE experts, which compute context-dependent reasoning) and
**conditional memory** (Engram, which *looks up* fixed, local, stereotyped patterns — a
named entity, a formulaic phrase — instead of rebuilding them through layers of attention).
One lookup per position, O(1): scaling the table adds capacity without adding FLOPs per
token. In DeepSeek-V4.1-Flash there are two such layers, ~384 M rows each, 256-byte FP8
rows — about 200 GB of table alone (~104 GB in MXFP4). DeepSeek V4.1 is the family of our
bench reader.

## 3. How the table works — the mechanism, in six steps

1. **Tokenizer compression.** Before hashing, tokens are collapsed to a canonical form
   (NFKC, lowercase, diacritics stripped, whitespace collapsed): « The », « the », « THE »
   index the same row. 23.4 % fewer ids for a 128k tokenizer.
2. **Suffix n-grams.** For each position, the last n tokens (n = 2, 3 in the 27B model; n
   up to N−1) are the key.
3. **Multi-head hashing.** For each (order n, head k) pair there is its own table of prime
   size, its own bucket range, and an independent multiplicative-XOR hash. K = 8 heads.
   Ranges are disjoint across pairs, so two keys that collide in one head do not collide
   in another: a full collision is negligible. The 8 retrieved rows are concatenated into
   the memory vector **e** (dim 1280). Table sizes: 2.26 M slots (27B model), 7.24 M (40B).
4. **The gate.** **e** is a context-free prior, possibly noisy (collision, polysemy). The
   current hidden state **h** — which has already read the global context through attention
   — is a query; **e** is projected to a key and a value;
   α = σ(RMSNorm(h)·RMSNorm(W_K e)/√d). If the retrieved pattern contradicts the context,
   α → 0: the memory is suppressed, not injected. One gate per residual branch (mHC, M = 4),
   one shared value.
5. **Injection.** `hidden += gate · value`, at a few layers only — layers 2 and 15 for the
   27B model (2 + 6 in the ablation). Early enough to offload the low layers from
   rebuilding local patterns; late enough that the gate has enough context to be sharp.
   Two small modules beat one big one.
6. **Deterministic addressing.** The index depends only on the token ids, before the
   forward pass → rows can be prefetched from host DRAM while earlier layers compute. A
   100B-parameter table offloaded to CPU: −2.8 % throughput. Training is gradient descent
   on the tables (262 B tokens); nothing is « written » at inference.

What the table is **not**: a database. No insert, no delete, no version, no validity date.
Editing a fact is an open research subject (EngramEdit, 2610.10533: update shared n-gram
rows, penalise rows shared by many facts; near-perfect single-fact edits, unrelated
knowledge preserved).

## 4. What the paper measured (the numbers that matter here)

- **U-shaped allocation.** At fixed total and active parameters, the split between MoE and
  Engram has an optimum: ρ ≈ 75–80 % MoE, 20–25 % memory (val loss 1.7248 → 1.7109 at
  10B). Pure memory cannot replace computation; pure computation overpays to rebuild what
  a lookup could serve. Stable across two compute budgets; replicated by SemiAnalysis at
  6e18 FLOPs.
- **Log-linear gains with slots**, no saturation over the range tested (2.6e5 → 1e7 slots).
- **Iso-param, iso-FLOPs, 27B**: MMLU +3.4, CMMLU +4.0, BBH +5.0, ARC-C +3.7,
  HumanEval +3.0, MATH +2.4, DROP +3.3, GSM8K +2.2 — larger on reasoning, code and maths
  than on knowledge.
- **Long context**: Multi-Query NIAH 84.2 → 97.0; Variable Tracking 89.0 vs 77.0. Looking
  up local patterns frees attention for the global context.
- **Ablation**: branch-specific fusion, context-aware gating and tokenizer compression
  carry the gain; the depthwise conv is marginal; 4-grams dilute a fixed budget.
- **Suppression**: factual knowledge keeps 29–44 % of its score, reading comprehension
  81–93 %. The table is where facts live; the backbone reads.
- **SemiAnalysis**: gates light up names, code fragments, boilerplate; the table stores
  what the objective rewards, not what deserves remembering; removing Engram reroutes the
  experts (not a detachable dictionary). **GateRQ (2610.35985)**: removing Engram from
  V4.1-Flash costs 36.8 PopQA points; refining rows by access frequency is worse than
  random — the gate, not the frequency, ranks the rare long-tail lookups.

## 5. Does the table transfer to ANIMA Studio? No — and why

1. **Rows are learned.** A row is the by-product of 262 B tokens of gradient descent
   inside the model. A hash table of unlearned rows is noise; ANIMA has no training loop
   and « zero LLM in the core » is a principle, not a gap.
2. **Memory model differs.** Engram is parametric, static, not writable; ANIMA is external,
   symbolic, event-sourced — supersession is a new event, never an edit. That is a
   strength, and EngramEdit's difficulty shows the price of the other choice.
3. **Lookup is already solved here.** ANIMA's retrieval is an inverted index (SQLite FTS5,
   words + 4-grams, lowercase + `remove_diacritics 2`) — the canonicalisation of §3.1 is
   already there, and lookup is O(1)-ish. Nothing to gain from hashing buckets.
4. **The reader already has Engram.** The bench reader (DeepSeek V4.1 Flash) carries Engram
   layers; the static lookup is already on the other side of the prompt.

So: nothing to import from the table. What transfers sits around it.

## 6. Worth taking — in order, with the free test

1. **A gate, not a table — inject only what fits, silence what does not.** ANIMA has the
   deterministic pieces (`affinite()` lexical + e5 similarity with thresholds, the
   « Confiance faible » line) but **no per-line support label in the code today** —
   `appui` was an idea, not a shipped signal (correction, 29 Dec). Engram's contribution
   is the second half of the gate: **a line that matches weakly must be silenced, not
   shown** — the reader should not have to ignore it. Tested 29 Dec (§6 bis): the gate as
   specified is **rejected** — it cuts 21 % of text but costs 10 points.
2. **Allocation rule — the budget has an optimum, set by the type.** Engram: 20–25 % static
   memory against 75–80 % computation at fixed budget; too much memory loses reasoning
   capacity, too little loses facts. ANIMA's budget today is one size
   (`topic_budget_tokens`, `contexte_large`); the question type should set the split —
   counting / order / preference → ledger or executor (`reponse.rs`), lookup → facts,
   multi-session → sessions. Tested 29 Dec (§6 bis, test 2): **flat, no type gain at
   stage 0**; halving the cap (80k → 40k chars) costs 2 points (86 → 84 / 100, ns).
3. **The two theses get a mechanism.** NIAH 84.2 → 97.0 when local patterns are looked up
   instead of rebuilt, and the 29–44 % / 81–93 % split, are the strongest external argument
   for « verbatim beats paraphrase » (+24 pts) and « the memory answers, the model
   narrates » (TallyMem, `RESEARCH_CROSSINGS` A). Routing consequence: a factual question
   takes the memory lane; a comprehension / aggregation question takes the executor lane,
   not more facts.
4. **Collision = our near-duplicates.** Engram spends 8 heads on one collision probability;
   our stress test on near-identical topics is 3/7. Lesson: a candidate that collides under
   one view (lexical) must be separated by another view (date, entity, type) — require
   **agreement of two views**, not a bigger weight on one. We already fuse BM25 + dense
   (RRF, essai 25); the test is to demand consensus on that stress set.
5. **Frequency is the wrong signal — the gate decides.** GateRQ: refining rows by access
   frequency is worse than random; the gate ranks the rare long-tail. This is the external
   double of our own audit note: `recalls.json` counts *calls*, not *successful uses* →
   `heat` = « how often asked », not « how often served ». Take: an
   `effective_salience`-style « proven usefulness » only from an outcome, never from a
   counter of lookups.
6. **Deterministic addressing → prefetch**: real, but our retrieval is 39–58 ms against a
   reader call in seconds. Argument for the disposable-index design, not a lever now.

## 6 bis. Test 1 — run 29 Dec 2026 (stage 0 free, then stage 1 paid)

### Stage 0 — free, no model call (500 contexts)

Script: `bench/scripts/stage0_gate_bullets.py` — 500 LongMemEval-S contexts rebuilt the
v82 way (`anima contexte --large --today`, same import), 51 s, 8 threads. **Support** of a
bullet line = number of distinct question words (≥ 3 letters, stop words removed, accents
folded) that the line contains; **weak** = support ≤ 1; **gate** = drop weak bullet lines
of `OBSERVATIONS`, `LIGNES RETENUES`, `REGISTRE DES DATES`, session blocks untouched.

| measure | value |
|---|---:|
| bullet lines served over 500 contexts | 56,195 |
| — OBSERVATIONS / LIGNES / REGISTRE | 9,290 / 42,481 / 4,424 |
| weak (support ≤ 1) | 48,193 = **85.8 %** (91 % / 84 % / 94 %) |
| context text removed by the gate (median) | **21.0 %** (max 31.1 %) |
| gold answer string in the full context | 273 / 500 |
| — in a bullet line | 245 / 500 |
| — only in weak bullet lines | 52 / 500 |
| gold answer string still in the context after the gate | **269 / 500** (4 lost) |
| gold session included in the context | 493 / 500 |

Read it for what it is: the gate costs a fifth of the text and almost no gold string
(4 of 500 lost), but it does **not** say the reader answers better — that is stage 1.

### Stage 1 — paid read (100 questions, both arms on the same context)

`bench/scripts/stage1_gate_ab.py`: 100 LongMemEval-S questions, stratified by type, seed
20261229; reader `deepseek-v4.1-flash-1214`; same protocol as v82 (evidence table →
answer → official judge); 600 calls, 3 min 32 s, **$0.88**.

| arm | right answers | |
|---|---:|---|
| full context (v82) | **86 / 100** | 0.860 |
| gate (weak bullet lines removed) | **76 / 100** | 0.760 |

Paired: full-only 11, gate-only 1. Chars cut: 21.1 % (median), the same as stage 0.
By type: temporal-reasoning 25 → 20, multi-session 18 → 16, knowledge-update 16 → 14,
preference 4 → 3, single-session-user 14 → 14, single-session-assistant 9 → 9.
The 11 flipped questions are counting / order / date questions (« how many times did I
bake », « order of the three trips », « how many days ago did I buy »).

**Verdict: rejected.** The lines the gate removes are the many mentions a counting or
temporal question needs; each shares ≤ 1 word with the question, so « weak lexical
support » is not noise — it is the evidence envelope. Engram's gate is learned from the
hidden state, not a word-count proxy: the analogy does not survive the reader. Do not
retry this gate as is; if the idea comes back, it must be a per-type rule (keep every
mention for counting / temporal questions) and tested at stage 1 again.

### Test 2 — allocation by type and budget (29 Dec 2026)

**Stage 0 — free, 500 questions.**

1. Session recall@k by type (`anima-bench lme --ngram --ks 1,3,6,9,12,18,24,32,40`, 7 s):

| type | @1 | @3 | @6 | @9 | @12 | @18 | @24 |
|---|---:|---:|---:|---:|---:|---:|---:|
| knowledge-update | .923 | .987 | .987 | .987 | .987 | 1.000 | 1.000 |
| multi-session | .797 | .947 | .962 | .970 | .970 | .985 | .985 |
| single-session-assistant | .982 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 |
| single-session-preference | .433 | .600 | .800 | .833 | .867 | .900 | .900 |
| single-session-user | .843 | .986 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 |
| temporal-reasoning | .835 | .902 | .947 | .970 | .977 | .985 | .985 |
| GLOBAL | .832 | .932 | .962 | .972 | .976 | .986 | .986 |

The need differs by type (single-session-assistant saturates at @3, preference climbs to
@18), but 4 of 6 types are full at @6.

2. Budget curve inside the context (`bench/scripts/stage0_budget_types.py`, 500, 3 min):
   the `--large` context is pinned at 80 000 chars (a constant `MAX_CHARS`); scaling
   `--sessions/--k` 0.5× / 1× / 1.5× only reallocates (sessions 11 / 21 / 30, bullet
   lines 75 / 119 / 162, text 75.9 / 79.9 / 80.9 kc). Gold string in context: .550 / .546
   / .552; gold session: .982 / .986 / .992. **Flat — no U and no type threshold to
   exploit at stage 0.**

**Stage 1 — paid read, 100 questions, cap halved.** New knob `ANIMA_MAX_CHARS` in
`lecture.rs` (default 80 000; 40 000 halves the session text, bullet list untouched:
22 sessions, 112 bullets, 40.4 kc instead of 78.1 kc). Script `bench/scripts/stage1_budget_ab.py`,
same sample and protocol as test 1, $0.75.

| arm | right answers | |
|---|---:|---|
| full cap 80 000 (78 kc) | **86 / 100** | 0.860 |
| half cap 40 000 (41 kc, −47 %) | **84 / 100** | 0.840 |

Paired: full-only 6, half-only 4 (McNemar exact p = 0.75, not a difference). By type:
preference 5 → 4, temporal 24 → 23, the other four identical. **Reading**: the budget is
flat from 40 k to 80 k chars, not a U — halving the reading text is nearly free at
n=100 (−47 % of reader input for −2 points, within noise). The Engram optimum does not
show at our scale.

**Third point — cap 24 000 chars ($0.62, same 100 questions).** full 87/100 → cap24
**80/100** (full-only 7, cap-only 0; multi-session 19 → 14). Too low: the bullet lists
alone take ~20 k chars, so almost no session text is left.

**Decision (29 Dec).** Default cap set to **40 000 chars** (`lecture.rs`,
`unwrap_or(40_000)`; `ANIMA_MAX_CHARS` overrides, 80 000 = old default, now pinned in
the bench scripts). Curve on the same 100 questions: 80 k = 86, 40 k = 84 (ns), 24 k =
80 → **−47 % of reader text for −2 points; 24 k rejected**. Rebuild done, 31 lecture
tests pass.

## 7. The other Engram — the one that looks like ANIMA

`engram.so` / `github.com/softmaxdata/engram` (MIT): a portable context database — atomic
**bullets** typed `fact, decision, strategy, warning, procedure, exception, principle,
episodic`, a concept graph (bullets + edges + schemas), a **core memory** slot (≤ 512
tokens, always prepended), and two calls: **commit** (an LLM « Reflector » extracts
bullets from raw text) and **materialize** (core memory → intent anchor → schemas → bullets
ranked by relevance × effective_salience × recency, re-ordered by **MMR**, + worked
examples). Its bullet row:

```
effective_salience = salience × (0.5 + hit_rate)     # hit_rate = hit_count / recall_count
lifecycle_state: active | archived | purged
```

That is the closest product to ANIMA Studio we have looked at (typed facts, salience, token
budget, contradiction resolution, consolidation, schemas). What it has that we do not, and
that is cheap to think about:

- **MMR diversity at recall** — a greedy rank fills the budget with near-duplicates; MMR
  (`λ·relevance − (1−λ)·max sim to picked`) is a direct answer to our 3/7 stress test.
  Free, deterministic, no LLM.
- **Outcome-weighted salience** (`effective_salience`) — the usage loop our audit says is
  missing (`heat` counts calls, not successes). Needs an outcome signal; we have none yet.
- **Worked example** when the query resembles a past raw input — a lever against repeated
  questions.
- **Core memory slot** — a small always-prepended summary; our wake packet already plays
  this role at session level.

What we have that it does not: the hash-chained journal, the proof status, no LLM in the
core, local files, the benchmark. Its commit is an LLM call (cost, paraphrase risk) where
ours is an event.

## 8. Verdict

Engram (DeepSeek) is a different answer to the same question ANIMA asks — where do static
facts live so they do not cost reasoning? They put them in the model's tables; ANIMA puts
them in a journal outside, read verbatim. Their measurement is the best external evidence
for our theses; their table is not a component to import. Both levers around the table
were tested on 29 Dec. The **gate** (stage 0 then stage 1, 100 questions, $0.88) is
**rejected**: dropping weakly matching lines costs 10 points (86 → 76 / 100). The
**allocation by type** (stage 0 on 500, then stage 1 cap halved, $0.75) is **flat**: no
per-type threshold; and the cap curve is 80k = 86, 40k = 84 (ns), 24k = 80 → the default
is now **40 000 chars** (−47 % of reader text for −2 points, $1.37 in total). The
homonym product is the one to read for **MMR** and outcome-weighted salience.

## Sources

- arXiv 2601.07372 — https://arxiv.org/abs/2601.07372
- Code — https://github.com/deepseek-ai/Engram
- vLLM — https://docs.vllm.ai/en/latest/features/engram/
- SemiAnalysis / InferenceX, 18 Sep 2026 —
  https://inferencex.semianalysis.com/blog/engrams-embedding-entendre-codesign
- EngramEdit — https://arxiv.org/abs/2610.10533
- Let the Gate Decide — https://arxiv.org/abs/2610.35985
- softmaxdata/engram — https://github.com/softmaxdata/engram · https://engram.so/
- S. Josselyn, S. Köhler & S. Tonegawa, « Finding the engram », Nat. Rev. Neurosci. 16, 2015.
