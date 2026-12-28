# Research crossings — what we know, what joins with what (28 Dec 2026)

The pattern in our own numbers: every family that still loses points is an
**aggregation** (multi-session 0.699, counting 0.821, temporal ~0.83), the ceiling of the
reader-on-context protocol is the oracle **457/500 = 0.914**, and the time of the strong
reader (0.920 projected) is the same wall. (28/12: 434 = 0.868 with the section router on — essai 27.) The theory stands: **the memory answers, the
model narrates** (ledger → executor → narration). So the question of this note: what
already exists here, and what outside work meets it?

## 1. Our threads (already written, already measured)

| # | Thread | Where | What it says | What it still lacks |
|---|---|---|---|---|
| A | Runtime answers | `reponse.rs` (somme, comptage, ordre) wired in `lecture` | the code can answer from the typed registry; 47/47 with the gold ledger | the **event spec** (who writes the predicate), and the upstream (without the oracle: 8/47) |
| B | Ledger of typed occurrences | `registre.rs`, REGISTRE DES OCCURRENCES, REGISTRE DES DATES | the journal is the truth, the registry a view; `[jN]` dates | event class = yes/no per candidate; dates of events resolved at ingest |
| C | Section router | `lecture::router` (28 Dec) | −57 % chars, cost per right answer ÷1,9, 25/45 vs 27/45 | word matching only (flew ↛ flight); no type routing; no dense lane |
| D | Preference router + SYS_REC | v73c, `preferences.rs` | 30/30 routing, 0 false positive; 22→29 on the 30 preference q | third-party judges disagree (10/30, 19/30) |
| E | Time | `temps.rs`, ALGEBRE_TEMPS, `[jN]` | `comprendre(question, today)` → window; 84 % after fix | relative windows not applied by the reader (essai 17: 301) |
| F | BM25F + 4-grams + entity expansion | `index.rs`, `lecture.rs` | 4-grams lift recall .758→.832; entity expansion +4/133 | no dense tunnel; expansion trigger not found |
| G | Registry split, supersession, shared spaces | `liens.rs`, `facts`, `espaces` | update/contradiction edges | validity rules; STALE-like conflict tests |
| H | Retention, dormancy, health, emotional salience | `oubli.rs`, `docteur.rs`, `chaleur.rs` | lifecycle, doctor, charge | consolidation cycle never ran on a real haystack |

Crossing inside our own material (nothing new to buy):
**A × B** = the execute step is there but the spec is not; **C × D** = two routers (word
routing and prompt routing) that never met; **C × F** = word router without the 4-grams
in the Rust port (the Python prototype had them); **B × E** = the event-date registry is
SodaMem's occurrence-time axis, unresolved relative dates at ingest remain.

## 2. The outside work that lands on a thread (found 28 Dec)

Listed by what it would change here, most decisive first.

1. **TallyMem / Evidence Access and Event Aggregation (arXiv 2610.19474)** — a reader
   given the whole trajectory still miscounts; the fix is an **event specification**
   (scope, predicate, operation) written by a model, then a **deterministic executor** over
   the ledger (count/list/first/last + step IDs). → meets **A**. Our executor exists; the
   missing half is the spec + the yes/no-per-candidate class. Free to try offline.
2. **LEDGER: Auditable Agent Memory Under Change (arXiv 2611.20927, Nov 2026)** — a model
   proposes facts, **explicit rules** decide which value is current, which source is
   trusted, what is deleted; each fact keeps source + validity period; Ledger+Ep falls
   back to raw turns for uncovered questions. On LongMemEval: same accuracy as full
   replay (74.8 %) with **1 % of the context**. → meets **B + G + C** (rules + raw-turn
   fallback = our router + journal). We lack the rule table.
3. **SelRoute: Query-Type-Aware Routing for Long-Term Conversational Memory Retrieval
   (arXiv 2604.02431, Apr 2026)** — each query routed by **type** to a specialised
   pipeline (lexical / semantic / hybrid / vocabulary-enriched); a **regex classifier
   reaches 83 % routing accuracy** and still beats uniform baselines; SQLite FTS5 alone
   NDCG@5 0.692 above published baselines. → meets **D + C**: one router for both prompt
   and retrieval. Zero ML, zero LLM at query time.
4. **Supermemory (LongMemEval-S, May 2026)** — atomic memories with two dates
   (documentDate, eventDate), typed relations (`updates`, `extends`, `derives`), hybrid
   search that re-injects the source chunk. Claims 97 % **Recall@20**. → meets **B + E**;
   the two-date distinction is already our event-date registry; `derives` is not. Vendor
   numbers: read with the benchmark-theater caveat (below).
5. **Context rot / lost in the middle (Chroma 2025; 2026 follow-ups)** — accuracy degrades
   with input length at fixed task, 18 frontier models; gold in the middle costs 20+ pts.
   → justifies **C** (and says the −2 questions of the router may be a length trade, not
   a loss of signal).
