# Knowledge Compiler (Google Cloud) — what it gave us (27 Dec 2026)

Source: post @Linwzot, 27 Dec 2026 — https://x.com/linwzot/status/2137058395786297627
Repo: https://github.com/GoogleCloudPlatform/knowledge-compiler — Apache-2.0, Python 3.10+,
1,004 stars, v1.4.6, created 4 Nov 2026, **61,550 lines of Python** (9,895 for the graph
viewer alone), 49 scripts, ~247 tests.
Spec: Open Knowledge Format (OKF) v0.3 — https://okf.md/spec/ —
https://github.com/open-knowledge-format/open-knowledge-format
Paper: WikiSkill — arXiv:2608.27454 (Tang et al., Google Research / Virginia Tech, Aug 2026)

**What it is.** A compiler that turns slide decks, PDFs, Office files, web pages and working
sessions into a local Markdown wiki in OKF v0.3: an immutable `raw/` layer, typed `wiki/`
notes (concept, entity, synthesis, pattern), a progressive-disclosure `index.md`
(~1,800 tokens against ~37,000 for the whole wiki), a newest-first `log.md`, a `purpose.md`,
typed epistemic edges (`x-kc-supersedes`, `-contradicts`, `-corroborates`, `-extends`,
`-complements`), a 3D WebGL graph, 10 portable skills (installable into Hermes) and an
opt-in MCP server with 5 read-only tools. Zero-dependency core (stdlib), pypdf optional.

## What we take

1. **Field-weighted BM25 + lifecycle demotion** (`vault_query.py`): title 3.0×, aliases 2.5×,
   tags 2.0×, headings 1.5×, body 1.0×, concept/pattern boost 1.2×, and **deprecated /
   archived / superseded notes demoted ×0.4**. Their 4-arm ablation credits this alone with
   Recall@1 61.3 % → 90.3 %, MRR 0.780 → 0.944, deprecation-trap win 60 % → 93.3 %.
   *Card opened: field-weighted search.*
2. **1-hop typed graph expansion with inverse promotion** (`--expand-hops 1`): a neighbour
   scores `seed × edge_weight × 1/(1+0.35·rank) ÷ log₂(2.5+degree)` with sharply unequal
   weights (SUPERSEDES 0.85, CONTRADICTS 0.48, CORROBORATES 0.42, EXTENDS 0.38,
   COMPLEMENTS 0.28, plain link 0.10). When the seed is deprecated and the edge is
   SUPERSEDES, they divide its lexical score by the 0.4 demotion so the active replacement
   outranks the trap: Recall@1 90.3 % → 96.8 %, deprecation win 93.3 % → 100 %.
   *Card opened: superseded facts — inverse promotion.*
3. **Verification freshness** (`okf.py`): a trust tier (`unverified` / `machine-confirmed` /
   `human-reviewed`) derived mechanically from `verified[].at >= generated.at`, a `stale_after`
   that fails closed (an unreadable date is stale), and invalidation — an edit bumps
   `generated.at` and the old verification no longer counts.
4. **Write-correctness laws** (`vault_correct.py`): a correction names one AUTHORITATIVE
   note (updated), living RESTATEMENTS are refactored into links, and HISTORICAL records
   (`raw/`, dated notes, `superseded`) are strictly preserved — SHA-256 compare-and-swap
   with atomic writes.
5. **Untrusted-content fencing**: every excerpt coming from `raw/` is wrapped in
   `<untrusted-snippet source="…">` before reaching the reader, plus a release gate that
   blocks sockets to prove offline operation. *Card opened: fence untrusted excerpts in the
   large reading context.*
6. **WikiSkill closed loop** (arXiv 2608.27454): failure traces captured by a hook → pattern
   pages in a wiki → the proposer reads patterns + past rejections and writes an atomic
   `SKILL.md` diff → gated on held-out tasks → **asymmetric rollback**: the skill rolls
   back, the wiki never does (negative knowledge is kept). A Hermes-native implementation
   exists (ashutoshsinghpr7/wikiskill, MIT, PyPI). *Card opened: WikiSkill for Hermes skills.*

## What we do not take

- Their benchmark: 36 queries on a 21-note clean-room vault, not a conversational bench.
  The 95.2 % token reduction is an index-vs-whole-wiki ratio, not a cost per question.
- The 3D graph, the Cloud Run MCP and the 10 skills — surface, not method.
- OKF as a source of truth: OKF is an output format (frontmatter + Markdown), ANIMA's source
  of truth is a dated, hash-chained journal of events. A note is a document; a fact is a claim.
- Their `purpose.md` teleology — we already carry a goal per topic.

## Does it replace Obsidian? Is a connector worth it?

Asked the same day. **No, it does not replace Obsidian**: Knowledge Compiler has no editor —
it is a compiler, a CLI, a linter and a WebGL viewer over a folder of Markdown. Obsidian
remains the human's reading and editing surface; KC writes Markdown that Obsidian can open
(it lists Obsidian as a consumer, and its "vault" is just a directory).

**Connector: not now.** The overlap with ANIMA Studio is large (local Markdown, typed
links, supersession, MCP), and two sources of truth would be a double index. The one real
gap it fills for us is document ingestion: ANIMA imports conversations and facts, not PDFs
or Office files — KC's `vault-extract` does exactly that. The cheapest coherent link, if it
is ever wanted: KC compiles documents into notes, ANIMA ingests those notes as sources
(raw would be the document's checksum). Nothing to build before the 4 ideas above are measured.
