# ANIMA Studio — v1 construction plan

**22 December 2026 — notebook v1.1.** This plan applies the decisions of gate 3 (§22) and the answers to the architecture questions (§23). It defines the construction order, the modules and the "done" criteria of each step.

## 1. Repository and tree

- Public repository: `github.com/MrFelt0385/anima-studio` (MIT license) — created locally in `~/Projects/anima-studio`.
- Rust workspace (cargo):

```
anima-studio/
  Cargo.toml                 # workspace
  crates/anima-core/         # library: journal, references, facts, wake, arbiter, lint,
                             #   counter, actors, index — zero LLM, zero network
  crates/anima-cli/          # `anima` binary (mem façade)
  crates/anima-bench/        # benches (LongMemEval oracle, private bench, Q14, Q15, actors)
  apps/studio/               # Tauri app: src-tauri/ (Rust) + interface (system view)
  docs/                      # notebook, schema, decisions (ADR)
  tests/                     # integration test suites
```

- User data: `~/.anima/` → `journal.jsonl` (canonical), `index.sqlite` (disposable), `acteurs.json`, `capture.log`. The Obsidian vault only carries the **readable projection** (`Hermes/Memory/…`).
- Token counter: `max(1, len(txt) // 4)` (same formula as `mem.est_tokens`, French).
- "Zero LLM in the core": no network call and no model in `anima-core`; the benches, for their part, call the reader (deepseek) as today.

## 2. Construction order and done criteria

### Step 0 — Skeleton
- Workspace, MIT license, README, `.gitignore`, green `cargo test`, `anima --version`.
- **Done**: the repository compiles and the tests pass.

### Step 1 — JSONL journal and references (the foundation)
- `Event { ref: E-…, seq, ts (ISO 8601 with timezone), kind, acteur, objet, source, sujet, payload, prev, hash }` — append-only, hash chain (`chain.py` as reference).
- Reference `TYPE-XXXXXXXX`: 8 Crockford base32 characters, drawn at random, uniqueness checked and registry (never reused); types `F` fact, `D` decision, `O` observation, `S` session, `N` entity, `R` source, `E` event, `A` actor.
- Timestamps `connu_le`, `valide_du`, `valide_jusqu_a`, `seq`.
- Provenance `source: {ref: S-…#m12, de: A-…, citation}` or `{ref: R-…, passage}`; SHA-256 fingerprint distinct from the reference (dedup).
- Commands: `anima journal add`, `anima journal verify`, `anima ref <REF>` (full card: type, text, date, validity, provenance, status, remplace/remplace_par, topic, related events).
- **Done**: `anima journal verify` green; `anima ref F-…` renders the card; existing references (hex `F-…`) accepted as they are.

### Step 2 — Temporal facts, proof and index
- Facts: `ref, texte, sujet, entites[], valide_du, valide_jusqu_a, connu_le, vu, source, remplace, remplace_par, statut (vive|supplante|dormant|ecarte), preuve (demontre|etabli|rapporte|conteste), contestation[], reserves[], type (fait|recit), origine, empreinte`.
- Operations: create, supersede, reject, put to sleep — never delete (tombstones). Dedup by fingerprint.
- Queries: `true at <date>`, `learned on <date>`; a superseded fact is never served as true.
- Derived SQLite index (FTS5), rebuildable: `anima index rebuild` ≤ 2 s for 12 topics / ~1,000 notes.
- Lint: uniqueness, full resolution, immutability, 0 anomaly.
- **Done**: the 21 tests of `test_faits.py` replayed in Rust; 0 superseded fact served as true; lint 0 anomaly.

### Step 3 — Wake LIGHT (THEME + LEVIER + VOIX)
- Composes the wake (≤ 450 t): each fact carries its reference (Q11 A); level, date, source and independent origins visible (Q14 A).
- Deterministic S/M/L judgement: real usage (0-2) + complexity-fragility (0-2) → L if ≥ 4, M if ≥ 2, else S; tiers S 450 / M 550 / L 700 t, 4-line frame, 30-day expiry.
- **Done**: wake ≤ 450 t; latency < 50 ms; replays the ablation: LIGHT ≈ FULL (86.5 % on LongMemEval oracle 500); ChronoLex S · Bf3 L · Généalogie M classes.

### Step 4 — Protected writing (L1, L2, L3)
- **L1 arbiter** before writing: separate check — existing target, coherent date, contradiction with a newer fact, support present; reasoned refusal, logged and counted.
- **L2 dead-reference lint**: deleted/superseded target flagged "dead reference", never served as valid.
- **L3 missed-writes counter**: candidates / written / unrouted with motives; unexplained gap = 0.
- **Done**: Q15 bench replayed — arbiter 8/8, dead references 12/12 (against 0/12 without), counter gap 0.

### Step 5 — Actors and attribution (P1–P5)
- `acteurs.json` (`A-1` François human all authorities, `A-2` Hermes anima-test, `A-3` ephemeral sub-agent outside the registry, `A-4` crons/veille, `A-5` other bots); fields `de`, `pour_le_compte_de`, `acteurs[]`; provenance `{ref, message, de, citation}`.
- Authority: only `A-1`'s targets and intentions are authoritative; the lint flags any target without an `A-1` author.
- Search and views by actor ("spoken by", "written by", "decided by").
- **Done**: actors bench replayed — A 12/12; 0 target without `A-1`; cost ≤ 3 t per mention, 0 in single-actor mode.

### Step 6 — `anima` CLI, `mem` façade, Hermes capture
- Sub-commands: `wake`, `pull`, `ref`, `search`, `fait`, `acteurs`, `lint`, `index`, `sessions`, `export`, `bench`; `mem` stays underneath.
- Wire the Hermes plugin `anima-memory` to the JSONL journal (adapter); capture and session note unchanged (R1: originals intact).
- **Done**: selftest 15/15, épreuve 64/64, gate 1 replayed (3 sessions, 10/10, 0 secret); `anima` covers what `mem` did.

### Step 7 — Markdown projection of the vault
- Topic notes, sessions, MOC regenerated from the journal; only generated sections are rewritten; originals intact (hash before/after).
- **Done**: identical hash after reading; the projection rebuilds the same notes; Obsidian reads them without the app.

### Step 8 — Tauri application
- First **3 visual directions** (concept → 3 directions → critique, veille of 22/12), then one chosen.
- Screens: wake, fact card (proof, contestation, reserves), timeline, actors, deadlines; read-only through the core API.
- Motion: five gestures (press, leaves, toasts, directional transitions, drag 1:1), a single "feel" (soft for ANIMA), three rules (leave at 70 %, never ease-in on a press, no motion without a cause).
- **Done**: the app reads the real journal; correct latency on the 65" screen; no blocking window.

### Step 9 — Publication
- README, VISION up front, MIT license, ORCID 0009-0000-1482-3137, tag v1.0, Zenodo DOI; public `anima-studio` repository; everything is published (methods and Jungian memory included).

## 3. Watch points

- Do not touch the production profile `prompt-engineer`: the switch happens after tests, on `anima-test`.
- Compatibility of existing references (hex `F-…` accepted).
- Never delete: tombstones, supersession, rejection, dormancy.
- Token counted with the French formula (`len/4`) and checked on every wake.
- Every step has its bench: we do not move forward without a number.
