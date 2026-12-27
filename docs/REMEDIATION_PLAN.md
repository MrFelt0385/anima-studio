# Remediation plan — post-audit code fixes

Written 27 Dec 2026, to be executed from **5 Jan 2027** (credits reload).
Sources: `docs/AUDIT.md` (grid + measurements) and `docs/AUDIT_CODE.md` (senior review, §2–§6).
State at writing: `main` @ `675276c`, working tree clean, CI **red** on the last two pushes
(see Phase 0); local: fmt clean, clippy 0 warnings (rustc 1.96.0), 188 core tests green.

**Cost.** Every step below is money-free: `cargo`, `git`, `python3`, no LLM call, no paid
service. The real cost is session tokens and review time — hence this plan is phased so each
session can stop on a green commit. Nothing is pushed without explicit go.

## Definition of done (every step)

- `cargo fmt --check` clean
- `cargo clippy -p anima-core -p anima-cli -p anima-bench --all-targets -- -D warnings` clean
- `cargo test --workspace` green
- vault bench recall unchanged: @1 0.701 · @3 0.887 · @6 0.907 (522 notes, 97 questions)
  unless the step explicitly touches scoring
- one commit per step (Conventional Commits), docs updated same day, CI 3 OS green

## Phase 0 — Unblock `main` (do first, ~30 min)

CI ran on rust **1.101.0** and caught 3 clippy lints that local rustc 1.96.0 does not know
(with `-D warnings` they are errors, on ubuntu too):

- `crates/anima-core/src/temps.rs` ~205 (`en_jour_rel` branch) and ~378
  (`day_before_after`): `clippy::question_mark` — rewrite `} else if let Some(c) = … { … }
  else { return None }` as `} else { let c = …captures(q)?; … }`
- `crates/anima-core/src/refs.rs:54`: `clippy::byte_char_slices` —
  `[b'I', b'L', b'O', b'U']` → `*b"ILOU"`

- [ ] P0.1 fix the 3 lints
- [ ] P0.2 toolchain policy: pin a version (add `rust-toolchain.toml`, CI reads it) and bump
      deliberately, **or** track stable and run `rustup update stable` before every push.
      Recommended: pin — the drift is exactly what broke this run.
- [ ] P0.3 push, all three OS green

## Phase 1 — Non-behavioural cleanups (low risk, one commit each)

- [ ] P1.1 `parite.rs`: 9 `Regex` compiled per call → `LazyLock` statics, as `temps.rs` does.
- [ ] P1.2 `lib.rs`: one doc line on each of the 34 `pub mod` (what it is, in one sentence);
      say which are near-twins (`sessions`/`session`, `source`/`…`).
- [ ] P1.3 doc comments on the 98 undocumented `pub` items, batch per module, no signature
      change. Optional gate at the end: `#![warn(missing_docs)]` on `pub mod` only.
- [ ] P1.4 Index stamp: `index::rebuild` stores one row (last journal `seq` or hash);
      `index search` compares with the journal head and **warns** on stderr on mismatch;
      Studio snapshot exposes the flag; tests for equal / stale / absent.
- [ ] P1.5 `docs/AUDIT_GRILLE.md` carries superseded numbers (42 files, 15 287 lines,
      557 `unwrap`, 40 warnings, 170 tests): add a "historical — see AUDIT.md" banner.
      Refresh the counters in `AUDIT_CODE.md` §0 after the phase.

## Phase 2 — Core view structure (medium, behaviour-preserving)

- [ ] P2.1 `Vue<'a>` (`reg: &'a Registre`, `lecteur: &'a str`) replacing the
      `Option<(&Registre, &str)>` parameter of `lignes_de_avec_vue` and the 9-argument
      `contexte_large_de`; removes the two `#[allow(too_many_arguments)]`.
- [ ] P2.2 one line builder: `lignes` / `lignes_avec` / `lignes_pour` / `lignes_pour_avec`
      / `lignes_de_avec` / `lignes_de_avec_vue` → one `lignes(vue, …)`; same for the three
      `lignes_preferences*`. Update callers in the same commit; no deprecated wrappers.
- [ ] P2.3 the four arbiter pairs (`arbitrer`/`arbitrer_avec_cache`, `contradiction`/…,
      `soumettre`/`soumettre_en_lot`, `create`/`create_sur`) → one `arbitrer`, one
      `contradiction`, one `create`; the token cache lives in `Facts` (lazy
      `HashMap<String, HashSet<String>>`); the batch path keeps the events buffer.
      Bench rebuild must stay ≈ 0.59 s for 491 facts.
