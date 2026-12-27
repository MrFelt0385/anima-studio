# Evolutions — ideas, why, and what stands in the way

Open ideas for ANIMA Studio, kept here so they are not lost. Each one says what it
would solve and what makes it hard. None of them is implemented unless noted.

## 1. Ingestion — one pass per session, never twice

**Done (v0.1.0-alpha.6).** `anima ingestion --a-faire [--json]` lists the sessions that
have no occurrence yet (an occurrence's `source` is `s:<session id>`). This makes the
initial import resumable and prevents a second pass over a session already ingested.

**Done 27 Dec.** `anima ingestion --executer [--url U] [--modele M] [--limite N]` is the
runner: it walks the pending queue one session at a time, posts `GUIDE` + the dated
session to an OpenAI-compatible endpoint (http://, JSON `messages` — a local
`mlx_lm.server`, llama.cpp, or a local proxy in front of a remote API), reads the JSON
lines back (`ingestion::occurrences_de`, tolerant to markdown and prose), and writes all
the occurrences of that session **at its end** under source `s:<id>`. A cut leaves the
session pending: the next run resumes it. `--url`, `--modele`, `--cle` (or
`ANIMA_LLM_URL`, `ANIMA_LLM_MODEL`, `ANIMA_LLM_KEY`); the endpoint's `usage` is printed
per session; when a key is given a remote-cost line is printed. The app button is front
work.

**Still open:** the idle runner (#5) and incremental ingestion (#6).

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

**Done 27 Dec.** `preferences::from_events` reads the **user** turns and returns one dated
sentence per preference marker (« je préfère », « j'aime mieux », « I prefer », « I hate »,
« my favorite »…, word-bounded, French and English). They enter `lecture::lignes` as lines
of genre `preference`, so BM25 chooses them like any fact (simple context, and the
OBSERVATIONS block of the large context). CLI: `anima preferences`. Derived at read time,
nothing stored; writing them back as `TypeFait::Preference` facts is left for later if a
measure justifies it.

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
- **Entity index + supersession chains — done 27 Dec (`entites.rs`)** — track mentions of people, projects, objects and
  follow "actually it's X, not Y" without an LLM. *Why:* multi-session counting is the
  weakest type (69.2%). *Problem:* entity resolution is NLP-lite — the line between a
  cheap regex and a hidden "smart" layer is thin.
- **Consolidation cycle ("dream") — done 27 Dec (`anima reve`).** The offline pass is
  `reve::plan` — the doctor's findings plus the *near*-duplicates the doctor does not
  see (same subject, ≥ 60 % of the content words in common, the most recent kept), each
  proposed as a `Fusionner` ordonnance. It proposes and writes nothing without
  `anima reve --appliquer <id>` (the journal stays the truth). *Still for later:* anchor
  summaries (they need a model), and a scheduled night pass.
- **Memory health in the app — to build (front TODO).** The CLI is done on `main`:
  `anima sante` (dimensions + indice), `anima docteur` (ordonnances O1…, `--appliquer`),
  `--dossier` and `--propositions` (LLM tier under validation, `bench/scripts/docteur_llm.py`).
  The Studio UI does not show it yet. TODO (ui): a « Santé » tab — dimensions table (indice,
  faits par statut, sujets, périmés, doublons, sans source, contestés, orphelins) and the
  doctor's ordonnances; the snapshot must carry `sante` (Sante::to_json) and `ordonnances`
  (diagnostiquer → to_json). Watch out: `.panneau` is hidden while the body has the class
  `sans-ecriture`. Spec: docs/SANTE_MEMOIRE.md §7–§9 (on `main`).
- **Temporal algebra in the engine — done (26 Dec).** Date translator (windows, civil
  periods, Reichenbach reference time, relative weekdays, weekday sets, approximate
  durations, calendar months), wired into the reader as a bias, calendar index. Design and
  measures: `docs/ALGEBRE_TEMPS.md`.

- **Shared journal / multi-agent with permissions** — namespaces, read-only vs write
  access. *Problem:* contradicts the single-user, local-first design at the start.
- **Interoperable export/import — done 27 Dec.** `docs/FORMAT_JOURNAL.md` documents the
  `anima-journal` v1 exchange format (envelope, event fields, hash rule, chain), and
  `anima import journal <file>` checks the chain before writing into an empty home.
  `anima export` (md / json) and the `anima import` adapters (ChatGPT, Claude, Claude
  Code) are unchanged.
- **Bench harness for the user's own vault — à finir.** `anima-bench` (stage 0, Rust) and
  the Python bench are published; running LongMemEval on one's own data is still manual.
- **Multilingual stemming — done 27 Dec.** `lecture::radical` strips a light suffix set
  (FR + EN: plural -s/-es, -ed, -ing, -ment) from the query words before BM25 — the FTS
  index keeps its own language-free 4-grams. No dictionary: `watering` and `water` meet,
  `décisions` and `décision` meet. Measured with the 500-question run.

## Query expansion — measured, not adopted

**Idea.** Before `anima contexte`, a short LLM call appends 8-12 words (synonyms, places,
verbs) to the question so the BM25 reaches turns that share no word with it
(« religious activity » → « church, service »).

**Measured (26 Dec, 24 framed questions).** Keyword-in-context 21/24 → 22/24; reader score
18.0/24 over six passes against 17.14/24 over seven (permutation p = 0.23 — not proven).
No BM25-weakness trigger found. Details: `docs/RESEARCH.md`.

## Graph engineering — the shared state (Dec 2026)

A compiled note — « Graph Engineering: The Andrew Ng Playbook » (12 pages, independently
compiled, not by Ng; built on the DeepLearning.AI + Neo4j + Google ADK *Agentic Knowledge
Graphs* course, July 2026) — puts it plainly: *a loop externalizes revision, a chain
externalizes task order, a network externalizes role specialization, and a graph
externalizes shared state and relationships*. When several workers must preserve facts
across sessions, coordinate without copying transcripts and explain why a result changed,
the system needs a durable information layer.

That layer is our journal and our proof chain: the answer to « why did a result change? »
already exists (`anima why`, the supersession chain), and facts carry provenance and a
proof level. What is not built yet: typed relations between entities (issue #10), a
supersession graph view (issue #17), and the multi-agent shared state with permissions
(issue #13). Their answer is Neo4j; ours stays the journal — no graph database.
