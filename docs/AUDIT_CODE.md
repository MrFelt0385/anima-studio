# Senior code review — 27 December 2026

A second pass, after `docs/AUDIT.md` (the grid + displaced look). This one is a code read:
structure, logic, cleanliness, efficiency, API, tests, what would bite the next contributor.
Nothing was changed while reading; the fixes that landed the same evening are named in §5.

## 0. What was read, and how

Whole read: `crates/anima-core/src/*.rs` (34 modules, ~12 050 lines with tests),
`crates/anima-cli/src/main.rs` (3 817 lines), `crates/anima-bench/src/*.rs`,
`apps/studio/src-tauri/src/main.rs` (276 lines), `apps/studio/ui/index.html` (1 544),
`Cargo.toml`s, `.github/workflows/ci.yml`. Machines: 46 `.rs` files, 16 118 lines, 715
functions (longest: `sup_stop_extra`, 102 lines — the code is *flat*, no monster function),
254 `pub` items of which **98 carry no doc comment**, 0 `unsafe`, 0 `unwrap()` left in
production code, 68 `.expect(...)`, ~141 raw indexings `[0]`/`[i]`/`[..]` in the core,
6 external crates (`serde`, `serde_json`, `sha2`, `chrono`, `rusqlite` bundled, `regex`).

## 1. What is solid (say it, so nobody breaks it)

- **The journal is the only truth.** Every view — facts, subjects, entities, links,
  occurrences, sessions, preferences, health, calendar — is replayed from the log. One
  module per concern, each `from_events(&[Event])` pure. That is why adding a space to
  occurrences/sessions/preferences was a 200-line change, not a migration.
- **Deterministic, no network in the core.** 6 dependencies, no async, no TLS, no HTTP.
  The whole memory runs on a journal file plus one SQLite FTS index.
- **The dependency arrow is clean**: `anima-core` (library) ← `anima-cli`, `anima-bench`,
  `apps/studio/src-tauri`. The CLI never leaks into the core.
- **Errors never swallow the truth**: a malformed journal is now an explicit "journal
  illisible" everywhere (snapshot, context, ingestion, UI banner).
- **Tests are honest and fast**: 188 core tests, 11 CLI integration tests (MCP, verify,
  ingestion), 3 bench, 1 studio; whole suite < 1 s warm.

## 2. Organisation — the three things I would restructure

### 2.1 `crates/anima-cli/src/main.rs` is a monolith (P2)

3 817 lines, one file: the argument parser (`match args[0]` — 40 arms), 51 `*_cmd`
functions, the MCP server (JSON-RPC over stdio), the HTTP client (`dechunk`, `reqwest`-less),
the GMES adapter, the installers. `anima-core` is tidy; the CLI is where contributors will
get lost. Splitting it into `src/main.rs` (parse + dispatch), `src/cmd/*.rs` (one file per
family: fait, sujet, contexte, registre, session, sante, reve, mcp, gmes, import) is
mechanical and would take the file from 3 817 to ~300 lines. No behaviour change.

### 2.2 `lecture.rs` does too many jobs (P2)

2 172 lines: BM25 + tokenizer, date annotation `[jN]`, relative-date parsing, the "large"
context, the count questions, session selection, line building. The `reg`/`lecteur` view
threaded through it appeared as an `Option<(&Registre, &str)>` parameter in
`lignes_de_avec_vue` and a 9-argument `contexte_large_de` (two `#[allow(too_many_arguments)]`
marks now). Suggested cut: `lecture/bm25.rs` (scoring only), `lecture/lignes.rs` (line
building + the reader view), `lecture/contexte.rs` (assembly + protocol). A small
`Vue<'a>` struct (`reg: &'a Registre, lecteur: &'a str`) would replace the tuple parameter
and dissolve both allows.

### 2.3 34 modules in a flat `lib.rs` (P3)

`acteurs, arbitre, calendrier, capture, chaleur, conversations, docteur, entites, facts,
gmes, home, import, index, ingestion, janus, journal, lecture, liens, mini, oubli, parite,
preferences, projection, refs, registre, reve, sante, session, sessions, source, sujets,
temps, veille, wake`. No grouping. `pub mod` with no doc line either: a reader cannot tell
`sessions` from `session`, `source` from `sources`, `projection` from `capture`. Either
rename (`session_note`, `sources`, `projet`) or group under `mod noyau`, `mod texte`,
`mod temps`, `mod vue` with re-exports.

## 3. Logic and robustness — where I would spend the next hour

### 3.1 `Result<T, String>` everywhere (P2)

