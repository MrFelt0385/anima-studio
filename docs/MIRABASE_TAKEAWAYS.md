# Mirabase — what to take, what to leave (27 Dec 2026)

Source: post @hsianghui, 26 Dec 2026 — https://x.com/hsianghui/status/2136926779336188399 →
https://github.com/mirabase/mirabase (Apache-2.0).

**What it is.** An open-source context system: a « Context Compiler » turns versioned
files + searchable knowledge + long-term memory into **one cited, token-budgeted context
pack per task**, shared by Claude Code, Codex, Cursor and any MCP client. REST API + SDKs
(TypeScript, Python, Go), per-client permissions, cloud or self-host, a console with a
memory graph that traces a memory back to its source sentence and file version. Their
claims: LoCoMo (1,540 questions, Claude Haiku) 5,510 input tokens instead of 31,299
(−82 %) at 82.92 % vs 86.10 % full-context accuracy (96 % kept); 22/22 on a synthetic
project set; EverOS 82.21 % vs MemOS 80.76 % vs Mem0 64.20 % (gpt-4.1-mini).

**What we already have.** The same pitch, in another shape: several agents, one memory,
permissions (actors, authorities, `perso:<acteur>` spaces), citations (refs `F-`/`E-`,
source `s:<id>`, `anima why`), a token budget (`contexte_large`, wake), MCP (`anima mcp`),
a local-first journal whose chain verifies offline.

## Worth taking — in order

1. **The cost figure.** They publish « −82 % of input tokens for 96 % of the accuracy »;
   we publish accuracy only. Cheap and convincing: have the bench record the size of the
   context it sends (characters, ≈ tokens) next to the score, and compare with a naive
   full-context or top-k baseline. *Card title: « Bench: log the token cost of the
   context, compare to full-context ».*
2. **Trace back to the sentence.** Their console shows, for a memory, the exact source
   sentence and the file version. We have the refs and the source id (`s:<id>`) but not
   the sentence pulled back out. `anima why <F-…>` could print the quoting sentence (or
   the turn) that carries the proof, not just the event chain. *Card: « `anima why` —
   show the source sentence, not only the chain ».*
3. **A distribution command.** They install with `npx @mirabase/mcp install` or one
   Docker container. We ship four release archives; a one-line install script and a
   « Start » block in the README would lower the first step. *Card: « install script +
   quick start in the README ».*
4. **LoCoMo as a second public bench.** Our 500 is LongMemEval; their numbers are LoCoMo
   (1,540 questions). LoCoMo is already in the bench corpus (`bench-publics/locomo10.json`,
   `locomo_ablation.py`, `locomo_full_lignes.jsonl`) → re-run it under the same protocol
   and publish the table next to theirs, to catch a benchmark-specific overfit. *Card:
   « Bench: LoCoMo under the current protocol, publish the table ».*
5. **The memory graph, visual.** Node → sources, zoom, card. That is front work (the FRONT
   branch owns it) — note it for whoever takes the front. *Card (Front): « Memory graph
   view — facts → links/entities → sources ».*
6. **Pack per task, not per question.** They compile one pack for a task and keep it
   coherent. We answer per question. Not urgent; worth watching if we ever run long
   agentic tasks. *Card: « Context packs per task » (later).*

Cards opened: #33 (token cost), #30 (source sentence), #37 (install script), #34 (LoCoMo),
#38 (memory graph, front), #32 (context packs per task).

## Not to copy

- The server-and-cloud shape: ANIMA is local-first, a journal you own, no account.
- A graph database as the store: our links are events, the SQLite mirror is disposable.
- Three SDKs and a REST API: out of scope; the MCP server is our interface.
- Their benchmark scores themselves: not re-run here, quoted from their README.

## What the comparison says about our position

The demand they address (several agents, one memory, permissions, citations, a budget) is
the one we just answered — they sell it with a server and a cloud; ours is a verifiable
local journal with a two-pass reading protocol and zero dependency. To make that visible
we need the same kind of numbers they print: **cost per answer** and **a second bench**.