6. **Synapse: episodic-semantic memory via spreading activation (arXiv 2601.02744, ACL
   2026 findings)** and the **sleep consolidation** line (REM-MEM, SCM arXiv 2604.20943):
   consolidation from episodic to semantic, with algorithmic forgetting. → meets **H +
   G**: our consolidation (#11) and dormancy; never ran on a real haystack.
7. **STALE — Can LLM Agents Know When Their Memories Are No Longer Valid? (arXiv
   2605.06527)** — 400 conflict scenarios; a memory that keeps a superseded value next
   to the current one poisons later answers. → meets **G + A**: our supersession exists,
   the conflict test does not.
8. **Q-RAG / multi-hop decomposition (ICLR 2026)** and agentic retrieval loops — a
   question that spans sessions is decomposed before retrieval. → meets **our worst type
   (multi-session 0.699)**; cheap to test with the existing ledger (no LLM at query).
9. **AgentOS LongMemEval-S (Dec 2026: 87.8 % single reader, BM25+dense+RRF+Cohere rerank)**
   — the retrieval stack we do not have: **dense tunnel + RRF + rerank**, no per-type
   routing needed at that score. → meets **F**.
10. **Mem0 « State of AI Agent Memory 2026 »** — the list of names the field admits as
    open: temporal reasoning, memory staleness, cross-session identity, privacy, deletion.
    Our priorities coincide; no new lever in the article itself.

Common caveat, stated in our own notes: **the benchmark theater** (brainbyteslab, June
2026) — vendor numbers (Supermemory 97 %, Mem0 94.4) come without independent verification
and under their own reader/judge; we compare only against what we can measure ourselves.

11. **Published ceiling — Sentra's table (Oct 2026)**: 60.6 % (GPT-4o reading the full
    S) up to **95.60 %** (Zero Labs, Agent Zero Memory, gpt-5.5, Aug 2026); vendors use
    different readers/judges so numbers are not comparable — ours is the same cheap
    reader (deepseek-v4.1-flash) and the official judge.
12. **Preference-Aware Memory Update for Long-Term LLM Agents (ACL 2026 findings)** —
    preference memory refined as behaviour evolves. → meets **D**.
13. **Prompt compression (LLMLingua, 2–20× on some 2026 reviews)** — the other way to
    cut context than the section router; not measured here, testable locally.

## 3. The leads, ranked by what they cost us to test (no paid run)

1. **Spec + executor** (TallyMem) — write the missing half of **A**: the reader produces a
   predicate, code executes over the whole ledger. Offline on the 47 oracle-only.
2. **One router** (SelRoute × our D) — extend `router`/SYS_REC to a small type classifier
   (count, preference, temporal, profile, lookup) that routes both the prompt and the
   retrieval lane; measure the routing accuracy on the 500 (free, regex).
3. **Rules on the ledger** (LEDGER) — explicit current-value / source-trust / deletion
   table over the registry; free to write, testable on STALE-like cases.
4. **Dense tunnel locally** (AgentOS/SodaMem) — MLX embeddings on the MBP (free), RRF
   with BM25; re-measure recall@k before any prompt run.
5. **Consolidation cycle** (Synapse/REM-MEM) — one pass over a haystack, episodic → typed
   event rows; compare the registry size / answer rate.
6. **Event spec for temporal** (SodaMem) — resolve relative dates at ingest, not read time.

## 4. Sources

- TallyMem — https://arxiv.org/html/2610.19474v1
- LEDGER — https://arxiv.org/html/2611.20927v1
- SelRoute — https://arxiv.org/pdf/2604.02431
- Supermemory — https://supermemory.ai/research/longmembench/
- AgentOS — https://agentos.sh/fr/blog/agentos-memory-sota-longmemeval/
- Context rot — https://www.trychroma.com/research/context-rot
- Synapse — https://arxiv.org/abs/2601.02744
- SCM — https://arxiv.org/html/2604.20943v1
- STALE — https://arxiv.org/html/2605.06527v1
- Agent Memory 2026 (benchmark theater) — https://brainbyteslab.org/articles/agent-memory-2026/
- Mem0 — https://mem0.ai/blog/state-of-ai-agent-memory-2026
- Awesome-Agent-Memory 2026 — https://github.com/AgentMemoryWorld/Awesome-Agent-Memory/blob/main/papers/2026.md

## 5. First measure — the type router by form, rules only (28 Dec, free)

`bench-publics/classifieur_types.py` (regex, no LLM) on the 500 questions, against the
gold question_type:

- **A (tight)**: 287/500 = **0.574**. Preference 30/30 (1.000), assistant 42/56 (.75),
  user 51/70 (.73), multi-session 92/133 (.69), temporal 58/133 (.44),
  knowledge-update 14/78 (.18).
- **B (wide temporal motifs: ago, when, first, since, how many days…)**: 315/500 =
  **0.63** — temporal .91, but multi-session falls to .50: the « how many » cars trade.
- Reading: **the gold type is not a form**. What the form routes is the answer
  template: preference 30/30 (SYS_REC), counting (SYS_COMPTE) cuts across types (212
  questions). SelRoute routes a retrieval pipeline on its own query classes; here the
  usable classes are the prompt gabarits, not the gold types.
- Consequence: a single router = the form router we already have (preference, counting,
  order/sum via `reponse.rs`) feeding both the prompt and the context lane; no hope of
  recovering the gold type labels by regex.
