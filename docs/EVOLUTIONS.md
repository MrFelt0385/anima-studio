# Evolutions — ideas, why, and what stands in the way

Open ideas for ANIMA Studio, kept here so they are not lost. Each one says what it
would solve and what makes it hard. None of them is implemented unless noted.

## 1. Ingestion — one pass per session, never twice

**Done (v0.1.0-alpha.6).** `anima ingestion --a-faire [--json]` lists the sessions that
have no occurrence yet (an occurrence's `source` is `s:<session id>`); the Studio app
shows the same queue in the Contexte tab. This makes the initial import resumable and
prevents a second pass over a session already ingested.

**Still open:** the queue is a list, not a runner. Nothing launches the extraction.

## 2. Ingest in the dead time (idle runner)

**Idea.** While the machine is idle (screen locked, night, lunch), the app runs the
ingestion on the pending queue, one session at a time, and stops as soon as the user
comes back.

**Why.** A large history is hours of extraction. Doing it while nobody waits turns a
blocking step into a background one.

**Problems.**
- The engine has no LLM. A runner must call one: a local model (mlxcel-server on
  127.0.0.1:8080, or llama.cpp) or a remote API with a key. That choice has to be
  explicit in settings, with a cost line if it is remote.
- The quality of a small local model (2B) for extraction is unmeasured: it has to be
  checked on a sample against the deepseek run (420/500) before it becomes the default.
- Idle detection on macOS: no portable API; a check on HID idle time (IOKit) or on
  the sleep/lock notifications is needed, and it must not prevent sleep.
- A job cut mid-session must resume cleanly: write occurrences only at the end of a
  session (one transaction), or dedupe by `(date, quoi)` on resume.

## 3. Incremental ingestion during a conversation

**Idea.** Do not wait for the end of a session: ingest every N turns (10 by default),
or on a schedule, so the work is spread instead of a long block at the end.

**Why.** A long session is currently ingested in one shot; split in micro-batches it
is less visible, and memory is fresher (the context already knows the last 10 turns).

**Problems.**
- A session is not finished: an occurrence can be contradicted later in the same
  session. Update semantics are needed (an occurrence is immutable today — a new one
  supersedes by date, so the correction flows through).
- Duplicates: two batches may extract the same fact. Dedupe on `(date, quoi)` is
  already what the ingestion prompt assumes; it must move into the engine.
- Turns are short; a 10-turn batch can miss context that a whole session gives.

## 4. Ingest the whole haystack, not the top 12 sessions (measurement)

**Idea.** The 84.0% run ingested 6 to 12 of the 53 sessions per question (55k-char
cap). Multi-session (69.2%) and preference (63.3%) are the two weak types.

**Why.** Their failures are mostly missing evidence (the relevant session was never
read), not reader errors.

**Problems.**
- Cost and time: ~8x the extraction (~16 $ and ~5 h for 500 questions).
- A cheaper pre-filter (e.g. 15 sessions instead of all 53) is ~4 $ and ~1 h15 — still
  not free, and the gain is uncertain.
- Needs a second, independent judge before the numbers are trusted (single deepseek run).

## 5. A `TypeFait::Preference` extractor

**Idea.** The core has a `Preference` fact type but nothing extracts "je préfère…"
from a session; preferences stay buried in the raw sessions.

**Why.** single-session-preference questions are answered from memory, not from an
explicit, dated preference.

**Problems.** Defining what counts as a preference (a taste vs a one-off choice),
and avoiding a flood of soft statements.

## 6. From the external review (Grok, 26 Dec) — what is left

Already in the repo, so not repeated: the MCP server (`anima mcp`) with ready-to-paste configs
for Claude Code, Cursor and Claude Desktop (README); `anima import` (ChatGPT, Claude, Claude
Code); `anima export` (md / json); `anima sante`; the Rust stage-0 bench.

Left, in order of expected impact:

- **Hybrid retrieval, optional** — keep BM25 as the default (fast, local, free) and add an
  opt-in dense mode (ONNX / bge / nomic) on top. *Why:* the failures left are recall
  failures on multi-session questions. *Problem:* embeddings add a model to ship or
  download, an index to rebuild, and a cold-start cost; the core must stay usable without
  them, and the gain is unmeasured.
- **Entity index + supersession chains** — track mentions of people, projects, objects and
  follow "actually it's X, not Y" without an LLM. *Why:* multi-session counting is the
  weakest type (69.2%). *Problem:* entity resolution is NLP-lite — the line between a
  cheap regex and a hidden "smart" layer is thin.
- **Consolidation cycle ("dream") — à finir.** Session status `consolidated` and the heat
  consolidation exist; the offline pass that proposes merges, supersessions or anchor
  summaries does not. *Problem:* it needs a model; proposals must be reviewable, and the
  journal stays the truth.
- **Memory health in the app — à finir (front, TODO).** The CLI is done: `anima sante`
  (dimensions + indice), `anima docteur` (ordonnances O1…, `--appliquer`), `--dossier` and
  `--propositions` (LLM tier under validation, `bench/scripts/docteur_llm.py`). The Studio
  UI does not show it yet. TODO (ui): a « Santé » tab — dimensions table (indice, faits par
  statut, sujets, périmés, doublons, sans source, contestés, orphelins) and the doctor's
  ordonnances; the snapshot must carry `sante` (Sante::to_json) and `ordonnances`
  (diagnostiquer → to_json). Watch out: `.panneau` is hidden while the body has the class
  `sans-ecriture`. Spec: docs/SANTE_MEMOIRE.md §7–§9.
- **Temporal algebra in the engine — done (26 Dec).** Date translator (windows, civil
  periods, Reichenbach reference time, relative weekdays, weekday sets, approximate
  durations, calendar months), wired into the reader as a bias, calendar index. Design and
  measures: `docs/ALGEBRE_TEMPS.md`.
- **Shared journal / multi-agent with permissions** — namespaces, read-only vs write
  access. *Problem:* contradicts the single-user, local-first design at the start.
- **Interoperable export/import — à finir.** `anima export` (md / json) and the `anima
  import` adapters exist; an open, versioned journal format for migrating to or from other
  systems does not.
- **Bench harness for the user's own vault — à finir.** `anima-bench` (stage 0, Rust) and
  the Python bench are published; running LongMemEval on one's own data is still manual.
- **Multilingual stemming — à finir.** The index already uses 4-grams (language-free); no
  smarter multilingual stemming.
- **Interactive ledger timeline — à finir.** The Chrono view lists journal events; no
  supersession graph.

## Choose the judge from the app (local or cloud) — idea

**Idea (maintainer, 26 Dec).** Let the user choose the third-party judge in the Studio app
itself: a local model (mlxcel-server / llama.cpp) or a cloud provider with its own key.

**Why.** The 81.4 % number is self-judged; the third-party re-score (docs/JUGE_TIERS.md)
was run offline by two fixed judges. Letting each user pick their own judge puts the check
in the user's hands and makes the verdict reproducible.

**Problems.** The app has no evaluation screen yet; what is judged (a benchmark run? a
question on the user's own vault?) has to be decided. A cloud judge needs a key and a cost
line — the local-first, zero-key promise stays the default. The core itself must stay
deterministic and LLM-free.

## Studio calendar view — to do (front, not built)

**What.** A month grid in the Studio: the days where the journal has something are lit
(facts, occurrences, deadlines), clicking a day filters the Chronologie on that day.

**What exists.** The engine has the index: `crates/anima-core/src/calendrier.rs`
(`Calendrier::depuis`, `grille_mois`, gaps, counts) and `anima calendrier [AAAA-MM]`.
The snapshot would need to carry the day list.

**Status.** To do — front-end work for the Tauri app, open to a contributor
(`apps/studio/ui/GUIDE.md`, Open ideas). Not for the core team now.

## Query expansion — measured, not adopted

**Idea.** Before `anima contexte`, a short LLM call appends 8-12 words (synonyms, places,
verbs) to the question so the BM25 reaches turns that share no word with it
(« religious activity » → « church, service »).

**Measured (26 Dec, 24 framed questions).** Keyword-in-context 21/24 → 22/24; reader score
18.0/24 over six passes against 17.14/24 over seven (permutation p = 0.23 — not proven).
No BM25-weakness trigger found. Details: `docs/RESEARCH.md`.