Every public function returns `Result<_, String>`: callers can only print. The CLI turns
French sentences into `eprintln!` and exit codes. A small `thiserror`-less enum in
`anima-core` (`Auth(…), Space(…), NotFound(String), Io(std::io::Error), Journal(String)`)
would let the CLI map to exit codes and the Studio to structured errors — and would make
tests assert on kinds instead of substrings (`err.contains("type d'événement inconnu")`).

### 3.2 ~141 raw indexings in the core (P2)

`v[0]`, `lines[i]`, `s[..pos]` can panic on unexpected input — a corrupted journal line,
an exotic date, a crafted question. None are `unsafe`, but a panic in a MCP call kills the
stdio loop. Cheap fix: a pass turning `x[i]` into `x.get(i)` where the index comes from
data (keep `[0]` where the slice is guaranteed non-empty by construction); a
`cargo fuzz`-style loop over `temps::resoudre` with random strings would catch the rest.

### 3.3 Duplication of the "lines" family (P3)

Six near-identical builders: `lignes`, `lignes_avec`, `lignes_pour`, `lignes_pour_avec`,
`lignes_de_avec`, `lignes_de_avec_vue`, plus `lignes_preferences` /
`lignes_preferences_pour` / `lignes_preferences_de`. The `_avec`/`_pour` matrix is 2×2
today and will be 3×3 tomorrow. One function taking a `Vue` (see §2.2) collapses the
family; the tests already pin the behaviour.

### 3.4 The arbiter's three variants (P3)

`arbitrer` / `arbitrer_avec_cache`, `contradiction` / `contradiction_avec_cache`,
`soumettre` / `soumettre_en_lot`, `create` / `create_sur`: four pairs introduced today to
kill the O(n²). They are correct and tested, but the cache is a parameter threaded by the
caller. Better: hide it in `Facts` (a `HashMap<String, HashSet<String>>` filled lazily) —
then `arbitrer` stays one function and the cache dies with the value.

### 3.5 `Facts::from_events` replays the whole journal on every call (P3)

Every command re-parses the whole log into `Fact`s. With 80 events this is 0.1 ms; with the
bench vault (1 000 events) it is still fine; with 50 000 it will not be. `Journal::verify`
and `index::search` do the same. A cache keyed by (path, mtime, size) — or an append-only
"fact fold" on disk — is the escape hatch when the log grows.

### 3.6 The SQLite index is manual and can go stale silently (P3)

`index rebuild` removes and recreates the file; `index search` errors if absent. Nothing
records *which journal head* the index was built from, so an old index answers with old
facts. Store the last `seq`/`hash` (one row) and warn when it differs from the journal's
head.

## 4. Efficiency — measured, not guessed

| step | before | after |
|---|---|---|
| `vault` rebuild, 491 facts (excl. disk read) | ~4.4 s | 0.59 s |
| `Journal::add` | re-read + re-parse the whole journal | reads the tail (64 KB) |
| `contradiction` | re-tokenised every fact per candidate | `CacheTokens` per fact |
| `vault` extract (522 notes, external HDD) | 7.28 s | 7.28 s (disk) |

The remaining hot spots, honestly: `parite.rs` compiles 9 `Regex` on every call (should be
`LazyLock`, as `temps.rs` already does); `index::rebuild` recreates the whole FTS table
from scratch (no incremental insert); `vault` extract reads every note from `/Volumes/…`
with no cache — that is the actual 7 s, not the engine.

## 5. Fixed the same evening (commits 80f56e0, 3267790)

clippy 0 warnings (`-D warnings` in CI), 0 production `unwrap()`, MSRV declared at 1.89
(`File::lock`), CI on 3 OS with fmt + clippy, `Journal::add` O(1) tail read, `Facts::create`
split into `garde_creation` + `create_sur` with an events buffer, `arbitre::soumettre_en_lot`
+ `CacheTokens`, bench summary now prints extract and rebuild separately.

## 6. What I would do next, in order

1. Split `anima-cli/src/main.rs` into `cmd/` modules (§2.1) — biggest readability win, zero
   behaviour risk.
2. `Vue<'a>` + one line builder + one arbiter (§3.3, §3.4) — removes 2 allows and 6
   near-duplicates.
3. A `CoreError` enum (§3.1) — unlocks structured errors for the Studio and exit codes.
4. `parite.rs` regexes in `LazyLock` (§4) and a doc line on every `pub mod` (§2.3).
5. Index stamp (§3.6) + `[i]` → `.get(i)` pass (§3.2).
6. Coverage measure (`cargo llvm-cov`) before touching more: 188 tests tell *that* things
   work, not *where* the holes are.
