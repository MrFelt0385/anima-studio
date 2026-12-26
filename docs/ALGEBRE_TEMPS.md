# Time algebra — design notes

The reader gets dated lines annotated with an absolute day number (`[jN]`, days since
1970-01-01), and `anima jours` computes a gap between two dates. What it does not do is
understand a temporal expression in a question: "three days ago", "last week", "between
the 3rd and the 10th", "the last time I…". This file is the working design.
Branch: `feat/algebre-temps`.

## Two pieces, both needed

### 1. The calendar — an index of days (the data side)

A derived table, never a source of truth: one line per touched day, rebuilt from the
journal and the facts at will (like the search index).

For each absolute day: number of journal events, of live facts, of deadlines, and
per-topic / per-actor touch lines. What it answers structurally:

- what happened on a day or between two days;
- the first and the last day an entity was touched;
- the gaps — days with nothing (so the answer can be "the journal has nothing between
  those bounds" instead of "not found");
- counts: days since, days between, days active.

Granularity: exact day when the date is known; month or year when the source only says
"in May" — an approximate date stays approximate.

It also gives the Studio a natural view: a month grid, days lit when something happened,
clicking a day filters the Chronologie on that day. A good visible task for a front
contributor.

### 2. The parser — understanding the expression (the question side)

Turns a question + today into a day window (or a superlative flag):

- relative: today, yesterday, the day before yesterday, N days ago, last week / month /
  year; French: aujourd'hui, hier, avant-hier, il y a N jours, la semaine dernière, le
  mois dernier, ce matin…
- absolute: on 2025-05-20, le 3 mai, en mai 2025, in 2024;
- ranges: between X and Y, entre X et Y, from X to Y, depuis X, before/after X;
- superlatives: the last time, la dernière fois, the first time, la première fois.

`today` is always passed in — no hidden clock, the result is deterministic and testable.
Output: an interval of absolute days `[from, to]`, or a superlative.

## Wiring

If the question yields a window, the reader keeps only the lines inside it and ranks by
day. An empty window is reported with its bounds.

A superlative is **not a duration**. « la dernière fois » names no day by itself and the
parser cannot turn it into a date: it is an operation on the lines that match the rest of
the question (BM25) — keep the most recent one, by the date the line carries (its
`valide_du` / journal timestamp; the journal order breaks ties), or the oldest one for
« la première fois ». The temporal anchor comes from the fact itself, not from a computed
window. When a question combines both (« la dernière fois en mai »), the window and the
superlative intersect: filter on the window first, then take the last remaining line.

Nothing in the core calls a model.

## Measure

LongMemEval temporal-reasoning questions are the weak spot of the weak types (83.5 % in
the last run). The feature is kept only if it gains at least two points on that subset.

## Order — where we stand

1. **Done (5382ade).** Parser + its unit tests (French and English expressions), CLI
   `anima temps`. Convention: today = 0, « il y a 3 jours » = j − 3 (2026-12-26 → 2026-12-23).
2. **Done (8b9aa29).** Wiring into `contexte()` and `contexte_large()`. Measured on the 23
   temporally framed LongMemEval questions with no LLM, a hard filter lost the proof
   (15/23 against 22/23 without it): the window is now a **bias** — BM25 on the window's
   segments first, then the global BM25 as a complement (23/23). Superlatives add a note
   without reducing the lines to one; ensembles still filter strictly.
3. **Done (7669cb0).** Calendar index (`calendrier.rs`, rebuilt from the journal; tests on
   counts, gaps, months) + `anima calendrier [AAAA-MM]`; « la dernière / la première fois »
   also served in `contexte_large()` (be73d7a).
4. **Targeted check done, no LLM** (ea98b12): 23 temporally framed questions of
   LongMemEval, proof present in 23/23 contexts (22/23 without the window bias).
5. **Targeted LLM run** (26/12, `bench/scripts/cible_temps_llm.py`): the 24 temporally
   framed questions only, same reader/judge as v68 — **17/24 against 15/24** without the
   temporal algebra. The full 500 bench is not launched.
6. **Refinements tried** (same 24 questions): a ±3 day tolerance around the window (after
   the exact window, before the rest) → 17/24 unchanged; capping the window to half the
   line budget so the global BM25 keeps its share → 17/24, the one loss repaired (the
   context was 80 lines of the same day). The proof is in 24/24 contexts. The remaining
   misses are the reader's (proof present, answer "no record") or the game's own date drift.
   on the `front` branch.
