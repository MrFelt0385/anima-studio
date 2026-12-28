<div align="center">

<img src="docs/assets/banner.svg" alt="ANIMA Studio — a living, verbatim-first memory for AI assistants" width="760">

# ANIMA Studio

**Give your AI assistant a memory that lasts longer than a chat window.**

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Rust](https://img.shields.io/badge/Rust-stable-000?logo=rust&logoColor=white)
![Status](https://img.shields.io/badge/status-v0.1.0--alpha.8-orange)

</div>

> Close the chat. Come back tomorrow. Ask *« where were we? »* — and the goal, the next
> step, the deadline and the exact sentence that proved it are already back on the table.
> That is the whole point of ANIMA Studio.

ANIMA Studio is a small, local, free **memory engine** for AI assistants: a Rust core, an
`anima` command line and a Tauri desktop app. Memory is organised by **topic** — plain
Markdown notes, like your own vault — and every fact is a dated, hash-chained event in a
journal you can audit line by line. **No account, no cloud, no API key, no LLM in the core.**

It borrows from human memory the way a neuron model borrows from the brain: inspired by it,
and far simpler than the real thing. What it keeps is what can be checked — a date, a proof,
a line in the chain.

## Why now

In Obsidian's own survey ([State of Obsidian 2026](https://obsidian.md/2026/), 3,785
respondents), **one in five Obsidian users already uses their vault as agent memory or an
LLM wiki**, and two in five use AI with their vault — most of them by pointing an
external tool (Claude Code, Codex, Cursor) straight at plain Markdown files. The files are
there; what is missing is the memory layer on top. That layer is ANIMA Studio.
See [Who it is for](https://github.com/MrFelt0385/anima-studio/wiki/Who-it-is-for).

## Why you would want it

- **Your assistant forgets; ANIMA remembers.** Every session starts with a *wake packet*:
  what is alive, by topic, with its age and its proof — not a summary of everything.
- **You stay the judge.** A fact is born with an origin, a status and a date. Nothing is
  ever edited: a correction is a new event, and the old one stays visible in the chain.
- **It is yours.** Local files, plain Markdown, a hash-chained journal (`anima verify`).
- **It is honest about its memory.** `anima sante` measures freshness, coherence and
  traceability and gives one number; `anima docteur` writes the prescription.
- **It plugs into your tools.** An MCP server out of the box — Claude Code, Cursor,
  Claude Desktop.
- **Several agents, one memory, with rules.** Each actor has its rights; a private space
  (`perso:<actor>`) stays private, promotion and retraction go through the human, and
  typed links (`depend_de`, `bloque`…) tie facts together — all events in the same journal.

## Five principles

1. **The journal is the only truth** — hash-chained events; nothing is edited, corrections are new events.
2. **Facts are born with a proof status, not a summary** — origin, status, validity date, arbiter verdict.
3. **Memory is organised by topic, like a vault** — plain Markdown notes; the core only reads and writes them.
4. **What is remembered is the verbatim** — full anchor lines, not paraphrases.
5. **Zero LLM in the core** — deterministic Rust; no API key needed.

## A taste of the wake packet

```text
— 198 tokens (budget 450), 1 fact referenced
Today: 2026-12-25 (the [J-N] values count days back from today …)
## THEME — ACTIVE TOPICS
- demo : D-0 · 1 fact · The cockpit runs on port 3002 [F-4QEF1PWT]
## LEVER — TIME MARKS
- demo : latest 2026-12-25 (D-0, d20812) · first 2026-12-25 "The cockpit runs …"
## FINE VOICE — LATEST FACTS
- [2026-12-25] (D-0, d20812) The cockpit runs on port 3002 [F-4QEF1PWT]
```

*(Taken from `sh scripts/dogfood.sh` — a throw-away session you can run yourself.
Translated from the French output: the CLI labels and your own vault stay in your language.)*

## Quick start

```bash
curl -fsSL https://raw.githubusercontent.com/MrFelt0385/anima-studio/main/scripts/install.sh | sh
anima wake --vault ~/path/to/vault      # the wake packet: the living memory by topic
anima sante --vault ~/path/to/vault     # memory health: indice, stale facts, contests
anima docteur --vault ~/path/to/vault   # diagnosis and prescriptions
```

From source: `cargo build --release`, then `target/release/anima --help`.
Through the MCP server: `anima mcp` (config for Claude Code, Cursor and Claude Desktop is on
the [wiki](https://github.com/MrFelt0385/anima-studio/wiki/MCP-server)).
To a standard benchmark: `anima gmes` is a [GMES v1.0](https://github.com/gmes-org/gmes)
adapter (JSONL on stdin/stdout, two causal stages) for tracks 1A, 1B and 2 — no model,
no network; see [`docs/GMES_ADAPTER.md`](docs/GMES_ADAPTER.md).

From code — two thin SDKs ([`sdk/`](sdk/)), the same calls in Python and TypeScript:

```python
from anima_studio import Anima
a = Anima(vault="~/vault/Hermes/Memory")
print(a.wake())
```

```js
const { Anima } = require("anima-studio");
const a = new Anima({ vault: "~/vault/Hermes/Memory" });
console.log(a.wake());
```

## The scoreboard (and we show the losses)

LongMemEval_S, 500 questions, full haystack (reader: DeepSeek v4.1 flash).

| Pipeline | Accuracy |
|---|---|
| Simple pipeline | 0.472 |
| Selector + temporal prompt | 0.772 |
| Two-pass reading (evidence table) | 0.814 |
| **Through the engine's own context** | **0.858** (429/500) — routed reader prompts |
| Same, standard prompts only (v82) | 0.850 (425/500) |
| Oracle context — the ceiling (current protocol) | **0.914** (457/500) |
| Same context read by a strong reader (Claude Sonnet 5.6) — projected | 0.920 |

The engine's context costs **19,200 tokens per question against 122,300 for the full
haystack** — **84 % fewer input tokens** at 0.858 (chars ÷ 4 on both sides,
`bench/scripts/cout_contexte.py`). Since 29 Dec the default cap is **40,000 chars
(≈ 9,600 tokens)**: same 100-question sample, 86/100 at 80k → 84/100 at 40k (ns) →
80/100 at 24k, so half the reading text for ~2 points (`docs/ENGRAM_TAKEAWAYS.md` §6 bis;
`ANIMA_MAX_CHARS` overrides).

The 0.858 is self-judged (reader = judge); the same answers re-scored by two independent
judges give **0.780 (Claude Sonnet 5.6)** and **0.818 (Gemini 4 Neon)**. Read by a strong
reader instead of the cheap one, the same engine context recovers 42 of the 75 failures
and keeps 59 of 60 successes — a projected 0.920, not a full run: the reader, not the
context, is the bottleneck. Every hypothesis — the ones that worked and the ones that did
not — is written down, with its number, in [`docs/RESEARCH.md`](docs/RESEARCH.md) and on
the [Research notes](https://github.com/MrFelt0385/anima-studio/wiki/Research-notes) wiki
page.

## Documentation — the wiki is the manual

- [How it works](https://github.com/MrFelt0385/anima-studio/wiki/How-it-works) — wake packet, mini packet, search, capture, journal
- [CLI reference](https://github.com/MrFelt0385/anima-studio/wiki/CLI-reference) — install, import, export & verify, proof contract, occurrence registry, sessions, forget, vault watch
- [Front wiring index](docs/FRONT_API.md) — generated by `scripts/gen_front_api.py`: Tauri commands, snapshot keys, event kinds, core API, CLI, MCP, SDK
- [MCP server](https://github.com/MrFelt0385/anima-studio/wiki/MCP-server) — Claude Code, Cursor, Claude Desktop
- [Memory health and doctor](https://github.com/MrFelt0385/anima-studio/wiki/Memory-health-and-doctor) — `anima sante`, `anima docteur`, the LLM tier
- [Benchmark and research](https://github.com/MrFelt0385/anima-studio/wiki/Benchmark-and-research) · [LME priorities](https://github.com/MrFelt0385/anima-studio/wiki/LME-priorities) · [Judge tiers](https://github.com/MrFelt0385/anima-studio/wiki/Judge-tiers)
- [Research notes](https://github.com/MrFelt0385/anima-studio/wiki/Research-notes) · [Memory health — research](https://github.com/MrFelt0385/anima-studio/wiki/Memory-health-research) · [Time algebra](https://github.com/MrFelt0385/anima-studio/wiki/Time-algebra)
- [Dogfood and checks](https://github.com/MrFelt0385/anima-studio/wiki/Dogfood-and-checks)
- [Relations and shared state](https://github.com/MrFelt0385/anima-studio/wiki/Relations-and-shared-state) — typed relations, supersession, shared state with permissions

## Repository map

```
crates/anima-core/   core: facts, journal, sujets (vault), wake, mini, search, capture,
                     chaleur, session notes, sante, docteur
crates/anima-cli/    the `anima` command line (also the JSON façade the plugin calls)
crates/anima-bench/  reproducible stage-0 bench: LongMemEval_S BM25 + `vault` harness (no LLM, no key)
apps/studio/         Tauri 2 desktop app (+ apps/studio/ui/GUIDE.md for the front)
scripts/             install.sh, dogfood.sh, mcp_smoke.py, verif_post_update.py
bench/               bench runners and per-question logs (bench/logs)
docs/                VISION, RESEARCH, SANTE_MEMOIRE, ALGEBRE_TEMPS, LME_PRIORITES,
                     PLAN_TESTS, AUDIT_GRILLE, RETENTION, CONTEXT_PACKS, EXPERIENTIAL_MEMORY,
                     SEMANTIC_AUTOLINKER, KNOWLEDGE_COMPILER, PREFERENCES, FORMAT_JOURNAL, SURVEY_AGENT_MEMORY,
                     MIRABASE_TAKEAWAYS, JUGE_TIERS, EVOLUTIONS, DOGFOOD, PLAN_V1, UX_REVIEW,
                     PARITE_PLUGIN, TEMPS_REFERENCES, RELATIONS_ETAT_PARTAGE, ARTICLE_X, assets
```

## Come and build it with us 🛠️

**Everyone is welcome.** You write Rust, you love front-end, you write docs, or you simply
have opinions about what memory should feel like — there is room for you here.

- **Front-end**: the Studio (Tauri 2) is where the most remains to do. The `front` branch
  holds the to-do list and [`apps/studio/ui/GUIDE.md`](apps/studio/ui/GUIDE.md) explains
  the ground — including how to preview the UI without compiling anything.
- **Core / Rust**: the open ideas are in [`docs/EVOLUTIONS.md`](docs/EVOLUTIONS.md) —
  pick one, open an issue, say hello first.
- **Bugs, ideas, typos**: an issue is always welcome.
- The work is tracked on the [Anima Studio project board](https://github.com/users/MrFelt0385/projects/1)
  (Todo / In Progress / Done, sorted by **Area**: Front, Core, Ingestion, Bench).

No question is too small. If you are not sure where to start, open an issue and say hi —
see [CONTRIBUTING.md](CONTRIBUTING.md) for the branch rules.

## Contributors

- **[Lz020316](https://github.com/Lz020316)** — keep the Chronologie readable in narrow
  windows ([PR #2](https://github.com/MrFelt0385/anima-studio/pull/2)) and report the
  global arrow-key shortcut that fired while typing in a field.

## License

MIT — see [LICENSE](LICENSE). If you use this work, please cite the author:
**François Bernabe — ORCID [0009-0000-1482-3137](https://orcid.org/0009-0000-1482-3137)**.
