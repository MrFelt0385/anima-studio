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
