# Full audit — the grid and the displaced look

Plan written 27 Dec 2026, **executed after the afternoon bench** (the bench decides
several tuning choices; auditing a state about to move would be redone).

A quick static pass was taken before, for the record (12:25, `main` = `c4cc479`):

- 46 `.rs` files, **16 118 lines**;
- **0 `unsafe`**;
- **610 `unwrap()`** (~128 outside `#[cfg(test)]` blocks);
- **118 clippy warnings** (`--workspace --all-targets`);
- LICENSE present, CI green, 185 core tests + 11 CLI tests (mcp 8, verify 2, ingestion 1) + bench 3 + studio 1.

## 1. The audit grid

### 1.1 Security and access

- Rights: `acteurs::peut` — is every write path covered, and every **read** path
  (`search`, `contexte`, `contexte --large`, wake packet, `anima why`, MCP) filtered by
  the reader?
- Spaces: `perso:<acteur>` isolation — can a leak happen through the expansions
  (links, entities), the occurrence registry, the preferences extracted from another
  space's sessions, or `contexte --large`?
- Retraction: what the replay honours (`retracte`) — anything that ignores it (index,
  registry, preferences, dream)?
- Indirect prompt injection: the context embeds text from sessions; what a stored
  occurrence, preference or entity alias can do to the reader; the two-pass protocol's
  exposure; the ingestion runner writing model output into the registry.
- The journal itself: chain verification, tampering, import (empty home only),
  `anima oublie` (re-chained) — the guarantees checked in `verify`.
- `verify` coverage: does it re-hash, check seq contiguity, prev chain, unknown kinds?

### 1.2 Code quality

- The 40 clippy warnings, classified (real vs style).
- The 557 `unwrap()`: which on read paths / adversarial input, which in tests.
- Panics on malformed journal lines: where `read_all`/`from_events` can fail hard.
- CLI error handling: exit codes, messages, what happens on a missing home.
- Module sizes and boundaries (`lecture.rs` has grown a lot; `main.rs` is one file).
- Concurrency: the exclusive writer lock, the shared read lock, the SQLite index
  rebuild — can a reader see a half-rebuilt index?

### 1.3 Tests

- What the 185 tests cover (read guard, spaces, retraction, links, entities,
  preferences, dream, import, locks, dormants…) and what they do not (import merge,
  malformed inputs, MCP, CLI integration beyond the 12).
- A coverage measure if a tool is available (`cargo llvm-cov`), otherwise a manual map.
- Regressions: would a test catch each failure listed in `docs/RESEARCH.md` and
  `docs/LME_PRIORITES.md`?

### 1.4 Documentation vs code

- README numbers and quick start: exact and reproducible (`bench/scripts/cout_contexte.py`)?
- Wiki mirrors vs `docs/`: up to date?
- `anima --help` vs the commands actually dispatched.
- What the docs say is **not** done (RETENTION.md) — still true?
- Dates and counts in the docs (test counts, commit references).

### 1.5 Dependencies and build

- `cargo audit` (CVEs), `Cargo.lock` committed, MSRV stated?
- CI workflows: does CI run `fmt`, `clippy`, tests on the three OS, the release checks
  (sha256 now published)?
- Release: version scheme, tag naming.

### 1.6 Licence and community

- LICENSE (which one), CONTRIBUTING, issue templates, code of conduct.

### 1.7 Performance

- `contexte` latency on a large journal, index rebuild time, `search`, memory.

### 1.8 Privacy

- RETENTION.md claims against the code: nothing deleted by the engine, `oublie` path,
  spaces, no read log, no network call except the explicit ones.

## 2. The displaced look — three lenses (after the grid)

Rules: the reader gets the **repository alone**, without our docs, our notes or our
conclusions (no anchoring); run after the bench.

1. **The naive reader** — describe the system from the code: data model, invariants,
   read protocol; then say what is missing to understand and what is confusing. What he
   cannot guess but that we think is obvious is exactly the undocumented core.
2. **The hostile visitor** — « how do you break this? »: injection through the journal
   content, rights bypass by an actor or a space, poison in an occurrence or a
   preference, the hash chain, the import, the ingestion runner.
3. **The newcomer** — first step, first success: what the path looks like, where one
   gets stuck.

## 3. Order

1. bench (today, after the ingestion reaches 500/500)
2. grid (1.1 → 1.8)
3. displaced look (2.1 → 2.3)
4. report, then fixes decided — nothing corrected before the bench.
