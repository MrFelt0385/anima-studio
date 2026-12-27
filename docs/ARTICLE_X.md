# 85.8% on LongMemEval-S with a 13-cent reader — and no LLM in the memory engine

**Title options**
- Memory that doesn't ask an LLM for permission (85.8% on LongMemEval-S, no API key in the engine)
- 429/500: a memory engine with zero LLM in the core
- Your agent forgets you every morning. Mine writes an evidence table.

**Cover**: docs/assets/social-preview.png

---

Every agent "memory" product does one of two things: it re-embeds the transcript and searches it, or it calls a language model at write time to extract and rewrite facts. Both bill you on every message. Both blur the line between what was *said* and what the system *decided*.

I built the opposite: **ANIMA Studio**, a small Rust memory engine — a journal, dated facts, topics as plain Markdown, a 1000-token wake-up packet. No API key is needed to run it. No model sits inside the core. It is local, single-user, MIT, and it holds an **85.8% score on LongMemEval-S (429/500)** with a reader that costs 13 cents per million tokens.

This is the story, the numbers, and the two dozen dead ends.

## The bet: a journal is the only truth

Every fact, proof, supersession and rejection is an event appended to a hash-chained journal. Nothing is ever edited or deleted; a correction is a new event. Each fact is born with a **status** — live, superseded, rejected, dormant — its date and its origin, so "what I believe now" is a computed view of a ledger, not a rewritten paragraph.

Topics are Markdown notes in an Obsidian vault: goal, next step, deadline, anchors, sub-goals. You can open them, edit them by hand, put them in git. The SQLite index is disposable — `anima index rebuild` recreates it from the journal.

And what gets remembered is the **verbatim**, not a paraphrase: the wake packet lifts full anchor lines from the journal because everything measured said summaries lose the details that matter.

## What the agent receives

Once per session, a compact packet (default budget: 1000 tokens), always in the same order — active topics with goal, next step, age in days and last journal line; the most recent fact per topic; the latest facts verbatim; two facts injected in full.

Every turn after that, if your message mentions a topic, a small topic packet follows: goal, next step, recent facts, due deadlines. If nothing matches, nothing is injected.

Search is SQLite FTS5 over the facts with **words + character 4-grams** — a language-free stemmer so French `décision`/`décisions` match — BM25 ranked.

For a hard question, the reading context (`anima contexte --large`) is built by the engine, not by a prompt: a temporal window around the question, a date registry, a numbered occurrence registry for counting questions, entity expansion across co-mentions, and the occurrences each session carries locally.

## The bench, measured honestly

The bench is **LongMemEval-S**: 500 questions over full histories, six question types. My reader is DeepSeek (v4.1 flash, $0.13/Mtok input), the judge is the same model with the official prompt, temperature 0.

The protocol was fixed before spending a token:

1. **Stage 0 — free.** Test the hypothesis without an LLM (coverage, recall@k, oracle checks). No signal, no spend.
2. **Stage 1 — 120 paired questions**, same reader, same judge, same sample. Threshold: +4 points and McNemar p < 0.10.
3. **Stage 2 — 500 questions** only if stage 1 passes.
4. Every hypothesis is written down before it is run: what it costs, when it stops.

**Results, in order:**

| pipeline | score (500 q) |
|---|---|
| simple pipeline | 0.472 |
| selector BM25 + dense, top-5 sessions, temporal prompt | 0.772 (386/500) |
| two-pass reading: the reader writes an evidence table, then answers | 0.814 (407/500) |
| + temporal window, date and occurrence registries, entity expansion, preference capture, local occurrences | 0.850 (425/500) |
| **+ routed reader prompts — a recommendation prompt for the 30 preference questions** | **0.858 (429/500)** |
| oracle context — gold sessions only (current protocol) | **0.914 (457/500)** |
| same context read by a frontier model (Claude Sonnet 5.6) — projected | 0.920 |

All scores above are self-judged: the reader's model is also the judge, with the official prompt. The same 429 answers re-scored by two independent judges: **Claude Sonnet 5.6 at 0.780, Gemini 4 Neon at 0.818**. Both see what the reader sees — and both are harder.

The full-context baseline published for this bench is 60.2% (GPT-4o). Published systems at 90–97% (Zep, Mastra, ContextStream…) read with frontier models; at an equal reader (GPT-4o), Zep sits at 71.2%.

## What worked: one gesture, then a small router

The first lesson was that **retrieval was never the bottleneck**. When the right sessions are in the top-5, answers are right 86.5% of the time; when they are not, 35.9%. Recall@5 is 0.960. The reading side was the problem.

The one hypothesis that paid was almost embarrassingly simple: **make the reader write its own evidence table before it answers.**

