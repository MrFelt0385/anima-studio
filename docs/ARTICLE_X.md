# 85.8% on LongMemEval-S — with zero LLM in the memory engine

**Title options**
- Your agent forgets you every morning. Mine keeps a ledger.
- No LLM in the core: 429/500 on LongMemEval-S
- The memory that never asks a model for permission

**Cover**: docs/assets/social-preview.png

---

Every agent "memory" product does one of two things: it re-embeds the transcript and searches it, or it calls an LLM at write time to extract and rewrite facts. Both bill you on every message. Both blur the line between what was *said* and what the system *decided*.

**ANIMA Studio takes the opposite bet**: a small Rust memory engine — a hash-chained journal, dated facts, topics as plain Markdown, a 1000-token wake-up packet. No API key to run it. No model inside the core. Local, single-user, MIT.

And it holds **85.8% on LongMemEval-S (429/500)** with a reader that costs 13 cents per million tokens.

Here is how it works, what it scores, and the two dozen dead ends that got us there.

## In 30 seconds

```
   85.8 %   LongMemEval-S  (429 / 500)
   91.4 %   the oracle — right sessions handed in
    0.960   recall@5 — retrieval was never the bottleneck
    1 000   tokens for the wake packet
        0   LLM calls inside the engine
      185   tests, all green
```

One binary, no server, no account → https://github.com/MrFelt0385/anima-studio

## How it works

```
  your messages
        │
        ▼
 ┌─────────────────────────────────────────────────────┐
 │  JOURNAL — append-only, hash-chained                │
 │  fact · proof · supersession · rejection            │
 └─────────────────────────────────────────────────────┘
        │              │                 │
        ▼              ▼                 ▼
     FACTS          TOPICS            PROOFS
   dated, live /   Markdown:       quote, date,
   superseded       goal, next     chain old → new
        │
        ▼
 ┌─────────────────────────────────────────────────────┐
 │  WAKE PACKET — 1000 tokens, same order every time   │
 └─────────────────────────────────────────────────────┘
        │
        ▼
   your agent   ◀── "why do you believe this?" → anima why <ref>
```

## The bet: a journal is the only truth

Every fact, proof, supersession and rejection is an event appended to a hash-chained journal. Nothing is ever edited or deleted — a correction is a new event. "What I believe now" is a computed view of a ledger, not a rewritten paragraph.

Topics are Markdown notes in an Obsidian vault: goal, next step, deadline, anchors. You can open them, edit them by hand, put them in git. The SQLite index is disposable: `anima index rebuild` recreates it from the journal.

And what gets remembered is the verbatim, not a paraphrase: the wake packet lifts full anchor lines from the journal, because everything measured said summaries lose the details that matter.

## What the agent receives

Once per session, a compact packet (default 1000 tokens), always in the same order: active topics with goal, next step, age in days, last journal line; the most recent fact per topic; the latest facts verbatim; two facts injected in full.

Every turn after that, if your message mentions a topic, a small topic packet follows. If nothing matches, nothing is injected.

Search is SQLite FTS5 over the facts with words + character 4-grams — a language-free stemmer so French *décision/décisions* match — BM25 ranked.

For a hard question, the reading context (`anima contexte --large`) is built by the engine, not by a prompt: a temporal window around the question, a date registry, a numbered occurrence registry for counting questions, entity expansion across co-mentions, and the occurrences each session carries locally.

## The bench, measured honestly

LongMemEval-S: 500 questions over full histories, six question types. Reader: DeepSeek v4.1 flash ($0.13/Mtok input). Judge: the same model, official prompt, temperature 0.

The protocol was fixed before the first run:

1. **Stage 0 — free.** Test the hypothesis without an LLM (coverage, recall@k, oracle). No signal, no spend.
2. **Stage 1 — 120 paired questions.** Same reader, same judge, same sample. Threshold: +4 points and McNemar p < 0.10.
3. **Stage 2 — the full 500** only if stage 1 passes.
4. Every hypothesis is written down *before* it is run.

```
  pipeline                                         score
  ───────────────────────────────────────────────────────────
  simple pipeline                                  47.2 %
  selector — BM25 + dense, top-5                   77.2 %
  two-pass reading — the evidence table            81.4 %
  + temporal window, date & occurrence registries  85.0 %
  + routed reader prompts                          85.8 %   ← headline
  oracle context — gold sessions handed in         91.4 %
  same context, frontier reader (projected)        92.0 %
```

```
  47.2 %  ████████████
  77.2 %  ████████████████████
  81.4 %  █████████████████████
  85.0 %  ██████████████████████
  85.8 %  ██████████████████████▏
  91.4 %  ███████████████████████▊
  92.0 %  ███████████████████████▉
```

**Read the fine print.** All scores are self-judged (reader = judge, official prompt). The same 429 answers re-scored by two independent judges: **Claude Sonnet 5.6: 0.780** · **Gemini 4 Neon: 0.818**. Both are harsher than the reader — and both see what the reader sees.

