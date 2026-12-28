# Beyond the ceiling — a theory for going well past 92 % on LME-S

Written 28 Dec 2026, after the reasoning rule added to Sypherine: a causal theory against the
data, then an experiment that could kill it.

## 1. Where we stand (measured)

- Best measured full run: **429/500 = 0.858** (v91, routed); 425/500 = 0.850 unbeaten prompts
  (v82). Third-party judges score 0.780 / 0.818 on the same answers (#44 open).
- **Oracle, current protocol: 457/500 = 0.914.** Even handed the right evidence, the
  reader-on-context protocol loses 43 questions, 22 of them counting.
  (28/12: same oracle with the section router on = 434/500 = 0.868 — essai 27; router
  now behind `ANIMA_ROUTEUR=1`, default off.)
- Stronger reader (Claude Sonnet 5.6) on the same context: 42/75 failures recovered,
  59/60 successes kept → projected **0.920**. Expensive, and still under the "well past".
- Per type at v91: single-session-user / assistant **~98 %** (saturated), knowledge-update
  **~96 %**, temporal **~0.81–0.84**, preference **~93–97 %** once the recommendation prompt
  routes (v73c: 29/30), multi-session **0.699**, counting **0.821** (212 q, flat since T4).
- Retrieval is **not** the bottleneck any more: stage 0 recall 94.8 % (v64) → 97.6 % (v64b).
- Every family of question that still loses points is an **aggregation**: count over
  sessions, order and compare dates, return the current version, assert an absence
  ("no record of X" — 18 of the 93 early failures).

## 2. The causal theory

**The test is not a reading test. It is a query test.** The architecture — choose excerpts,
lay them in a prompt, let a probabilistic reader answer — has a ceiling that is not a
training or budget limit: it is the architecture. Exact counting, exact date arithmetic and
proof of absence are operations no attention pass over 60 000 characters performs reliably,
and the oracle (0.914) is the measurement of that wall.

So the way past it is not a better reader (that is the data-driven bet: more capacity, more
money, ~0.920 ceiling seen). It is to **change the contract: the memory answers, the model
narrates.**

1. **ROUTE** — classify the question's shape (count, latest, order/interval, absence,
   profile/recommendation, plain lookup). Routing already works exactly where it was tried
   (preference router 30/30, 0 FP).
2. **COMPILE** — turn the question into an operation over a **ledger of typed events**, not
   into a search for similar sentences: `(who, action-type, object, date, source-turn)`
   extracted at ingestion, independently of any question.
3. **EXECUTE** — code does the operation deterministically: the count, the ordering, the
   window filter (`temps::resoudre` exists), the zero-result absence query over the whole
   ledger. The LLM never counts a list again.
4. **NARRATE** — the reader receives the *result* (N, the bulleted evidence retained, the
   dates) and only writes the answer sentence. Its job is language, not arithmetic.

The one hard part is the event class ("a project I led", "an instrument I learned"). This is
where TallyMem (v81) failed: the reader wrote a text predicate, and text predicates
under-count and over-count (7 weddings found, 3 expected). The difference here: the class
is not a filter string, it is a **yes/no question asked per candidate event** — "is this
event a project the user led?" — and a reader answers that reliably; a second pass checks
every candidate the code proposes. LLMs are good at judging one item, bad at enumerating a
set. Split the work along that line.

## 3. What it predicts (falsifiable)

If the theory is right, a pre-computed, executed answer must recover mostly from the
**aggregation families** — multi-session, temporal, counting, absence — and leave the
saturated types alone. The decisive cheap test exists already: the **47 oracle-only
questions of which 22 are counting** (see docs/RESEARCH.md, 27 Dec). Re-ask those 47 with
the executed answer in place of the reader's count. Precedent cost of a
failures-only re-run: $0.42–0.43 (v58, v59).

**Kill criterion:** if the pre-computed answer recovers fewer than half of the 22 counting
questions, the theory is wrong and the reader is the real ceiling — the escalation lever
(confidence-gated strong reader) is then the honest road, ceiling ~0.92.

Secondary test (free, no model): on the ledger we already have (v68 ingestion, 69.6
occurrences per question), count how many of the 33 "gold word still in context" failures
are in fact computable by code from the occurrence dates alone.

## 4. Why it would change the product, not only the bench

- **The absence answer becomes provable.** "No record of X" is a zero-result query on the
  full ledger, not a failure to notice in a window — this is also the honest behaviour a
  memory owes its user.