> One row per mention: date | speaker | verbatim quote (≤ 20 words) | item or value | status. List EVERY mention — counting questions need them all. The most recent rows go LAST. Never invent a quote. Finish with `TOTAL: N`.

Then a second call answers from that table plus the usual context, instructed to count rows and let the latest date win. Result: **+6.9 points** on one 120-question sample (0.881 vs 0.811, p = 0.003) and **+6.1 points** on a fresh sample with rebuilt observations (0.839 vs 0.778, p = 0.007). Every question type went up.

The gesture is the point: the reader does not decide. It writes first, then answers.

The second gesture is smaller: a rule-based router spots the 30 questions that ask for a recommendation ("can you suggest…", "any tips…", but not "the restaurant you recommended") and sends them to a single recommendation prompt instead of the evidence table. Thirty out of thirty, zero false positives on the 500. Those 30 go from 22 to 29 — and every judge agrees. The same trick over the 212 counting questions was tried: flat, 174 → 174.

## What died: two dozen dead ends, published

Everything I tried on top of that is in `docs/RESEARCH.md`, with its number and verdict: question-type routing (−3.3), exhaustive sweep for counting questions (−0.3), k = 8 sessions (+0.8, nothing), a verification pass (−0.6), role-aware packing (−1.9), pre-computed counts (−0.3), relative dates resolved inline (−0.8), answering from the table alone (−2.5), a verdict column per row (−1.7), a 40-word quote (−2.2), four status values (−0.9)…

And an **ingestion ledger** — one line per mention, extracted once, then a per-question dossier — the idea every model I asked ranked first: −3.9, −1.4, −3.1 points in its three forms. The extraction duplicates items ("acoustic guitar" vs "Yamaha FG800 acoustic guitar"), and the counting questions stop counting.

The latest batch, measured on the same 500: a best-of-3 vote on the answer (projected 0.825), a tool-using planner–reader loop (tools asked for on 8 of 75 failures, no effect), entity expansion (6 gained, 2 lost, p = 0.29), a counting prompt over the occurrence registry (174 → 174).

Keeping the failures is not humility, it is a map: names of what NOT to try, with prices attached.

## New: it speaks MCP, explains itself, and imports your history

**`anima mcp`** — a Model Context Protocol server over stdio (newline-delimited JSON-RPC 2.0), read-only by default. Four tools: `anima_wake` (the wake packet), `anima_dossier` (living facts, with the old → new chain), `anima_search`, `anima_why`. A fifth, `anima_fact`, appears only with `--allow-write`. It is the exact handshake Claude Code, Cursor and Claude Desktop send:

```bash
claude mcp add anima -- anima mcp --vault ~/path/to/vault
```

**`anima why <ref|question>`** — the proof record. Quote, date, source, proof level, the full supersession chain (old → new), contests, journal events. "Why do you believe this?" is now a command, not a promise.

**`anima import`** — bring an existing life: a ChatGPT export, a Claude export, Claude Code transcripts (JSONL) or a facts file. Only human messages are kept, dated by their own timestamp; durable assertions are extracted deterministically (no LLM — questions, requests and secrets are dropped), filed under a topic named after the conversation, and submitted to the arbiter with `source = s:<format>:<conversation id>`. Duplicates are ignored, provenance is always there. Both French and English patterns are covered.

**Install in one line:**

```bash
curl -fsSL https://raw.githubusercontent.com/MrFelt0385/anima-studio/main/scripts/install.sh | sh
```

Prebuilt binaries for macOS (arm64, x86_64) and Linux x86_64 are attached to the GitHub release.

**Try it in four commands**

```bash
anima --help
anima wake --vault <path-to-vault>              # print a wake packet
anima why <REF|question>                        # the proof behind a fact
anima-bench lme longmemeval_s_cleaned.json      # BM25, 500 q, no key
```

The Rust bench is deterministic, needs no key and prints the stage-0 numbers in seconds. `cargo test` is green (185 tests), and `sh scripts/dogfood.sh` replays a full session plus a 9/9 MCP handshake against a throw-away home.

https://github.com/MrFelt0385/anima-studio

## What I still want to know

The engine is v1.0, single-user, macOS first, and it was born from a question about human memory: how a mind holds *topics* rather than transcripts. What is still open: the counting questions (212 of the 500, 0.821), multi-session (0.699), the gap between the engine and the oracle (32 questions), and how a frontier reader behaves when only the unsure questions are escalated to it — read with Claude Sonnet 5.6, the same context recovers 56% of the failures and keeps 59 of 60 successes. That is the next experiment, not a promise.

If you try it, or if you steal the evidence table for your own memory stack, tell me what it gives.

MIT — cite the author's ORCID 0009-0000-1482-3137 if you use the work.

#AIagents #Rust #LLM #Memory #LongMemEval #HermesAgent #ANIMAStudio #LocalFirst #OpenSource
