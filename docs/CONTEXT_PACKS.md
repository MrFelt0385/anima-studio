# Context packs per task — design note (#32)

What a « pack » is, where the idea comes from, when it pays, and what ANIMA would
need to change for one. Written 27 Dec 2026. **No code**: the card says a design note,
measured only if a real use exists.

## 1. The idea, and its family

**Mirabase** (the post that opened this card) makes a « Context Compiler » that turns
versioned files, searchable knowledge and long-term memory into **one cited,
token-budgeted context pack per task**, shared by Claude Code, Codex, Cursor and any
MCP client. One pack for a task, not one context per question.

« Context pack » is not a spec yet — it is an emerging name for a reusable bundle
(Dawiso, Jun 2026: definitions, reference data, tools, guidance, prepared once, reusable
across agents and sessions; « the hard part is governing the contents », a pack of
stale context standardises bad answers). MarkDone uses the same word for something
narrower: a reviewable Markdown file that hands local sources to a model.

Its parents in the field:

- **Context engineering** (Anthropic, Sep 2025) — the question is not « what prompt » but
  « what configuration of tokens is most likely to give the behaviour we want »: the
  smallest set of high-signal tokens, compaction at the end of the window, structured
  note-taking outside the window, sub-agents that return summaries, just-in-time
  retrieval instead of loading everything up front. « Context rot » — a longer context
  does not mean a better one.
- **Progressive disclosure** (Agent Skills, Oct 2025) — three layers: the metadata of
  every skill (always visible), the body (when the task asks for it), the referenced
  files (when they are needed). The pack is the « body » of a task.
- **The cost of rewriting the prefix** (NeurIPS 2026, prefix stability) — an append-only
  prefix turns full-rate input processing from Θ(N²) to Θ(N); switching the system prompt
  between phases breaks the cache **silently** and was measured at **+24.6 %** cost.
  A stable pack is a caching asset; a pack that changes every question is not.
- **Compression is not free** (arXiv 2608.06503, Aug 2026) — recurrent (LLM) context
  compression weakens the pull of recent interactions: more blocked actions, repeated
  exploration, run-to-run instability. TRACE evaluates each compaction by paired
  continuations from the same state. So a pack that summarises the past is a filter on
  top of the paste, with a measured failure mode.

## 2. What a pack would be in ANIMA

A **task-scoped, frozen view of the journal**: the facts, preferences, occurrences and
links a task needs, with a token budget, the refs of every line, and **the journal head
(`seq`) it was compiled at**. Frozen so that everything the several questions of the task
read is identical (a stable prefix); the head lets one say afterwards what changed.

It is a **derived view**, like `entites` and `preferences`: nothing stored, recomputed
from the journal — or, if it must be shared or cited, one event that records the
compilation (`seq` of the head, budget, task label).

## 3. Today in ANIMA

- `anima contexte` is **per question**: BM25 (+ radical) on the dated lines, then the
  expansions (typed links, entities), then the dated context block. `--large` adds the
  sessions and the two registries. 19,724 tokens per question against 122,324 for the
  full haystack on the 500 (−84 %, #33).
- The **wake packet** is the closest thing to a pack we already have: one per *subject*,
  drawn at session open, dated. It is parameterised by subject, not by task, and rebuilt
  on each call.
- There is no notion of **task** anywhere in the engine: a call is a question. The 500
  bench is one question → one context.

## 4. When it pays — three conditions

1. **Repetition.** Several questions or agents share the same task. With one question,
   a pack is just a context *larger* than the per-question one (between our 19.7k and the
   122k full-context) and pays nothing.
2. **Stability.** The pack is a byte-identical prefix inside a loop — that is where the
   caching argument (Θ(N²) → Θ(N)) bites, and where an unstable prefix **costs** (the
   +24.6 %).
3. **A long task.** Something spanning turns: an agent reading, deciding, acting. A
   question-and-answer bench has no task to scope.

Today ANIMA meets none of the three on its reference path. That is why the card stays a
note: **measure only if a real use exists**. The first real use will likely be an agent
working through MCP on the vault (a task of several steps, same subject, same day).

## 5. What it would change — the sketch

- A task has a name and a scope: `tache` = a subject + a date + a budget.
- Compilation: `anima pack "<tache>" --budget N` → same selection path as the context
  (facts of the subject, typed links, entities, preferences) but **without the question
  query** — selection by scope, not by BM25 — rendered once, refs kept, head recorded.
- Consumption: `anima contexte --pack <tache>` reads the frozen pack instead of selecting
  again; the two-pass protocol (evidence table → answer) is the same.
- Validity: the guard stays at read (a supplanted or retracted fact is never served). A
  pack compiled at `seq` 400 that is read at `seq` 450 must say so, or be recompiled —
  the cost of that check is one comparison.
- There is no new store. If the pack has to be shared between agents, it is an event in
  the journal, chained like the rest.

## 6. What we would need to see before building it

- One real task of ≥ 3 steps on the vault, through MCP, with an agent that would
  otherwise call `contexte` per step.
- The measure: cumulative input tokens for the task, per-question context vs pack, and
  accuracy on the task's questions — the same spirit as #33.
- A cache argument only if the client we serve (MCP) caches prefixes at all.

## 7. Not to take

- The server and the SDKs (already refused for Mirabase: local-first, no account).
- Recompiling the pack at each question — that is the per-question context again.
- Aggressive summarisation inside the pack (2608.06503: instability).
- A pack that changes its prefix between phases (cache off, +24.6 %).
- A graph database to resolve the refs.

## 8. Open questions

1. Is the wake packet already a pack per subject — and should it be called one?
2. A pack frozen (snapshot, head recorded) or a view recomputed at each read?
3. Who invalidates — the read-time guard alone, or an explicit `pack_refait` event?
4. Does a task have to be declared by the caller, or inferred from the subject and date?

## Sources

- Mirabase — post @hsianghui, 26 Dec 2026; github.com/mirabase/mirabase;
  our notes: `docs/MIRABASE_TAKEAWAYS.md` §6.
- Anthropic, *Effective context engineering for AI agents*, 29 Sep 2025.
- Anthropic, *Equipping agents for the real world with Agent Skills* (progressive
  disclosure), 16 Oct 2025.
- Dawiso, *What Are Context Packs?*, 15 Jun 2026.
- MarkDone, *How to build an LLM context pack from local files*, Jul 2026.
- arXiv 2608.06503 — *Towards Reliable Context Compression for Long-Horizon Agents*
  (TRACE), v2 Oct 2026.
- NeurIPS 2026 poster — *Prefix Stability for Prompt Caching in LLM Agents: When It Helps
  and When It Backfires* (openreview wH05wkngqx).
- Our bench: `bench/scripts/cout_contexte.py`, `bench/logs/logs_core_v68.jsonl` (#33).
