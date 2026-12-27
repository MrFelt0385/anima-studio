# Full audit — grid and displaced look (27 Dec 2026)

Card #39. Run on `main` at **127e2d7**, after the day's free work (#53, #15, #13, the wiring
index). Everything here was measured with the commands below, read in the code, or taken
from the repository alone — no model was called, nothing was changed during the audit.

## 0. What was run

| check | command | result |
|---|---|---|
| size | `find crates apps -name '*.rs'` / `wc -l` | 46 files, 16,118 lines (`anima-core` 12,050; CLI 3,110; studio 276 + 1,544 HTML/JS) |
| unsafe | `grep -rn unsafe --include='*.rs'` | **0** |
| unwrap | `.unwrap()` — total / outside `#[cfg(test)]` blocks | 610 / **128** (integration-test files count as prod in this split; `temps.rs` 40 of them) |
| clippy | `cargo clippy --workspace --all-targets` | **118 warnings** (core 92, cli 20, bench 4, studio 2); top: `field_reassign_with_default` 37, `manual_pattern_char_comparison` 14, `unnecessary_sort_by` 6, `derivable_impls` 6, `dead_code` 4 |
| fmt | `cargo fmt --check` | **not clean** (diff in `apps/studio/src-tauri/src/main.rs` and more) |
| tests | `cargo test --workspace` | **201 pass**: core lib 184, golden 2, cli tests 11 (mcp 8, verify 2, ingestion 1), bench 3, studio 1 |
| audit | `cargo audit` | **0 vulnerability**; 2 warnings allowed (e.g. `chrono` 0.4.46 unmaintained, RUSTSEC-2026-0543); 394 crates scanned |
| CI | `.github/workflows/ci.yml` | ubuntu-latest only; build cli+bench; `cargo test -p anima-core -p anima-cli -p anima-bench`; no fmt, no clippy, no `anima-studio`; release workflow builds 4 targets and publishes sha256 |
| deps | `Cargo.lock`, MSRV | lock committed; **no `rust-version` declared** |
| perf (debug binary, 80-event journal) | `time anima contexte "…"` / `wake` / `index search` / `anima-studio --dump` | 0.08 s / 0.01 s / 0.01 s / 0.06 s |
| perf (vault harness, release) | `anima-bench vault` 1,762 notes | rebuild **1,580 facts in 50.4 s** (arbiter re-reads the journal per write: quadratic) |
| licence / community | repo root, `.github/` | MIT (`LICENSE`), `CONTRIBUTING.md`, `SECURITY.md`, dependabot; **no** CODE_OF_CONDUCT, **no** ISSUE_TEMPLATE |

## 1. The grid

### 1.1 Security and access — the real findings

**P1 — the reader filter stops at the wake packet.**
`pour_lecteur()` (`crates/anima-cli/src/main.rs:1621`) is called **4 times, all for
`wake`** (l.641, 660, 1181, 1612). Every other read command takes `etat(h)` raw:
`why_texte` (l.1627), `dossier_cmd` (l.586), `sante_cmd` (l.2478), plus `fait list/show`,
`export`, `search` is fine (it passes `&lecteur()` to `index::search`).
Consequence: `ANIMA_ACTEUR=A-3 anima why F-…` (or `dossier`) prints a fact written in
`perso:A-2`. The substring fallback in `why_texte` (l.1640) scans `st.facts` directly too.

**P1 — entities and links are derived from every fact, not from the reader's view.**
`entites::from_events` (entites.rs:152) and `liens::from_events` (liens.rs:41) call
`Facts::from_events(evs)` without `.pour(...)`. They are used in the context expansion
(lecture.rs:423, 450, 465, 962), in `index::search` (index.rs:243) and in the Studio
snapshot (`liens`, `entites`). A private fact therefore can surface through a co-mention,
or through the Graphe view, without the fact itself being readable.

**P1 — a broken journal reads as an empty memory.**
`snapshot_value()` (studio main.rs:54), `contexte_large` (l.203) and `ingestion_a_faire`
(l.215) do `j.read_all().unwrap_or_default()`. A malformed line gives an empty event list
→ the app shows 0 fact, 0 topic, and only `journal_ok` (which only checks the chain over
what was read) hints at it. Same `unwrap_or_default()` pattern in a few CLI reads.

**P2 — verify does not reject unknown event kinds.**
`verifier_evenements` (journal.rs:184–204) checks seq, prev, hash, duplicate refs — but
never calls `is_known_kind`, even though `KINDS` and `is_known_kind` exist (l.19–30). A
forged or forward-compatible unknown kind verifies clean and is ignored by replay.

**P2 — retention / spaces on the side tables.**
The `espace` field lives on facts only. Occurrences (`registre`), preferences and
sessions have no space field, so a private-space session that produced occurrences or
preferences feeds the shared views. (`Facts::pour` covers facts only.)

