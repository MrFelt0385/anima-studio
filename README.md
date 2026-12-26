# ANIMA Studio

![ANIMA Studio — a living, verbatim-first memory for AI assistants](docs/assets/banner.svg)

**A living memory for an AI assistant — local, single-user, free.**
The journal is the truth; every index is disposable.

> Your assistant forgets you between sessions. This one doesn't: a topic comes back, and
> its goal, its next step and the sentence that proved it are already there.

ANIMA Studio is a small Rust memory engine (core library, `anima` CLI, Tauri desktop app)
that lets an AI agent pick a long-running project back up without being told its goal or
its state again. Memory is organised by **topic**, like a vault; every fact is a dated,
hash-chained event in a journal.

- **License:** MIT · **Author:** François Bernabe — ORCID [0009-0000-1482-3137](https://orcid.org/0009-0000-1482-3137)
- **Status:** v0.1.0-alpha.6 — single-user; macOS (Apple Silicon + Intel), Linux and Windows builds
- **Language:** English (README, docs, code comments, commit history)

## Quick start

```bash
curl -fsSL https://raw.githubusercontent.com/MrFelt0385/anima-studio/main/scripts/install.sh | sh
anima wake --vault ~/path/to/vault      # the wake packet: the living memory by topic
anima sante --vault ~/path/to/vault     # memory health: chain, stale facts, contests
anima docteur --vault ~/path/to/vault  # diagnosis and prescriptions
```

From source: `cargo build --release`, then `target/release/anima --help`.
Use it from Claude Code, Cursor or Claude Desktop through the MCP server: `anima mcp`.

## Five principles

1. **A journal is the only truth** — hash-chained events; nothing is edited, corrections are new events.
2. **Facts are born with a proof status, not a summary** — origin, status, validity date, arbiter verdict.
3. **Memory is organised by topic, like a vault** — plain Markdown notes; the core only reads and writes them.
4. **What is remembered is the verbatim** — full anchor lines, not paraphrases.
5. **Zero LLM in the core** — deterministic Rust; no API key needed.

## The benchmark, honestly

LongMemEval_S, 500 questions, full haystack (reader: DeepSeek v4.1 flash).

| Pipeline | Accuracy |
|---|---|
| Simple pipeline | 0.472 |
| Selector + temporal prompt | 0.772 |
| Two-pass reading (evidence table) | 0.814 |
| **Through the engine's own context** | **0.840** (420/500) |
| Oracle context | 0.858 |

Every hypothesis — including the 20 that failed — and the judge tiers are on the
[Benchmark and research](https://github.com/MrFelt0385/anima-studio/wiki/Benchmark-and-research)
wiki page and in [`docs/RESEARCH.md`](docs/RESEARCH.md).

## Documentation

The **wiki** holds the detailed manual:

- [How it works](https://github.com/MrFelt0385/anima-studio/wiki/How-it-works) — wake packet, mini packet, search, capture, journal
- [CLI reference](https://github.com/MrFelt0385/anima-studio/wiki/CLI-reference) — install, import, export & verify, proof contract, occurrence registry, sessions, forget, vault watch
- [MCP server](https://github.com/MrFelt0385/anima-studio/wiki/MCP-server) — Claude Code, Cursor, Claude Desktop
- [Memory health and doctor](https://github.com/MrFelt0385/anima-studio/wiki/Memory-health-and-doctor) — `anima sante`, `anima docteur`, the LLM tier
- [Benchmark and research](https://github.com/MrFelt0385/anima-studio/wiki/Benchmark-and-research)
- [Dogfood and checks](https://github.com/MrFelt0385/anima-studio/wiki/Dogfood-and-checks)

In the repository: [`docs/VISION.md`](docs/VISION.md), [`docs/RESEARCH.md`](docs/RESEARCH.md),
[`docs/DOGFOOD.md`](docs/DOGFOOD.md), [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Repository layout

```
crates/anima-core/   core: facts, journal, sujets (vault), wake, mini, search, capture,
                     chaleur, session notes, sante, docteur
crates/anima-cli/    the `anima` command line (also the JSON façade the plugin calls)
crates/anima-bench/  reproducible stage-0 bench: LongMemEval_S BM25 (no LLM, no key)
apps/studio/         Tauri 2 desktop app
docs/                VISION, RESEARCH, SANTE_MEMOIRE, PLAN_V1, assets
scripts/             install.sh, dogfood.sh, mcp_smoke.py, verif_post_update.py
bench/scripts/       bench runners (docteur_llm.py, stale_docteur.py, comptage_*.py)
```

## Contributing

Contributions are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md). `main` is the stable
branch; one topic per short-lived branch (`feat/…`, `fix/…`, `docs/…`), merged then
deleted.

## Contributors

- **[Lz020316](https://github.com/Lz020316)** — keep the Chronologie readable in narrow
  windows ([PR #2](https://github.com/MrFelt0385/anima-studio/pull/2)) and report the
  global arrow-key shortcut that fired while typing in a field.

## License

MIT — see [LICENSE](LICENSE). If you use this work, please cite the author's ORCID above.