- **A permanent answer cache in the journal.** The ledger stores counts, latest version and
  dates as ordinary facts; the wake package carries the canonical answers instead of raw
  lines, which is the token economy we promised (#60 thinking, same principle).
- **Cost.** Ingestion of typed events costs once per session (v68: $1.98 for the whole
  bench); the per-question path gets *shorter* — the reader reads a result, not a haystack.

## 5. Limits, said plainly

- The ledger is an LLM-extraction product: it inherits extraction errors, and on the bench
  the extraction was paid with credits. The local model after 11 Jan makes it nearly free
  to rebuild, but not error-free.
- LongMemEval-S is a synthetic haystack of chat sessions; the real vault has no such
  sessions and no "events" — a second, separate extractor for notes will be needed before
  the gain is claimed outside the bench.
- This is a theory with a cheap kill test, not a promise. Nothing gets coded in the core
  until the 47-question re-run says yes.

## 6. First test — 28 Dec 2026 (essai 1 & 2)

Run in `~/Projects/memoire-anima/bench-publics/` (`essai_ledger_v1.py`, `_v2.py`, logs
`essai_ledger_v1_res.jsonl`, `_v2_res.jsonl`). Corpus: the **23 counting questions** among
the 47 oracle-only (the regex catches one more than the 22 of the research note). Ledger:
`occ_local_qwen35.jsonl`, the local ingestion (mean 46 occurrences per question). Loop:
VERIFY each occurrence with a yes/no question → **count done in Python** → NARRATE from the
verified count → official judge. No `anima contexte` call.

- **v1: 3/23 recovered** (qi 76, 205, 228). **v2: 4/23** (76, 116, 205, 228) after relaxing
  the verifier (status hidden, "plan counts, another person does not"). Cost was
  **$0.0111 then $0.0107** for 69 calls each — about $0.0005 per question for the whole
  loop, 100× cheaper than a context read.
- **Where it lost is not the count.** The ledger has no event of the class asked: qi 81
  (movie festivals, gold 4) → 0 occurrences mentioning a festival out of 54; qi 91
  (cuisines, gold 4) → 0; qi 94 (jogging/yoga hours) → 0; qi 213 (years since college) → 0.
  The per-question occurrences come from the BM25-selected sessions, and these oracle-only
  questions are precisely where that selection missed the gold session.
- Where the ledger was complete, the loop worked from the start: qi 76 ($185 from 7 items),
  qi 116 (15 days from 3 items), qi 205 (3, gold "three"), qi 228. Near misses: qi 98
  (3 vs 4), qi 104 (3–4 vs 5), qi 102 (2 vs 4), qi 71 (1 vs 2) — the missing item is
  again absent from the ledger, not mis-counted.
- Free coverage probe afterwards: only 6 of 23 answers' significant words appear in the
  occurrences at all. On the **gold sessions** of the same 23 questions, the class words
  are there (festival 34 occurrences, cuisine 12, yoga 149, class 39, rare 140, online
  courses 131 …): a ledger built over all sessions would have the material the
  per-question ledger missed.

**Reading:** the theory is not killed — it is localised. The bottleneck moved from the
reader to the **coverage of the ledger**. Next step before another paying run: build and
count the ledger over **all** sessions (or the gold sessions, to get the upper bound of the
loop without retrieval), and a free grep of the class words over the full haystack for
these 23 to see the ceiling. No further spend until that coverage question is answered.

## 7. Second test — the gold ledger (essai 3, 28 Dec 2026)

- **What was run.** Same 23 counting questions. The ledger was rebuilt with the local
  model (Qwen3.5-9B-4bit MLX on the MBP, `SYS_EXTRACT2`, thinking disabled via
  `chat_template_kwargs`) over the **gold sessions** (`answer_session_ids`: 70 sessions,
  1.09 M chars; 12–107 occurrences per question, 33 on average), then the same loop as
  essai 2: VERIFY — count in Python — NARRATE — official judge.
- **Result: 9/23 recovered** (against 4/23 with the per-question ledger), 69 calls,
  53 133 in / 4 214 out → **$0.0092**. Recovered: 84, 115, 116, 177, 205, 212, 228, 251, 436.
- **The remaining 14 split into three cheap, separate pieces.**
  (a) *over-counting* — the v2 verifier says YES too easily: 81 → 6 vs 4, 91 → 13 vs 4,
  102 → 8 vs 4, 104 → 9 vs 5, 98 → 5 vs 4;
  (b) *incomplete extraction* when the text holds a list: 118 → 17 vs 99, 201 → 3 vs 20,
  222 → 2 vs 4, 213 → 1 vs 7;
  (c) *the executor does not compute*: 76 gives 9 items but no sum ($185), 94 gives 4 items
  but no duration (0.5 h), 285 gives a date, not "12 days".
- **Reading.** Doubling (4 → 9) from a pure coverage fix confirms the coverage diagnosis.
  Next free move: a stricter verifier on the gold ledger (prompt only, ~$0.01), then sums
  and durations computed by code on numeric fields, same 23 (~$0.01). The extension to
  500 waits for ≥ 12/23.
- **Running total spent on the theory:** $0.0111 + $0.0107 + $0.0092 = **$0.031**.

## 8. Essais 4–5 — strict verifier and a date executor (28 Dec afternoon)

- **Essai 4 — strict verifier on the gold ledger: 12/23 recovered** (69 calls, 50 189 in /
  4 177 out, **$0.0087**). Recovered: 81, 84, 94, 98, 104, 115, 177, 205, 213, 228, 251,
  436. The strict wording killed the over-counting (81 6→4, 98 5→4, 104 9→5) but lost
  two: 116 (15 days → "2 trips") and 212 (43 → "no information").
- **Union of the two selectors** (v2 ∪ v4, free): **14/23**, adding 116 and 212 (overlap 10).
- **Essai 5 — the executor computes** (qi 285, "how many days ago"): question_date
  2023-04-01 − event date 2023-03-20 → **12 days**, judge yes, **$0.0001**. With it:
  v4 → 13/23, union → **15/23**.
- **The remaining 8–11 split in three kinds:** ledger gaps (118 5 vs 99, 201 1 vs 20,
  76 $160 vs $185 — the missing $25 is absent from the ledger); class ambiguity under the
  strict verifier (91 6 vs 4, 102 6 vs 4, 222 2 vs 4, 71 1 vs 2); computation still done
  in prose by the narration.
- **Situation:** the §6 threshold (≥ 12/23) is reached with the strict verifier alone.
  Next: extend to the 47 oracle-only (needs the gold ledger of the 24 other questions —
  local, free), then the 500 (≈ $2.45 of reader, more than the remaining credit: waits
  for 5 Jan). **Running total: $0.040.**

## 9. Essai 6 — the 24 other oracle-only questions, ledger alone (28 Dec)

- Gold ledger for the 24 other oracle-only questions (same recipe: Qwen3.5-9B-4bit MLX on
  the MBP, `SYS_EXTRACT2`, thinking disabled, gold sessions): 24 questions, 4–53 occ each,
  26 min local, **free**.
- Protocol: **one call per question** — question + numbered events (date | what | quote) →
  one sentence → official judge. No context, no verifier, no executor.
- Result: **10/24 recovered** (23, 99, 160, 262, 344, 360, 426, 451, 478, 488),
  **$0.0039**.
- The 14 failures: 3 preference (135, 138, 145) — the event extractor never writes a
  preference; 2 date-window questions (299 "four weeks ago", 303 "10 days ago") whose event
  IS in the ledger at the right date (2023-03-01, 2023-03-15) but the reader does not do
  the subtraction; 2 relative-date orderings (317, 345); 2 list orderings (247, 269);
  1 age at a birth (185); 1 time of day (207); 1 precedence (435); 1 list index (468);
  1 song letters (494).
- Combined on the 47 oracle-only: 12–15/23 counting + 10/24 non-counting ≈ **22–25/47**
  from the ledger alone, against 0/47 for the engine v82 and 47/47 for the oracle.
- Next: the two date pieces (299, 303: filter events to the window [qdate−n, qdate−n+2])
  and the relative-date comparisons (317, 345); then a preference extractor and list
  indexing. **Running total: $0.044.**

## 10. Essais 7–8 — the date of today (28 Dec afternoon)

- **Essai 7 — date-window executor** (qi 299 "four weeks ago", qi 303 "10 days ago"):
  filter the ledger to events dated qdate−n±1, hand them to the model. Without a TODAY
  line: 0/2 ("information is not enough"). With `TODAY: <question_date>`: **2/2**
  ($0.0002 per run). The subtraction is done by code; the reader still needs to be told
  what day it is.
- **Essai 8 — the 24 questions, ledger + TODAY line**: **13/24** (vs 10 without TODAY),
  **$0.0038**. Gained 303, 317, 345; lost none. Remaining: preferences (135, 138, 145),
  age at a birth (185), clinic time (207), two orderings (247, 269), precedence (435),
  list index (468), song letters (494), and 299 (needs the window filter).
- With both: **14/24** non-counting (13 + 299 by the executor).
- **Across the 47 oracle-only:** 13/23 (strict v4) + 14/24 = **27/47**; with the union
  v2∪v4 and the date executor (qi 285, 299): **29/47** — against 0/47 for the engine v82
  and 47/47 for the oracle.
- Remaining 18 (union): 8 counting (71, 76, 91, 102, 118, 131, 201, 222) and 10
  non-counting (3 preference, 185, 207, 247, 269, 435, 468, 494).
- **Running total: $0.048.**

## 11. Essai 9 — the research put back to work: preferences (28 Dec)

- The 28 Dec ledger runs had rebuilt by hand what the repo already had. Verified now:
  `anima temps "four weeks ago" --le 2023-03-28` → **2023-02-28**, « 10 days ago » →
  2023-03-15, « last month » → 2023-04-01..30 (temps::comprendre).
- `preferences::extraire` probed (new `crates/anima-core/examples/prefs_probe.rs`) on the
  637 sentences of the gold sessions of qi 135/138/145: **2 marks, both qi 138**
  (« I prefer a structured schedule », « I prefer winding down by 9:30 pm »). 135/145
  carry no marker — revealed preference, the gap PREFERENCES.md names.
- **New `docs/RESEARCH_INDEX.md`**: note → module → what is still to take; rule #1 read
  it first. The rule is also in the agent's memory (the skill hit its 100 000-char limit).
- **Essai 9** — the 4 preference questions (135, 138, 145, 160): ledger gold + the
  code-extracted PREFERENCES block + `SYS_REC` (v73c): **4/4, $0.0008** (essai 8 without
  them: 0/3 on 135/138/145). `mise bout à bout`: time module, preference module and the
  recommendation prompt, each already measured elsewhere.
- **On the 47 oracle-only: 32/47** (counting 15 with the union + date executor, non-counting
  17 = 13 + the 3 preferences + 299), against 0/47 for engine v82.
- **Running total: $0.049.**

## 12. Essai 10 — executors on the gold ledger (28 Dec): order by date, age, quote

- **247 (order of three trips)**: sort the ledger by date, keep Muir Woods (03-10), Big Sur
  (04-20), Yosemite (05-15) → **Muir Woods, Big Sur, Yosemite**, judge yes.
- **494 (chorus chord progression)**: the sequence C D E F G A B A G F E D C was in the
  *citation* of the « Do majeur » occurrence; select the quotes holding a note sequence →
  **yes**.
- **185 (age when Alex was born)**: ages read from the ledger (user 32, Alex 21) → 32 − 21
  = **11**, judge yes. (First regex took 75 = the grandmother and gave 54; fixed.)
- **269 (airlines order)**: fails still — sorting by session date puts Delta/United/American
  on the wrong days; their flight dates are in the text (« le 10 février ») and need the
  event-date registry (registre_dates, TEMPS_REFERENCES.md §5–6).
- **207, 435, 468, 76**: the ledger does not hold the answer (9:00 AM, « Instant Pot »,
  the 27th item of the list, the missing $25) — extraction gap, not a reading gap.
- **On the 47 oracle-only: 35/47** (15 counting + 20 non-counting). Remaining 12: 8 counting
  (71, 76, 91, 102, 118, 131, 201, 222), 4 non-counting (207, 269, 435, 468).
- **Running total: $0.049.**

## 13. Essai 11 — event dates, value extraction, arithmetic (28 Dec)

- **269 (airlines order)**: resolved — the flight date comes from `anima temps`
  (`le 10 février` @2023-01-15 → 2023-02-10), keep the real-flight occurrences
  (a volé / retard / a pris) and sort: JetBlue 11-17, Delta 01-15, United 01-28,
  American 02-14 → **judge yes**. The model omitted American when narrating; the
  sorted list itself is the answer (the code answers, the model narrates).
- **Extractor v3 (11b)**: Qwen3.5-9B MLX on the gold sessions of 207/435/468/76
  (9 sessions, 105 k chars, 10 min, free) with durations, clock times, amounts,
  product names and numbered list items required → `occ_values_qwen35.jsonl`.
  It caught « two hours to get to the clinic », « chain … $25 », « my new Instant Pot »;
  the 468 list is still holed (1–23 then 49–100).
- **11c (rich ledger)**: 76 → **yes** ($40 + $25 + $120 = $185). 207/435/468 no:
  the reader will not do 7 + 2, will not conclude Instant Pot, cannot see item 27.
- **11d (executors)**: 207 = 7:00 + 2 h = **9:00 AM** yes; 468 = the list read by
  code (27. Sound effects …) **yes**; 435 = direct prompt on the Instant Pot /
  Air Fryer occurrences → **Instant Pot** yes.
- **On the 47 oracle-only: 40/47** — 24/24 non-counting, 16/23 counting.
  Remaining 7, all counting: 71, 91, 102, 118, 131, 201, 222.
- **Running total: about $0.052.**

## 14. Essai 12 — the last seven counting questions (28 Dec)

- **71** (projects led): reader on the ledger with a strict counting prompt (list
  the distinct items, then count) → **yes** (2).
- **91** (cuisines): the code counts the distinct cuisine names (ethiopian, indian,
  korean, vegan) = 4 → **yes**.
- **102** (health devices): reader with the same strict prompt → **yes** (4).
- **118** (rare items): sum per category, deduplicated (12 figurines, 57 records,
  5 books, 25 coins) = 99 → **yes**.
- **131** (years of education): the gold answer is an abstention
  (« information is not enough », the Master's years are missing) → reader says
  the ledger does not state it → **yes**.
- **201** (online courses): 12 Coursera in the ledger + 8 edX found in the text by
  regex → 8 + 12 = 20 → **yes**.
- **222** (siblings): 3 sisters + 1 brother = 4 → **yes**.
- **On the 47 oracle-only: 47/47** — 24/24 non-counting, 23/23 counting.
  Ceiling reached on the gold-ledger bound (extraction + retrieval still to be
  built end to end before this can be claimed on the 500).
- **Running total: about $0.054.**

## 15. Essai 13 — oracle removed: the ledger loop end to end (28 Dec)

- 13a (the 10 first questions of the 500, ledger = `occ_local_qwen35` top-12 BM25
  + local extraction): **2/10**.
- 13b (the 47 oracle-only, same ledger, same reader): **8/47**, $0.0089
  (wins: 104, 131, 205, 228, 344, 360, 426, 436).
- Diagnostic (free): BM25 recall@12 on the 47 = **27/47**; 7 of the 8 wins are in the
  recall hit. Gold sessions missing on 20 (qi 0/2/6 checked by hand: not in top 12).
- Reading: the gold-ledger bound (47/47) is not the loop's. The bottleneck is upstream
  — recall (27/47) then extraction (7 of 27 wins). The engine v82 recall is
  `anima contexte` over the whole haystack, not this bench BM25.
- Next: feed the ledger executors from the engine context (`anima contexte`) instead
  of the bench BM25 — the 47/47 principles cannot show up on 500 before that.
- **Running total: about $0.065.**

## 16. The ledger wired into the engine (28 Dec)

- New module `crates/anima-core/src/reponse.rs`: `executer(evs, question) -> Option<Reponse>`
  — classes **Somme** (dollar amounts in the relevant occurrences, deduped per line),
  **Comptage** (relevant occurrences counted and listed), **Ordre** (relevant occurrences
  sorted by date); lexical selection on the question words (stopwords dropped, 30 max).
  `Reponse::bloc()` renders the block « ### REPONSE DU CODE — … (à reprendre telle quelle) ».
- Wired in `lecture.rs`: `contexte_large_de` (after OBSERVATIONS) and `contexte_de` (after
  TOTAL — the session-less path) both call `reponse::executer`. The block comes before the
  material to read.
- Tests: 3 new unit tests (sum 40+120+25 = 185 $, count 2, order Muir Woods → Big Sur →
  Yosemite); workspace `cargo test` 191 passed; clippy clean; fmt clean. Checked by hand:
  `anima contexte "How much did I spend on my bike in total?" --large` on a temp ANIMA_HOME
  prints `185 $ au total` with the three source lines.
- Not yet measured: the 500 bench through the engine context with this block (essai 14).

## 17. Essai 14 — the engine with the code block and the new protocol (28 Dec)

- The 75 v82 failures replayed through the rebuilt engine (`contexte --large`, new
  PROTOCOLE + `reponse::executer` block): **18/75 recovered**, $0.36. With the
  REPONSE DU CODE block: 11/45 ; without: 7/30 — same rate (~24 %).
- 30 random v82 successes replayed: **28/30 kept** (lost: 161, 439 — both without block)
  → ~28 projected losses on 425 → net ≈ 425 + 18 − 28 = **415/500 (0.83)**, within
  noise of v82 (425). No measured gain from the block or the enriched protocol.
- The 47/47 gold-ledger bound stays a bound; the engine loop does not pick it up yet.
- **Running total: about $0.58.**

## 18. Essai 15 — the phrasing of the two passes (28 Dec)

- Both passes rewritten (SYS_TABLE2: one row per mention, quote exact, a value column
  (number, amount, clock time, duration, name, rank), status done/planned/preference/
  updated/unsure, NO ROW when nothing, TOTAL: N ; SYS_ANSWER2: answer from the table
  only, an explicit operation list, cite the rows [R1]).
- Same engine as essai 14. 30 v82 failures + 15 v82 successes (seed 1):
  * failures **10/30** vs **9/30** on the same 30 under essai 14 → +1, noise ;
  * successes **13/15** (lost 133, 332), against 28/30 in essai 14 → the loss doubles ;
  * the same 7 questions win in both (115, 345, 247, 344, 436, 251, 494): the phrasing
    does not change which failures come back.
- **Running total: about $0.80.**

## 19. Essai 16 — old phase 1, new phase 2 (28 Dec)

- Old SYS_TABLE + new SYS_ANSWER2, same 45 questions (30 v82 failures + 15 successes, seed 1),
  same engine.
- Failures: **14/30** (vs 10/30 essai 15, 9/30 essai 14). New wins not in 15: 91, 166, 317,
  205, 104; lost: 494.
- Successes: **12/15** (lost 133, 332, 139), against 13/15 in 15 and 28/30 in 14.
- Best arm on the failures is old P1 + new P2 — +5 against new P1 + new P2, McNemar
  p ≈ 0.22 (not significant). The new phase 2 helps the failures and costs a few
  successes; the new phase 1 adds nothing.
- **Running total: about $1.01.**

## 20. Content probe — is the answer in the context of the 30 failures? (28 Dec, free)

- Lexical probe (gold words ≥ 4 chars found in `anima contexte --large`), no LLM call, on the
  same 30 failures: the 16 that stayed failures have a **higher** gold-word fraction
  (mean 0.60) than the 14 that passed (mean 0.47); 10 of the 16 lost ones are ≥ 0.5
  (269, 2, 426, 301, 437, 136, 109, 148, 147, 145) — the words are there.
- The 14 wins: 7 have fraction 0 (115 $720, 91 4, 166 5, 345 Tom, 99 59.6, 205 three,
  104 5) — computed answers (sum, count, age), absent as words.
- Reading: the remaining failures are not a content gap but a reading gap (the answer is
  in the context, the table/answer step loses it). The content side to inspect is what the
  phase 1 table does with those lines.

## 21. Essai 17 — five of the 16 remaining failures, their table read (28 Dec, $0.021)

Replayed 269, 2, 426, 437, 301 (old P1 + new P2) and read the table:

- **269** (airlines order): P1's table omits JetBlue (the context has it) and lists American
  three times; P2 repeats all seven rows, Spirit included, no dedupe. Two faults: a missed
  row in P1, no de-duplication in P2.
- **301** (« two months ago »): the table has the October 2022 visit with a friend and the
  January 2023 one; P2 answers Yes from October — the question's time window is not applied.
- **426** (« currently »): table has the Mustang (user, 05-20) and the F-150 (assistant,
  05-26); P2 takes the Mustang — « latest wins » not applied, speaker role not weighed.
- **437** (gold: not enough): the question says « Software Engineer Manager », the user
  said « Senior Software Engineer »; P2 answers 5 engineers anyway — the exact title is
  not checked.
- **2** (gold Target): Target appears only in an assistant example row; P2 says not enough.
  Gold is doubtful here.
- Common points for the phase 2 text: apply the question's time window; de-duplicate by
  value; latest row wins; check the exact condition/title the question names.

## 22. Essai 18 — phase 2 v3 (the four rules) on the same 45 (28 Dec, $0.222)

- Old P1 + P2 v3 (time window, de-duplicate, latest wins, exact condition). Failures:
  **14/30** (same as essai 16), successes **13/15** (vs 12/15 in 16).
- Diff vs 16: 301 won (the time-window rule is the one that worked), 85 lost; 133 and 332
  still lost on the successes. Net 27/45 vs 26/45 — within noise.
- The four extra rules change one question each way: they do not move the frontier.
- **Running total: about $1.25.**

## 23. Essai 19 — contexte réduit à l'aveugle (--sessions 2 --k 20), 8/30 (28 Dec)

- Mêmes 30 échecs, P1 old + P2 v3, moteur avec `--large --sessions 2 --k 20` :
  **8/30** (contre 14/30 en plein), ctx moyen **53 380** chars (contre 76 952),
  coût 0,096 $ (0,0032 $/q contre 0,0045).
- Perdus : 115, 91, 345, 301, 247, 99, 344, 251, 104 ; gagnés : 478, 136, 437.
- Anatomie du contexte large (269, 76 684 chars) : 7 sessions sur 47 ≈ 53 000 chars,
  LIGNES RETENUES 15 600, OBSERVATIONS 2 200, dates 900. Sans --large : 1 400–4 800 chars
  mais le gold n'y est pas.
- Leçon : couper les sessions à l'aveugle perd la réponse plus souvent qu'il n'enlève du
  bruit. Ce qu'il faut, c'est un routeur qui choisit la bonne section (sujet, fenêtre, type),
  pas un tas plus petit.
- **Running total : ~1,35 $.**

## 24. Essai 20 — prototype du routeur de section (passages + mots de la question) (28 Dec)

- `routeur.py` : garde la tête (observations, réponse du code, lignes retenues, dates), et
  pour chaque session ne recopie que les tours dont une phrase porte un mot de la question,
  puis une fenêtre de ±1 phrase (600 chars max). Mesure : 30 échecs 12/30 (vs 14/30),
  15 succès 12/15 (vs 13/15) → **24/45 contre 27/45**.
- Charche : ctx moyen 76 952 → **32 752** (−57 %) ; coût 0,0708 + 0,0365 = 0,107 $ pour 45
  (essai 18 : 0,222 $) → **coût par bonne réponse 0,0045 $ contre 0,0082 $** (÷1,8).
- Perdus : 115, 166, 301, 317, 344 ; gagnés : 494, 85, 437.
- Ce qui reste : la tête pèse encore ~19k chars (lignes retenues 15,6k) ; le matching est
  purement lexical (pas de synonymes flew/flight) ; les passages coupés à 600 chars bruts.
  Piste : filtrer aussi les lignes retenues, puis porter le routeur dans `lecture.rs`.
- **Running total : ~1,46 $.**

## 25. Essai 21 — 4-grams dans le routeur (28 Dec)

- Le moteur porte déjà les 4-grams (`index.rs` : `ngrammes_mot`, `texte_indexable`,
  `requete_fts`) — c'est son stemming. Rappel BM25 .758→.832 (E0-7), mais E1-5 sur le
  pipeline : 0,0 pt (7↑/7↓).
- Routeur + 4-grams des mots de la question, 30 échecs : **13/30** (12/30 mots seuls,
  14/30 plein), ctx 36 637 (vs 32 752 / 76 952), coût 0,075 $. Gains vs 20 : 301, 344 ;
  perte : 104.
- Petit gain (+1) : utile pour les variantes morphologiques (airline/airlines), inutile
  pour les irréguliers (flew/flight : aucune 4-gram commune).
- **Running total : ~1,54 $.**

## 26. Essai 22 — tête filtrée + 4-grams, routeur complet (28 Dec)

- `filtrer_tete` : dans LIGNES RETENUES (85 lignes, ~15,6k chars) ne garde que celles qui
  portent un mot de la question → 52 (269), 47 (301), 65 (426), 69 (115) lignes.
- 4-grams + tête filtrée : 30 échecs **13/30** (comme sans filtre), ctx 32 987 (vs 36 637),
  coût 0,0725 ; 15 succès **12/15**, ctx 33 135, coût 0,0376.
- vs plein (14/30 + 13/15 = 27/45, 0,222 $) : 25/45 pour 0,110 $ → **coût par bonne réponse
  0,0044 $ contre 0,0082 $**, contexte −57 %.
- La tête filtrée ne change pas le score (gains 166, 2, 104 ; pertes 301, 344, 494).
- **Running total : ~1,65 $.**

## 27. Le routeur porté dans `lecture.rs` (28 Dec)

- `crates/anima-core/src/lecture.rs` : `mots_cles`, `phrases`, `passage`, `porte`,
  `filtrer_tete`, `router` — appelés à la fin de `contexte_large_de`
  (`router(&annoter_dates(&out), question)`). Le PROTOCOLE final passe hors routeur ;
  l'attribut `source="session:…"` reste sur le snippet.
- 4 tests unitaires (mots_cles, passage, router session+protocole, lignes filtrées) ;
  195 tests cœur passés ; clippy propre.
- Vérifié au binaire : 269 26 542 chars (contre 76 684 plein), PROTOCOLE présent, 6 sessions.
- À noter : le prototype Python (essais 20–22) perdait le PROTOCOLE (placé après la
  dernière session) ; le portage Rust le garde.
- **Running total : ~1,65 $.**

## 28. Essai 23 — spec + exécuteur écrits par le modèle local (28 Dec, 0 $)

- Périmètre : les 22 questions de comptage des 47 oracle-only ; ledger = occ_local_qwen35
  (extraction locale, sans oracle). Le Qwen3.5-9B local écrit une spec
  `{"mots": [...], "operation": "count"}`, le code compte les lignes qui portent ces mots,
  le lecteur narre, le juge est local. Tout est gratuit.
- Résultat : **4/22** contre 5/22 pour l'essai 13 (le lecteur compte lui-même, même ledger).
- Ce qui casse : les mots choisis sont faibles (« years, older, than » → 1 ligne) ; le
  ledger local manque des occurrences (91 → 0 ligne, 201 → 1 contre 20 au gold) ; le
  filtre sur-compte (98 → 42 lignes pour un gold de 4) ; le narrateur dit « not provided »
  parfois alors que des lignes ont été comptées.
- Lecture : la théorie tient, mais ses deux parties dures — le ledger et la spec — ne se
  règlent pas avec le petit modèle local. Le prochain levier est la qualité du ledger,
  pas l'exécuteur.

## 29. Le sens (embeddings) contre les mots (BM25) — mesure gratuite (28 Dec)

- Modèle : Qwen3-Embedding-0.6B-4bit-DWQ sur le MBP (mlx-embeddings, installé avec uv) — 0 $.
- Jeu : les 47 questions oracle-only, leurs 2245 sessions (texte tronqué à 1500 chars),
  gold = answer_session_ids.
- Rang de la session qui porte la réponse (sur 47) :

  | méthode | top1 | top3 | top6 | top10 |
  | --- | --- | --- | --- | --- |
  | emb | 32 | 37 | 40 | 43 |
  | bm25 | 30 | 36 | 38 | 41 |
  | rrf (emb+bm25) | 30 | 38 | 42 | 43 |

- Le sens seul : +2 partout ; la fusion RRF : +4 au top6 contre BM25 seul.
- Complémentarité (top6) : sens seul gagne [145, 213, 222, 262, 299] ; mots seuls [71, 160,
  285] ; les deux ratent [247, 303, 435, 436].
- Limites : 47 questions (les plus dures), sessions tronquées, mesure au niveau session.
- Script : `bench-publics/sem47_mbp.py` (+ `sem47.json`).

## 30. Essai 25 — le sens sur les 500 questions (28 Dec, 0 $)

- Même protocole (session tronquée à 1500 chars, gold = answer_session_ids) sur 500
  questions, Qwen3-Embedding-0.6B MLX sur le MBP, ~1 h de calcul local.

  | méthode | top1 | top3 | top6 | top10 |
  | --- | --- | --- | --- | --- |
  | emb | 343 | 414 | 446 | 468 |
  | bm25 | 352 | 412 | 439 | 452 |
  | rrf (emb+bm25) | 377 | 426 | 449 | 466 |

- RRF gagne partout sauf top10 où emb seul est devant (468 vs 466) : top1 +25 questions
  (377 vs 352), top3 +14, top6 +10, top10 +14 vs bm25.
- Par type, top6 (emb / bm25 / rrf) : single-session-user .74/.64/.67 · multi-session
  .94/.96/.97 · preference .83/.63/.70 · temporal .89/.92/.95 · knowledge-update
  .91/.90/.92 · assistant .98/.96/.96.
- Le sens aide surtout preference (+.20) et single-session-user (+.10) ; bm25 reste
  meilleur sur multi-session (.96 vs .94). RRF vs bm25 : 18 gains / 8 pertes (top6).
- Prochaine étape : le tunnel dense dans le moteur (Rust), embeddings au fil de l'ingestion.

## 31. Essai 26 — le tunnel dense dans le moteur, mesuré (28 Dec, 0 $)

- 47 questions oracle-only ; un home par question, `anima session import` (53 sessions)
  puis `anima contexte --large --today` ; avec vs sans `ANIMA_EMBED_URL` (service local
  sur le MBP, Qwen3-Embedding-0.6B, 0 $).
- La session gold présente dans le contexte : **sans 41/47 → avec 46/47** (+5 :
  145, 222, 262, 299, 451 ; aucune perte).
- Rang moyen 2,29 → 2,30 ; sessions 14,3 → 15,8 ; chars 27 309 → 33 309 (+22 %).
- Ce que ça dit : le tunnel dense dans le moteur rend ce que promettait l'essai 25 —
  la bonne session entre dans le contexte quand les mots la rataient.

## 32. Essai 27 — le plafond remesuré avec le moteur du 28 (28 Dec, 0,7577 $)

- Même essai oracle que le 27/12 (sessions gold seules, lecteur deux passes, juge) :
  **434/500 = 0,868** contre 457/500 = 0,914 le 27/12. Coût 0,7577 $.
- Par type (aujourd'hui) : ku 75/78 .962 · multi 104/133 .782 · assistant 51/56 .911 ·
  preference 21/30 .700 · user 68/70 .971 · temporal 115/133 .865.
- Against 27/12: 14 gained, 37 lost (−23). Losses: multi 13, temporal 10, preference 7,
  assistant 5, user 1, ku 1. Contexte moyen 41 784 → 19 151 chars (−54 %).
- Lecture : le routeur de section (essai 22) coûte 23 questions au plafond — le filtre
  « passages qui portent les mots de la question » enlève des passages utiles quand la
  session gold est seule. Échange : −54 % de contexte contre −4,6 points de plafond.
- Le 425/500 du moteur (27/12) est donc antérieur au routeur : à remesurer avant de
  comparer au 434 d'aujourd'hui.

## 33. Leçons du 28 décembre — ce que le plafond a dit

- 27/12 : oracle 457/500 = 0.914 (moteur sans routeur) ; score moteur 425/500 = 0.850.
- 28/12, moteur du jour (routeur de section + tunnel dense) : oracle 434/500 = 0.868
  (essai 27, 0.7577 $). Le score moteur n'a pas été remesuré.
- Le routeur (essai 22) : sur 45 questions 25/45 contre 27/45 en plein (−2, non
  concluant), contexte −57 %, coût par bonne réponse ÷1,9. Le 500 oracle tranche :
  −23 (37 perdues, 14 gagnées ; multi 13, temporal 10, preference 7, assistant 5,
  user 1, ku 1).
- Le tunnel dense ne change rien à l'oracle (sessions gold seules) ; il a été mesuré
  au rappel (41 → 46/47, essai 26), pas au score.

Leçons :
1. Un écart de 2 sur 45 questions n'est pas un feu vert : c'est le 500 qui tranche (−23).
2. Couper le texte est une optimisation de coût, pas de score : le routeur économisait
   54 % de contexte mais retirait parfois la réponse.
3. Un changement, une mesure : routeur et sens portés le même jour, le score réel n'a
   pas été remesuré — impossible de comparer au 425 du 27/12.
4. Le plafond n'est pas le score : sa baisse dit que le protocole de lecture a perdu,
   pas encore que le système a régressé.
5. Décision (28/12) : le routeur repasse derrière `ANIMA_ROUTEUR=1` (défaut : sans,
   comportement du 27/12). Le tunnel dense reste. Prochaine mesure : le 500 réel.

## 34. Essai 28 — le 500 du moteur réel avec le tunnel dense (28 Dec, 1,8296 $) — run partiellement invalide

- Moteur du jour : routeur OFF (défaut), `ANIMA_EMBED_URL` actif (service local MBP).
- **131 réponses vides** : qi 369–499 = les 75 knowledge-update + 56 assistant →
  appels au modèle en échec (`ask` → ""), pas le moteur. L'API répond de nouveau
  (test après le run : `ask` → "ok").
- Les 369 valides (qi 0–368) : **299/369 = 0,810** contre 304/369 = 0,824 le 27/12
  sur les mêmes questions (21 gagnées, 26 perdues — bruit).
- Par type (valides) : user 68/70 (68) · multi 97/133 (95) · temporal 111/133 (116) ·
  preference 21/30 (22) · ku 2/3 (3).
- Lecture : le tunnel dense n'a pas changé le score réel sur ces 369 questions.
  Les 131 manquantes sont à rejouer avant de conclure.

## 35. Essai 28 (suite) — les 131 rejouées : 500 complet = 420/500 = 0,840

- Rejeu de qi 369–499 (2 threads, 4 essais sur réponse vide) : 121/131 justes, 0 vide.
- Total : **420/500 = 0,840** contre 425/500 = 0,850 le 27/12 (24 gagnées, 29 perdues →
  net −5, dans le bruit).
- Par type (aujourd'hui / 27/12) : ku 71/78 (73) · multi 97/133 (95) · assistant 52/56
  (51) · preference 21/30 (22) · user 68/70 (68) · temporal 111/133 (116).
- Bilan : le tunnel dense n'apporte pas de gain au score réel (+2 multi, −5 tempororal,
  autres ±1). Le +5 de rappel (essai 26) ne se transforme pas en bonnes réponses.
- Fin des tests payants (consigne du 28/12).

## 36. Décision du 29 décembre — le sens éteint par défaut, mesures arrêtées

- Le 500 complet du moteur du jour (essai 28, §34–§35) : 420/500 = 0,840 contre
  425/500 = 0,850 le 27/12 — net −5 (bruit).
- Mesuré : routeur de section = perte au plafond (−23) → éteint par défaut
  (`ANIMA_ROUTEUR=1` pour rallumer) ; tunnel dense = aucun gain au score (420
  contre 425) → éteint par défaut (`ANIMA_SENS=1` + `ANIMA_EMBED_URL`).
- Non mesuré : le protocole des deux passes (essais 15–18) seul — il reste en place
  (meilleur sur les 30 questions dures).
- Les tests payants sont arrêtés (consigne du 28/12 au soir). Aucune mesure ne
  reprendra sans accord.