**P3 — the Studio's write identity is hard-coded.** `creer_fait` sets `acteur = "A-1"`
(studio main.rs:127) — fine for a local single-user app, but it is not "the engine sets
the actor from the caller's identity": any future second caller inherits the human role.

Solid parts, checked: the write side is covered by `acteurs::peut` (create, ecarter,
dormir, ajouter_preuve, promouvoir, retracter, contester, liens, entites, registre);
`acteurs::espaces` restriction is enforced in `facts::create`; `Facts::pour` + index +
`lecture::lignes_pour` do filter by reader where they are used; retraction is honoured by
replay (test `le_lien_retracte`…); import-journal refuses a non-empty home and verifies the
chain first; `oublie` re-chains and writes `efface`.

### 1.2 Code quality

- Clippy is noisy mainly by style: 37 `field_reassign_with_default` (the `NewFact::default()`
  then assign pattern, used everywhere), 14 `manual_pattern_char_comparison`. 4 `dead_code`
  (e.g. `session_cmd`, `lignes_de` in lecture.rs).
- `temps.rs` holds 40 of the 128 prod `unwrap()` — date parsing; `parite.rs` 9.
- Module size: `lecture.rs` 1,677 lines, `facts.rs` 1,139, `temps.rs` 908, CLI `main.rs`
  3,110 — the CLI is one file for 43 sub-commands.
- Locking: `Journal::read_all` takes a shared lock, `add` an exclusive one (journal.rs:95,
  writer side) — a reader cannot see a half-written line. The SQLite index rebuild path
  was not stress-tested for a concurrent reader (no test covers it).
- CLI error handling: exit code 2 on usage, 1 on command error; a missing home returns an
  empty state in several commands rather than an error.

### 1.3 Tests

201 tests, all green. Strong points: rights (`les_droits_par_defaut`,
`un_acteur_sans_autorite_ne_cree_pas_de_fait`), spaces (`les_espaces_ne_fuient_pas`),
retraction, links, entities, preferences, dream, import, golden journal v1 (byte-level),
MCP (8), verify (2), ingestion (1).

Not covered, by reading the test names and files:
- `why_texte`, `dossier`, `sante` as commands (only the core functions are tested);
- the space leak findings above (no test asserts that `why` refuses a foreign private fact);
- malformed journal lines (a garbage line in `journal.jsonl` — no test);
- concurrent read during index rebuild;
- coverage % not measured (`cargo llvm-cov` not installed).

### 1.4 Documentation vs code

