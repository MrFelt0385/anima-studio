# Retention and privacy — what the engine does with a fact

State of the code, 27 Dec 2026. This page says what ANIMA actually does, not what it
promises. Source of the questions: the survey's « trustworthy memory » section
(`docs/SURVEY_AGENT_MEMORY.md` §4, arXiv 2512.13564 §7.7).

## The rule

Nothing is deleted by the engine. The journal is append-only and hash-chained (SHA-256,
`anima verify`); every change is an event, never an `UPDATE`.

## Four ways a fact leaves the context, none of them an erasure

| state | event | served in the context? | reversible? |
|---|---|---|---|
| `supplantée` | `fait_supplante` | no — resolved at read (the read-time guard) | yes: a `retracte` of the supersession wakes the old fact |
| `écartée` | `fait_ecarte` | no | no (a new fact must be written) |
| `dormante` | `fait_dormant` | no by default — `anima contexte --avec-dormants` serves it again | yes: this flag |
| `contestée` | `conteste` | yes (flagged, listed by `anima sante`) | — |

- **Retraction** — `retracte` (objet = the ref of any event, `E-…`/`R-…`): the event is
  voided on replay and what it had displaced comes back. Authority `validation` only (A-1,
  the human).
- **Contestation** — `conteste` adds a `Contestation` (who, when, text); the fact stays
  alive and `anima sante` lists it.

## The right to be forgotten — `anima oublie`

Explicit, irreversible purge (`crates/anima-core/src/oubli.rs`): a fact (`F-…`), a whole
subject, or everything. The erased lines disappear; the remaining events are **re-numbered
and re-hashed** (seq 1..n); a final dated `efface` event records what was erased, when and
by whom. `anima verify` passes again on a chain that no longer contains the erased trace.
This is the only path that removes bytes.

## Who sees what

- **Spaces** — `""` (shared) and `perso:<acteur>` (private to one actor). `Facts::pour(reg,
  lecteur)` returns the shared space plus the reader's own private one; a `humain` actor
  (A-1) sees everything. Applied to the wake packet, `anima search`, `anima contexte`
  (simple and `--large`), and through them to MCP.
- **Actors** — A-1 human (cibles, validation, écriture); A-2 main agent (écriture);
  A-3 sub-agent (nothing without a mandate — `pour_le_compte_de`); A-4 crons (écriture).
  A writer without the authority is refused (`acteurs::peut`).
- **Exits of the data** — the wake packet, the dated context, search, the MCP tools, the
  export (`anima export`), the import (`anima import journal`). Every read path goes
  through the reader filter. `anima export` writes the whole journal to the file you name.

## What is NOT done

- **No encryption at rest.** The journal is plain JSON lines on your disk.
- **No TTL, no automatic purge.** Nothing expires by itself; a dormant fact stays until
  someone erases it or wakes it.
- **No access log.** The journal records writes, not reads; we cannot say which question
  read which fact after the fact (the context prints the refs it served, but it is not
  stored).
- **No per-field redaction.** A fact is one line; erasing it is `anima oublie`.

## What the survey asks, where we stand

- *access control* — done: actors, authorities, private spaces, reader filter on every read.
- *verifiable forgetting* — done: `retracte` is an event, `anima oublie` re-chains and
  records `efface`, `verify` checks the chain.
- *auditable updates* — done: every write is an event with its actor; `anima why` traces a
  fact back through its chain.
- *over-retention / leakage through indirect prompt attacks* — the context only carries
  what the reader may see, but there is **no retention duration** and no read log; a fact
  stays until erased.
