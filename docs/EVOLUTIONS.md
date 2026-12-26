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

What already exists is not repeated: the MCP server ships in the CLI (`anima mcp`, with
`anima_contexte`, `anima_ingestion`, `anima_occurrence`, `anima_why`, `anima_search`…), and
`anima sante` already reports orphans, contested facts, overdue deadlines, idle topics.

Left, in order of expected impact:

- **Agent bridges** — ready-made MCP configs and hooks for Claude Code, Cursor, Continue,
  Aider, OpenWebUI. *Why:* adoption lever #1. *Problem:* each client has its own config
  format and changes often; the docs must be tested against real clients.
- **Hybrid retrieval, optional** — keep BM25 as the default (fast, local, free) and add an
  opt-in dense mode (ONNX / bge / nomic) on top. *Why:* the failures left are recall
  failures on multi-session questions. *Problem:* embeddings add a model to ship or
  download, an index to rebuild, and a cold-start cost; the core must stay usable without
  them, and the gain is unmeasured.
- **Entity index + supersession chains** — track mentions of people, projects, objects and
  follow "actually it's X, not Y" without an LLM. *Why:* multi-session counting is the
  weakest type (69.2%). *Problem:* entity resolution is NLP-lite — the line between a
  cheap regex and a hidden "smart" layer is thin, and the registry already carries
  `statut` / date supersession by hand.
- **Consolidation cycle ("dream")** — an offline, optional pass that proposes topic merges,
  supersessions or anchor summaries, always under human control. *Why:* memory hygiene.
  *Problem:* it needs a model (local or paid); proposals must be reviewable, and the
  journal stays the truth.
- **Memory health in the app** — surface `anima sante` in the Studio UI (topic coverage,
  orphan facts, density, last activity). *Why:* `anima sante` exists but is CLI-only.
  *Problem:* read-only display; the numbers must match the CLI exactly.
- **Verbatim contracts** — mark certain sentences (proofs, decisions, numbers) as
  non-negotiable and always injected first. *Why:* a stronger verbatim promise. *Problem:*
  the journal is immutable — a contract needs its own event kind and a way to release it.
- **Temporal algebra in the engine** — operators ("3 days before", "last time", "between
  X and Y") instead of delegating the arithmetic to the model. *Why:* temporal reasoning
  was the biggest failure source before `--today` (49/101 failures). *Problem:* needs a
  date parser; `[jN]` ordinals already carry half of it.
- **Shared journal / multi-agent with permissions** — namespaces, read-only vs write
  access. *Why:* teams and multi-agent setups. *Problem:* contradicts the single-user,
  local-first design at the start; a permission model is a big change for the journal.
- **Interoperable export/import** — an open journal format to migrate from or to other
  memory systems. *Why:* lock-in is a fear buyers have. *Problem:* a format has to be
  specified, versioned and tested; the importers today are one-way (ChatGPT, Claude).
- **Bench harness for the user's own vault** — let anyone run LongMemEval, or a subset,
  on their own data. *Why:* proof of use. *Problem:* the dataset is 265 MB; the harness
  needs an LLM key to measure reading (extraction + judge), so "free" is not guaranteed.
- **Longer-term bonuses** — multilingual stemming, an interactive ledger timeline
  (supersession graph), and a "frontier reader routing" (a big model only on hard
  questions — already tested and rejected in `RESEARCH.md` for cost).