- The README's quick start and scoreboard numbers match the repo (no test count claimed).
- `docs/EVOLUTIONS.md` §6 still says « Memory health in the app — to build (front TODO) » and
  « Incremental ingestion (#6) » — both done since (Studio Santé #12, dedupe in the engine).
- `apps/studio/ui/GUIDE.md` line 4 says « this file lives on the `front` branch » — `front`
  has been fast-forwarded into `main` (2b0a0e2).
- `docs/AUDIT_GRILLE.md`'s frozen snapshot says 170 core tests / 40 clippy warnings / 15,287
  lines — now 184 core tests, 118 all-targets clippy warnings, 16,118 lines.
- `anima --help` vs dispatch: `gmes` and `acteurs espaces` are in the usage text; `bench`
  is not a CLI command (it is the separate `anima-bench` binary) — the usage says nothing
  about it, the README does.
- `docs/FRONT_API.md` + `docs/front-api.json` regenerate clean (`scripts/gen_front_api.py`).

### 1.5 Dependencies and build

- 394 crates in `Cargo.lock`, 0 RUSTSEC vulnerability, 2 unmaintained warnings (chrono
  pulled through tauri; `cargo audit` marks them allowed in the tree already).
- `tauri 2.13.1` stack in the desktop app; core/CLI/bench depend on serde/serde_json/sha2/
  chrono only (+ rusqlite for the index).
- CI is thin: one OS (ubuntu), no `fmt --check`, no `clippy`, doesn't build/test
  `anima-studio`. Release does 4 targets with sha256.
- No `rust-version` (MSRV) declared in the workspace manifest.

### 1.6 Licence and community

MIT (copyright François Bernabe, ORCID given). `CONTRIBUTING.md`, `SECURITY.md`,
`dependabot.yml` present. Missing: `CODE_OF_CONDUCT.md`, issue templates, PR template.
The README ends with « Come and build it with us ».

### 1.7 Performance

Debug-binary timings on the real 80-event journal are a few tens of ms (table §0). The one
slow path is the vault rebuild through the arbiter: ~50 s for 1,580 notes because
`arbitre::soumettre` replays `j.read_all()` on every write (O(n²) over the journal). The
harness took ~12 s for 522 notes. Not a user-path problem (the Studio reads a snapshot once),
but any bulk import will feel it.

### 1.8 Privacy

- Nothing in the engine deletes; `anima oublie` is the explicit path (re-chains and writes
  `efface`) — consistent with `docs/RETENTION.md`.
- No telemetry, no analytics, no network call in `anima-core`: the only socket is
  `TcpStream::connect` in the explicit `anima ingestion --executer` path (main.rs:2802).
- The journal holds free text (memory content) in clear; no encryption at rest — documented
  as out of scope.
- The Studio writes `prefs.json` and `snapshot.json` only under its home; the preview file
  `snapshot.json` is git-ignored.

## 2. The displaced look (repository alone)

### 2.1 The naive reader

From the code alone: the system is one append-only hash-chained JSONL journal (`Event`:
ref, seq, ts, kind, acteur, objet, source, sujet, payload, prev, hash) and a **replay**
(`Facts::from_events`) that derives fact status (Vive / Supplantee / Ecartee / Dormante),
proof level, contests and supersession chains. Topics live in the Obsidian vault
(frontmatter), not in the journal. The read protocol is: question → BM25 over facts +
occurrences → dated context → a two-pass table of evidence.

What is missing to understand: a one-page glossary (F- fact, E- event, R- retraction ref,
A- actor, `perso:` space, "preuve", "preuve etabli/demontre/rapporte/conteste", j-numbers
for days). What is confusing: the wake packet's THEME/LEVIER/VOIX labels appear without a
definition in code; `parite.rs` and `projection.rs` are large modules whose role is not
obvious from their names.

### 2.2 The hostile visitor — how do you break it?

- **Read rights**: the leak above (`why`/`dossier`/`sante` unfiltered; links/entities built
  over private facts) — a foreign actor or a private fact is visible through those paths.
- **Injection**: the context embeds free text from sessions/occurrences; imported session
  excerpts are fenced, but fact texts and occurrences are not. A poisoned occurrence or
  preference would be read as evidence by the reader (nothing marks a source as untrusted
  outside the large context).
- **Hash chain**: the chain detects edits only if you have an expected head (no signature,
  no key) — a full rewrite of the journal with recomputed hashes passes `verify`. The export
  (`anima export --format journal`) gives a head to pin.
- **Import**: refuses a non-empty home and verifies the chain — good; but the format is v1
  and no size cap is enforced.
- **Ingestion runner**: the model's output is written into the registry through the same
  `anima_occurrence` path; an hallucinated occurrence is indistinguishable from a real one
  except by its `source`.
- **Spaces**: `create` refuses a `perso:` space that is not the writer's own; spaces are not
  on occurrences/preferences.

### 2.3 The newcomer

Quick start: `curl` install → `anima wake` → a readable packet in one minute; `anima mcp
install --client claude-code` writes the config. Where one gets stuck: the Studio hard-codes
`ANIMA_VAULT=…/Hermes/Memory` (a macOS path) and expects a vault layout with `2-Chantiers`;
without it the Studio opens with 0 topics. `anima--help` is long (43 lines) with no grouping
by task. `anima-bench` is a separate binary the README mentions, the CLI doesn't.

## 3. Findings ranked — what to fix first

| # | priority | finding | where |
|---|---|---|---|
| 1 | P1 | Read filter only in `wake`: `why`, `dossier`, `sante`, `fait list/show`, `export` see every space | main.rs:1586–1660, 583, 2476 |
| 2 | P1 | `entites`/`liens` built over all facts, no reader view (context expansion + Graphe) | entites.rs:152, liens.rs:41, lecture.rs:423–962 |
| 3 | P1 | `read_all().unwrap_or_default()` → a malformed journal shows an empty memory | studio main.rs:54, 203, 215 |
| 4 | P2 | `verify` accepts unknown event kinds | journal.rs:184–204 |
| 5 | P2 | No `espace` on occurrences / preferences / sessions | registre.rs, preferences.rs |
| 6 | P2 | `cargo fmt --check` dirty; CI has no fmt/clippy/studio build/test; one OS only | ci.yml |
| 7 | P2 | 118 clippy warnings, 128 prod `unwrap()` (dates in temps.rs) | workspace |
| 8 | P3 | Stale docs: EVOLUTIONS §6 (Santé, #6), GUIDE `front` branch, AUDIT_GRILLE counts | docs/ |
| 9 | P3 | No MSRV (`rust-version`); no CODE_OF_CONDUCT, no ISSUE_TEMPLATE | Cargo.toml, .github |
| 10 | P3 | Vault rebuild is O(n²) through the arbiter (~50 s / 1,580 notes) | arbitre.rs:146, vault.rs |
| 11 | P3 | Free-text injection: occurrences/facts are not fenced in the context | lecture.rs |

Nothing was corrected here: the audit closes, then the fixes are decided one by one (each
its own card). The P1 list is the candidate queue for the next free session.