- [ ] P2.4 only after P2.1–P2.2: split `lecture.rs` (2 172 l.) into
      `lecture/{bm25,lignes,contexte}.rs` — pure move (`git mv` + `mod`), zero logic edit.

## Phase 3 — CLI split (mechanical, large diff, zero behaviour risk)

- [ ] P3.1 target layout: `main.rs` = parse + dispatch + shared context only;
      `cmd/<family>.rs` for fait, sujet, contexte, registre, session, sante, reve, index,
      journal, import, gmes, veille, acteurs; MCP server (JSON-RPC stdio) in its own
      `mcp.rs`; shared helpers (`lecteur`, `etat_lecteur`, `pour_lecteur`, JSON out) in
      `cmd/mod.rs`.
- [ ] P3.2 move by groups, one commit per group: helpers → fait/contexte → registre/
      sessions/préférences → santé/rêve/docteur/janus → index/journal/verify/import →
      mcp → gmes/veille → acteurs/espaces → final cleanup. `wc -l` recorded each time.
- [ ] P3.3 guard: 11 CLI integration tests + exit codes unchanged; stdout strings
      untouched; `python3 scripts/gen_front_api.py` still lists 43 CLI lines.
      Target: `main.rs` ≤ ~350 lines (from 3 817).

## Phase 4 — `CoreError` (biggest, touches every signature — dedicated session)

- [ ] P4.1 `anima-core/src/error.rs`: enum `CoreError` (Auth, Space, NotFound, Invalid,
      Io, Journal, Contradiction…), `Display` keeping today's French sentences word for
      word, `std::error::Error`, `From<io::Error>`, `From<serde_json::Error>`;
      `pub type Result<T> = std::result::Result<T, CoreError>`.
- [ ] P4.2 convert module by module, one commit each: journal → facts → arbitre →
      registre/acteurs → lecture → the rest (calendrier, temps, index, import, gmes…) →
      CLI mapping to exit codes → MCP error payloads → Studio (Tauri) structured errors.
- [ ] P4.3 tests assert on error kinds instead of substrings; one golden CLI test keeps
      the exact wording.
- [ ] P4.4 regenerate `docs/FRONT_API.md` / `docs/front-api.json`; check the Python/TS
      SDK `AnimaError` still parses the `message` field.

## Phase 5 — Robustness and measured performance (medium)

- [ ] P5.1 ~141 raw indexings in the core, file by file: `x[i]` → `x.get(i)` where the
      index comes from data; keep `[0]`/`[..n]` only where non-emptiness is guaranteed by
      construction (say so in a comment). Priority: the MCP stdio loop (a panic kills it).
- [ ] P5.2 deterministic fuzz-style loop over `temps::resoudre` with random/adversarial
      inputs (no external crate needed) + tests for corrupt journal lines.
- [ ] P5.3 `Facts::from_events` replay cache keyed (path, mtime, size) — **only if measured
      needed**: today 80 events = 0.1 ms, bench ~1 000 events fine. Measure on a 10× journal
      before writing any code.
- [ ] P5.4 incremental FTS insert in `index::rebuild` — only if a measurement shows the
      full rebuild is hot.

## Phase 6 — Decisions, measures, close-out

- [ ] P6.1 `chrono 0.4.46` unmaintained (`RUSTSEC-2026-0543`): decision needed — replace
      `chrono` (only date features `clock,std` are used) with `time` or hand-rolled civil
      date math, **or** accept and document in `.github/SECURITY.md`. No default.
- [ ] P6.2 coverage baseline **before** phases 3–4: `cargo install cargo-llvm-cov` (free)
      then `cargo llvm-cov --workspace --summary-only`; record in `AUDIT.md`; rerun at end.
- [ ] P6.3 final numbers in `AUDIT.md` / `AUDIT_CODE.md`, tick this checklist, close audit
      card #39 on the board.
- [ ] P6.4 last commit green on the three OS.

## Numbers to compare at the end

46 `.rs` / 16 118 lines · 0 `unsafe` · 0 production `unwrap()` · clippy 0 · 188 core tests
(205 workspace) · `main.rs` 3 817 lines / 51 `*_cmd` · 98 undocumented `pub` items · ~141 raw
indexings · 6 external crates · bench recall 0.701 / 0.887 / 0.907.

## Linked study (after the code plan) — cost benchmark

- [ ] See `docs/COST_BENCH.md`: protocol to measure tokens and dollars per correct answer
      for one identical LongMemEval-S task across Anima Studio, full context, naive RAG,
      Mem0, Zep and Letta (same generator, same judge). Free groundwork listed there;
      the runs wait for credits (or the local model).

## Out of scope (separate cards, not forgotten)

Ideas #51 / #18, decision #31, blocked #52, harness #15, dream layer #11 (parked).
