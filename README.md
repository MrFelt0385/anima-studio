# ANIMA Studio

![ANIMA Studio — a living, verbatim-first memory for AI assistants](docs/assets/banner.svg)

**A living memory for an AI assistant — local, single-user, free.**
The journal is the truth; every index is disposable.

> Your assistant forgets you between sessions. This one doesn't: a topic comes back, and
> its goal, its next step and the sentence that proved it are already there.

ANIMA Studio is a small Rust memory engine (core library, `anima` CLI, Tauri desktop app)
that lets an AI agent pick a long-running project back up without being told its goal or
its state again. It was born from a question about human memory — how a mind holds *topics*
rather than transcripts — and was then subjected to a public benchmark, one hypothesis at
a time, with the negative results kept on file.

- **License:** MIT
- **Author:** François Bernabe — ORCID [0009-0000-1482-3137](https://orcid.org/0009-0000-1482-3137)
- **Status:** v0.1.0-alpha.6 — single-user; macOS (Apple Silicon + Intel), Linux and Windows builds
- **Language:** English (README, docs, code comments, commit history). The personal vault data used in development is French.

**Jump to:** [Why it exists](#why-it-exists) · [How it works](#how-it-works-the-mechanisms) ·
[The benchmark, honestly](#the-benchmark-honestly) · [Quick start](#quick-start) ·
[MCP](#use-it-from-claude-code--cursor--claude-desktop-mcp) · [Install](#install) ·
[Import](#import-an-existing-history) · [Occurrence registry](#occurrence-registry--the-dated-list-of-what-happened) ·
[Memory health](#memory-health) · [Dogfood](#dogfood) · [Contributing](#contributing) · [Contributors](#contributors) · [License](#license)

---

## Why it exists

Agent "memory" products usually work one of two ways: they re-embed a transcript and
search it, or they call a language model at write time to extract and rewrite facts. Both
cost money on every message, and both blur the line between what was *said* and what the
system *decided*. ANIMA Studio takes the opposite bet:

1. **A journal is the only truth.** Every fact, proof, supersession, rejection, is an event
   appended to a hash-chained journal (`~/.anima/journal.jsonl`). Nothing is ever edited or
   deleted — except by you: `anima oublie` purges explicitly, re-chains the journal and
   writes an `efface` event. Corrections are new events.
2. **Facts are born with a proof status, not a summary.** Each fact carries its origin,
   its *status* (`vive`, `supplantee`, `ecartee`, `dormante`), its date of validity, and a
   verdict from an arbiter rule — so "what I believe now" is a computable view of a ledger.
3. **Memory is organised by topic, like a vault.** Topics are plain Markdown notes in an
   Obsidian vault (frontmatter: goal, next step, deadline, anchors, sub-goals). The vault
   is human-readable; the core only reads and writes it.
4. **What is remembered is the verbatim, not a paraphrase.** The wake-up packet injects
   full anchor lines from the journal — the numbers and sentences that carry the evidence
   — because everything we measured says summaries lose the details that matter.
5. **Zero LLM in the core.** Assembly, search, indexing, ranking, capture decisions are
   deterministic Rust. No API key is needed to run ANIMA Studio.

The friendly name of the first prototype was **ANIMA Memory** (Python); `anima-memory`
still names the Hermes plugin that talks to the engine. ANIMA Studio is its evolution.

The Hermes plugin is a thin Python shell written on the **Hermes Plugin SDK** (`hermes_sdk`,
Hermes 1.1): four typed subscriptions (`turn.before_start`, `turn.reply_ready`,
`session.compacted`, `turn.end`) and one tool (`anima_mem`). Every decision — wake
assembly, topic matching, capture, supersession — is a JSON call to the `anima` binary.

---

## How it works (the mechanisms)

### The wake packet — once per session
At the start of a session the agent receives a compact packet (budget `S`–`XL`, default
**1000 tokens**), always in the same order:

- **`## THEME — SUJETS ACTIFS`** — the active topics, with their goal, next step, age in
  days, and their last journal line. Sub-goals declared in a note's `sous_cibles` are
  attached under their parent (`↳`) rather than listed flat.
- **`## LE LEVIER`** — per topic, the most recent fact.
- **`## VOIX FINE`** — the latest facts, verbatim.
- **`## ANCRES — TEXTE INTÉGRAL`** — two recent facts injected in full (not truncated), plus
  the instruction for the reader to compute deadlines from dates.

### The mini packet — every turn after
When the user's message mentions a topic (by name, lexical score, or an *anchor* keyword in
the vault note), the next turn receives a small topic packet: goal, next step, recent
facts, due deadlines. When no topic is matched, nothing is injected.

### Search
SQLite FTS5 over the facts (and the vault notes), tokenized with **words + character
4-grams** — a language-free stemmer (French `décision`/`décisions` match), BM25 ranking.

### Capture
User assertions can be routed to a topic (title/slug, lexical, anchor), checked for secrets,
extracted (max 2 per message) and written only if the arbiter accepts them: a source or an
origin is required. Explicit decisions (`Décision : …`) and supersession ("finalement je
remplace X") are supported.

### The journal (ledger)
Append-only JSON lines, hash-chained, with references (`F-…`, `E-…`, `R-…`). `anima verify`
re-checks the chain. `anima ref <REF>` shows any event in full. The SQLite index is
rebuildable at any time from the journal (`anima index rebuild`).

---

## The benchmark, honestly

LongMemEval_S, 500 questions, full haystack. Reader: DeepSeek (v4.1 flash), official
yes/no judge, temperature 0. Public protocol and full log in [`docs/RESEARCH.md`](docs/RESEARCH.md).

| Pipeline | Accuracy (500 q) |
|---|---|
| Simple pipeline (v0) | **0.472** |
| SEL5+T — selector `b + 0.5·dense`, top-5 sessions, temporal prompt | **0.772** |
| Two-pass reading — the reader writes an evidence table, then answers from it (E1-11) | **0.814** (407/500) |
| **Through the engine's own context** — ingestion → occurrence registry → `anima contexte --large` → two-pass reading (26 Dec) | **0.840** (420/500) |
| Oracle context (upper bound) | 0.858 |

**The engine's own path (26 Dec).** The 0.814 line is the best *protocol* number, built by the
bench script. The 0.840 line is what the engine itself produces end to end: the sessions are
ingested per session into the journal (assistant turns included, ≈70 dated occurrences per
question), read back with `anima contexte --large` (BM25 over turns, observations, ~20 sessions,
80 000-character budget, `[jN]` day numbers, the question's own date as reference) and answered
by the two-pass reader. Cost for the 500 questions: $2.28 reading + $1.98 ingestion.
By type: assistant 98.2 %, user 97.1 %, knowledge-update 96.2 %, temporal 83.5 %, multi-session
69.2 %, preference 63.3 %. This is a single run with a single judge (the reader model).

What the measurements showed, and what they destroyed:

- **Coverage × reading law.** When the right sessions are in the top-5, answers are right
  86.5 % of the time; when they are not, 35.9 %. The bottleneck is *reading*, not retrieval
  (recall@3 = 0.944, recall@5 = 0.960).
- **Stage 0 (free, no LLM) then stage 1 (120 paired questions, +4 pts threshold, McNemar).**
  Of four stage-1 hypotheses, none was confirmed: ±2 context windows **−9.2**, lexical
  constellation **+1.7** (n.s.), session drawers **−2.5**, 4-gram retrieval **0.0** (the
  +3.0 coverage gain did not convert into accuracy).
- **What did work:** verbatim anchors (+24 pts), a one-line temporal instruction (+4.4),
  a two-stage selector (BM25 + dense max, weight 0.5), and the **evidence table**: making the
  reader write one dated row per mention before answering (+6.9 / +6.1 pts on two 120-question
  samples, confirmed). Everything stacked on top of it (routing, wider selection, verification,
  a second pass, an ingestion ledger) measured neutral or negative — 20+ hypotheses, one win.
- **Where the two-pass run stands (407/500):** single-session 98–99 %, knowledge-update 88.5 %,
  temporal 77.4 %, preference 70.0 %, multi-session 67.7 %. Published systems read with frontier
  models (Zep 90.2 % / gpt-5.4, Mastra 94.87 % / gpt-5-mini, ContextStream 96.8 % / Opus 5.5);
  the full-context baseline is 60.2 % (GPT-4o).

**Third-party judge (25 Dec).** The 81.4 % is self-judged — reader and judge are the same model.
Re-scored with the same official prompt by two independent judges, the same 500 answers give
**78.2 % (Claude Sonnet 5.6)** and **77.4 % (Gemini 4 Neon)**; strict three-judge consensus
**75.0 %**. Without the evidence table, the same reader scores 79.8 % (reader-judge) / 72.8 %
(Claude): the table is worth +1.6 to +3.0 pts on 500 questions. Within DeepSeek, the 4.1-flash snapshots agree (81–82 %) but older v4-flash-0731, v4-pro and
v3.2 land at 75–76 % with Claude and Gemini — the 81.4 % is a 4.1-flash judge leniency, not a
DeepSeek advantage. Details: [`docs/JUGE_TIERS.md`](docs/JUGE_TIERS.md).

The whole log — including the failures — is in [`docs/RESEARCH.md`](docs/RESEARCH.md): every hypothesis, its number, its verdict.

---

## Repository layout

```
crates/anima-core/   core: facts, journal, sujets (vault), wake, mini, search, capture,
                     chaleur (heat/tiers/deadlines), session notes, parité (plugin logic)
crates/anima-cli/    the `anima` command line (also the JSON façade the plugin calls)
crates/anima-bench/  reproducible stage-0 bench: LongMemEval_S BM25 in Rust (no LLM, no key)
apps/studio/         Tauri 2 desktop app (read-only + manual writes: fact, proof, reject, sleep;
                     the Contexte tab reads the engine's dated context for a question)
python/              shim (mem API → anima CLI) — being retired
docs/                VISION, RESEARCH, PARITE_PLUGIN, PLAN_V1 (all English)
scripts/             install.sh — one-command installer from the latest release;
                     dogfood.sh — a full session against a throw-away home;
                     mcp_smoke.py — a plain MCP client (initialize, tools/list, tools/call);
                     verif_post_update.py — 14 post-upgrade checks (plugin, binary,
                     journal, wake and hooks through hermes_sdk.testing.TestHost, logs);
                     github_traffic.py — weekly GitHub visibility counters (views, clones,
                     stars, forks, watchers) kept in a local JSONL history
docs/assets/         banner.svg, social-preview.png (repository visuals)
```

## Quick start

```bash
cargo build --release
target/release/anima --help                       # CLI
target/release/anima wake --vault <path-to-vault>  # print a wake packet
target/release/anima index rebuild                 # rebuild the FTS index from the journal
target/release/anima why F-XXXX    # why ANIMA believes a fact (quote, date, source, chain)
target/release/anima import faits.json --source s:import  # import facts (export format, idempotent)
target/release/anima-bench lme <longmemeval_s_cleaned.json>            # BM25, 500 q
target/release/anima-bench lme <longmemeval_s_cleaned.json> --ngram    # + 4-grams
```

The bench is deterministic and needs neither key nor model: it prints the stage-0 numbers
quoted above (`0.758/0.920/0.956/0.970/0.976` words; `0.832/0.932/0.962/0.972/0.986`
with 4-grams) in a few seconds.


## Use it from Claude Code / Cursor / Claude Desktop (MCP)

`anima mcp` is a Model Context Protocol server over stdio (JSON-RPC 2.0). No port, no network, no key. Read-only by default.

| tool | what it returns |
|---|---|
| `anima_wake` | the wake packet: the living memory by topic (goal, next step, facts, deadlines) |
| `anima_dossier` | the proof dossier of living facts, with the old → new chain and contests |
| `anima_search` | BM25 search over the facts |
| `anima_why` | why ANIMA believes something: quote, date, source, proof level, supersession chain, journal events. Takes a ref (`F-…`) or a question |
| `anima_contexte` | the dated reading context for a question: relevant facts and occurrences, oldest → newest, day ages and ordinals, `TOTAL: N`, then the two-pass protocol. `large: true` adds the sessions (wide context) |
| `anima_ingestion` | the extraction recipe the agent follows to fill the registry (per session, assistant included) |
| `anima_fact` | **write** — only with `--allow-write`: add a fact to the journal |
| `anima_occurrence` | **write** — only with `--allow-write`: record a dated occurrence (date, topic, what, status, quote, source) |

Claude Code:

```bash
claude mcp add anima -- anima mcp --vault ~/path/to/vault
# writes (opt-in):
claude mcp add anima -- anima mcp --vault ~/path/to/vault --allow-write
```

Claude Desktop or Cursor (`claude_desktop_config.json`, `.cursor/mcp.json`):

```json
{"mcpServers": {"anima": {"command": "anima", "args": ["mcp", "--vault", "/path/to/vault"]}}}
```

Tell the agent: "call `anima_wake` at the start of a session, `anima_dossier` when a topic comes back, `anima_why` before repeating a fact." `anima why <REF|question>` also works by hand.

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/MrFelt0385/anima-studio/main/scripts/install.sh | sh
```

Downloads the latest release binary (`anima` + `anima-bench`) into `~/.local/bin`.


## Import an existing history

```bash
anima import chatgpt ~/Downloads/conversations.json     # ChatGPT web export (conversations.json)
anima import claude  ~/conversations.json               # Claude web export
anima import claude-code ~/.claude/projects/<project>   # Claude Code session transcripts (JSONL file or directory)
anima import faits.json --source s:import               # a facts file (the shape of `anima export --format json`)
```

What it does: keeps the **human** messages, dates each one with its own timestamp, extracts durable
assertions (deterministic capture — precision first, no LLM: questions, requests and secrets are
dropped), files them under a topic made from the conversation title (slug; override with `--sujet S`),
and submits each one to the arbiter with `source = s:<format>:<conversation id>` — so duplicates are
ignored and nothing appears without provenance. Tool results, sidechains and assistant turns are skipped.
The run prints: conversations, human messages, assertions, created / already present / refused.

## Export & verify

```bash
anima export --format journal --out journal-2026-12-25.json
anima verify journal-2026-12-25.json
# verify ok — 42 événement(s), chaîne valide
```

The export bundle carries the whole hash-chained journal with its head (`format`,
`exported_at`, `count`, `head`, `events`). `verify` needs no home, no app, no network — only
the file: it checks continuous seq, `prev` = previous hash, recomputed hash, unique refs.
Change one character in a payload and it fails.

## Proof contract — never-negotiable facts

```bash
anima fait contrat F-XXXXXXXX        # pin a fact
anima fait contrat F-XXXXXXXX --off  # release it
```

A pinned fact is always served in the wake, in full text, under a `## CONTRAT — NON
NÉGOCIABLE` heading placed at the top — whatever the budget and however many topics
compete. The pin is an event (`fait_contrat`) like everything else: dated, hash-chained,
reversible.

## Occurrence registry — the dated list of what happened

```bash
anima registre add 2026-03-05 plantes "bought a snake plant" --citation "I got a snake plant" --source s:conv1
anima registre --sujet plantes --du 2026-03-01 --au 2026-03-31 [--json]
```

One occurrence = date | topic | what | status (`fait` / `plan`) | verbatim quote | source.
Stored as journal events (`occurrence_cree`), the registry is rebuilt from them, sorted by
date; the core filters by topic and date range and counts. The reader copies the count
instead of recounting from memory.

## Sessions, the wide context and ingestion

```bash
anima session import sessions.jsonl     # one session per line: {id, date, titre, tours:[{role, texte}]}
anima session                           # the dated sessions held in the journal
anima ingestion                         # the extraction recipe an agent follows (per session, 6–30 lines)
anima registre import occ.jsonl         # batch of occurrences produced by that pass
anima contexte "<question>"             # dated context: facts + occurrences
anima contexte "<question>" --large [--today 2023-05-20] [--sessions 20] [--k 80]
```

`--large` builds the reading context from the sessions themselves: segments BM25-ranked over
the turns, the observations block (facts + occurrences), time landmarks, the two most recent
sessions, everything dated with `[jN]` day numbers, within a ~80 000-character budget, then
the two-pass protocol. `--today` sets the reference day (default: today).

## Memory health

```bash
anima sante --vault ~/path/to/vault [--jours 30] [--json]
```

One read-only report: facts by status, journal chain, orphan facts (a topic the vault does
not know), contested facts, overdue deadlines, topics idle for N days, topics with no fact.

## Forget — the right to be forgotten

```bash
anima oublie F-XXXXXXXX          # dry run: what would disappear (exit 2, nothing written)
anima oublie F-XXXXXXXX --oui    # erase the fact, its events and everything pointing to it
anima oublie --sujet bf3 --oui   # everything that belongs to a topic
anima oublie --tout --oui        # the whole journal
```

The purge is explicit and irreversible: the erased lines are removed from `journal.jsonl`,
the remaining events are re-numbered and re-hashed (seq 1..n) so `anima journal verify`
passes again on a chain that no longer contains the erased trace, and a final `efface`
event records the target, the date and the number of events removed. The disposable
search index is rebuilt; the projection notes (if you wrote any) are yours to remove.
This is the only operation that rewrites the journal — and it asks for `--oui`.

## Two-headed truth — the vault watch

A topic note in your Obsidian vault is the *human* truth (goal, intent, next step, deadline,
status). The journal is the *agent* truth (facts, with proof). When you edit a note by hand,
ANIMA sees it on the next watch:

```bash
anima veille --vault ~/path/to/vault
```

- first run: records a baseline (`~/.anima/vault_state.json`) and writes nothing;
- later runs: every changed frontmatter field becomes a `sujet_maj` event (topic, field,
  before → after, dated, hash-chained), a new note a `sujet_cree`, a removed note an `archivage`.

Conflict rule: **the note wins on its fields** — the fact is never rewritten by the note and
stays with its proof. Nobody overwrites anybody.

## Dogfood

`sh scripts/dogfood.sh` plays a complete session against a throw-away home (removed at exit):
write a fact, supersede it, rebuild the index, search, `why`, `dossier`, `wake`, `export`,
then the MCP server through `scripts/mcp_smoke.py` (9/9 checks). Real output: `docs/DOGFOOD.md`.

## What is in the repo right now

- The **engine**, the **CLI**, the **Tauri app** and the **Rust bench** — all tests green
  (`cargo test`).
- The **Hermes plugin** shell on the Hermes Plugin SDK and its post-upgrade checks
  (`scripts/`, 14/14) — installed on all 9 Hermes profiles.
- The **research record** (what was tested, what failed, exact numbers) in `docs/`.
- No personal data: the vault and journal used in development are private and excluded.

## Contributing

Contributions are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md). `main` is the
stable branch; one topic per short-lived branch (`feat/…`, `fix/…`, `docs/…`),
merged then deleted. `sh scripts/branche.sh <type/subject>` prepares one from an
up-to-date `main`. Without write access: fork, branch, Pull Request.

## Contributors

ANIMA Studio is a volunteer project. These are the people who made it better:

- **[Lz020316](https://github.com/Lz020316)** — keep the Chronologie readable in narrow windows
  ([PR #2](https://github.com/MrFelt0385/anima-studio/pull/2)) and report the global arrow-key
  shortcut that fired while typing in a field.

## License

MIT — see [LICENSE](LICENSE). If you use this work, please cite the author's ORCID above.