The published full-context baseline is 60.2% (GPT-4o). Published systems at 90–97% (Zep, Mastra, ContextStream…) read with frontier models; at an equal reader (GPT-4o), Zep sits at 71.2%.

## What worked: one gesture

Retrieval was never the bottleneck: when the right sessions are in the top-5, answers are right 86.5% of the time; when they are not, 35.9%. Recall@5 is 0.960. The reading side was the problem.

The one hypothesis that paid is almost embarrassingly simple: **make the reader write its own evidence table before it answers.**

```
One row per mention: date | speaker | verbatim quote (<= 20 words)
| item or value | status. List EVERY mention — counting questions
need them all. The most recent rows go LAST. Never invent a quote.
Finish with TOTAL: N.
```

Then a second call answers from that table plus the usual context, instructed to count rows and let the latest date win. **+6.9 points** on one 120-question sample (0.881 vs 0.811, p = 0.003), **+6.1** on a fresh sample (0.839 vs 0.778, p = 0.007). Every question type went up.

The gesture is the point: the reader does not decide. It writes first, then answers.

The second gesture is smaller: a rule-based router spots the 30 questions that ask for a recommendation ("can you suggest…", "any tips…", but not "the restaurant you recommended") and sends them to a single recommendation prompt. **30/30 caught, zero false positives** on the 500. Those 30 go **22 → 29** — and every judge agrees. The same trick over the 212 counting questions was flat: 174 → 174.

## What died: two dozen dead ends, published

Everything tried on top of the table is in `docs/RESEARCH.md`, with its number and verdict:

```
  idea                               autopsy
  ───────────────────────────────────────────────────────
  ingestion ledger — 3 forms         −3.9 · −1.4 · −3.1
  question-type routing              −3.3
  answering from the table alone     −2.5
  a 40-word quote                    −2.2
  role-aware packing                 −1.9
  a verdict column per row           −1.7
  four status values                 −0.9
  relative dates resolved inline     −0.8
  a verification pass                −0.6
  exhaustive sweep for counting      −0.3
  pre-computed counts                −0.3
  k = 8 sessions                     +0.8 — nothing
  ───────────────────────────────────────────────────────
  best-of-3 vote                     projected 0.825
  tool-using planner–reader          no effect
  entity expansion                   +4/133, p = 0.29
  counting prompt over the registry  174 → 174
```

The ingestion ledger is the one that stings: one line per mention, extracted once, then a per-question dossier — the idea every model I asked ranked first. The extraction duplicates items ("acoustic guitar" vs "Yamaha FG800 acoustic guitar"), and the counting questions stop counting.

Keeping the failures is not humility, it is a map: names of what NOT to try, with prices attached.

## New: it speaks MCP, explains itself, and imports your history

- **`anima mcp`** — a Model Context Protocol server over stdio (newline-delimited JSON-RPC 2.0), read-only by default. Four tools: `anima_wake`, `anima_dossier`, `anima_search`, `anima_why`. A fifth, `anima_fact`, only with `--allow-write`.
- **`anima why <ref|question>`** — the proof record: quote, date, source, proof level, the full supersession chain (old → new), contests, journal events. "Why do you believe this?" is a command, not a promise.
- **`anima import`** — a ChatGPT export, a Claude export, Claude Code transcripts, a facts file. Human messages only, dated by their own timestamp; durable assertions extracted deterministically — no LLM, questions and secrets dropped — filed under a topic named after the conversation, with provenance `s:<format>:<conversation id>`. French and English patterns covered.

## Try it in 4 commands

```
curl -fsSL https://raw.githubusercontent.com/MrFelt0385/anima-studio/main/scripts/install.sh | sh

claude mcp add anima -- anima mcp --vault ~/path/to/vault

anima wake --vault ~/path/to/vault            # print the wake packet
anima why <REF|question>                      # the proof behind a fact
anima-bench lme longmemeval_s_cleaned.json    # BM25, 500 q, no key
```

Prebuilt binaries for macOS (arm64, x86_64) and Linux x86_64 are on the release page. `cargo test` is green — **185 tests** — and `sh scripts/dogfood.sh` replays a full session plus a 9/9 MCP handshake against a throw-away home.

## What I still want to know

The engine is an alpha (v0.1.0-alpha.8), single-user, macOS first, born from a question about human memory: how a mind holds **topics** rather than transcripts.

Still open:

- counting questions — 212 of the 500, 0.821
- multi-session — 0.699
- the 32-question gap between the engine and the oracle
- escalation: give a frontier reader only the questions the cheap one is unsure about. Read with Claude Sonnet 5.6, the same context recovers 56% of the failures and keeps 59 of 60 successes. Next experiment, not a promise.

If you try it — or if you steal the evidence table for your own memory stack — tell me what it gives. Issues are open, and the counting questions (212 of the 500) are the biggest lever on the table.

**MIT** — cite the author's ORCID 0009-0000-1482-3137 if you use the work.

https://github.com/MrFelt0385/anima-studio

#AIagents #Rust #LLM #Memory #LongMemEval #HermesAgent #ANIMAStudio #LocalFirst #OpenSource
