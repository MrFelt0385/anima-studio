# anima-memory plugin parity — inventory (2026-12-22)

Generated from `__init__.py` + `memory_logic.py` of the plugin (profile anima-test).
Reminder: the plugin stays wired to `mem.py` until the "status" column no longer contains "to do".

## `mem` functions called by the plugin (22)

| function | Rust side | status |
|---|---|---|
| `mem._facts_mod` | Facts (Rust) | covered |
| `mem.age_days` | chaleur::age_days | covered |
| `mem.age_label` | chaleur::age_label | covered |
| `mem.cmd_absence` | sujets::absence | covered |
| `mem.cmd_brief` | anima brief | partial — no deadline agenda |
| `mem.cmd_decide` | anima fait new --type decision | covered |
| `mem.cmd_echeance` | sujets::echeance | covered |
| `mem.cmd_fait` | anima fait new (arbiter) | covered |
| `mem.cmd_find` | anima search | partial — no meta ranking |
| `mem.cmd_hot` | chaleur::chaleur_sujet + CLI hot | covered |
| `mem.cmd_next` | sujets::next | covered |
| `mem.cmd_resume` | anima resume <sujet> | covered (read) |
| `mem.cmd_source` | source::cmd_source (state.db, read-only) | covered |
| `mem.cmd_tiers` | chaleur::tier_of + CLI tiers | covered |
| `mem.cmd_touch` | sujets::touch | covered |
| `mem.cmd_verifier` | source::verifier | covered |
| `mem.cmd_wake` | anima wake / wake::build_sujets | covered |
| `mem.find_topic` | sujets::get | covered |
| `mem.load_all` | sujets::charger_sujets | covered (frontmatter read) |
| `mem.py` | — | n/a |
| `mem.record_recall` | — | to do (recall/dormancy) |
| `mem.topics` | sujets::charger_sujets | covered |

## `memory_logic` functions (44)

| function | Rust side | status |
|---|---|---|
| `_capitalise` | — | out of v1 scope |
| `_clause_pert` | — | out of v1 scope |
| `_content_words` | — | out of v1 scope |
| `_coupe_phrase` | — | out of v1 scope |
| `_journal_relevance` | — | out of v1 scope |
| `_ligne_condensee` | — | out of v1 scope |
| `_norm_sentence` | — | out of v1 scope |
| `_obs_cut` | — | out of v1 scope |
| `_topic_index` | — | out of v1 scope |
| `_topic_name_words` | — | out of v1 scope |
| `_voisins_liens` | — | out of v1 scope |
| `add` | — | out of v1 scope |
| `affinite` | — | out of v1 scope |
| `affinites` | — | to do |
| `build` | — | out of v1 scope |
| `constellation` | — | to do (inter-topic links) |
| `decision_lines` | — | to do |
| `ecarte` | — | out of v1 scope |
| `echeances_dues` | — | to do |
| `emotion_label` | — | to do |
| `etat_extrait` | — | to do |
| `extract_assertions` | capture::extract_assertions | covered |
| `get_last_topic` | session::get_last_topic | covered |
| `has_secret` | capture::a_secret | covered |
| `levier` | — | out of v1 scope |
| `liens_inter_sujets` | — | to do |
| `list_sessions` | sessions::charger_sessions | covered |
| `match_topics` | mini::match_topics | covered (IDF) |
| `match_topics_gated` | mini::match_topics_gated | covered (threshold) |
| `micro_rappel` | mini::micro_rappel | covered |
| `obs_format` | — | to do |
| `observation_session` | session::observation_session | covered |
| `observations_bloc` | session.rs (Observations block) | covered |
| `response_uses_topic` | — | to do |
| `route_capture` | capture::route_capture | covered |
| `session_note_block` | session.rs | covered |
| `sessions_dir` | sessions::charger_sessions | covered |
| `set_last_topic` | session::set_last_topic | covered |
| `supersede_target` | arbitre (contradiction_recente) | partial |
| `topic_mini_packet` | mini::mini_paquet | simplified (no salience/links) |
| `topics` | — | out of v1 scope |
| `total` | — | out of v1 scope |
| `voyant` | chaleur::voyant (no cible_etat/sous-cibles) | partial |
| `words` | capture::mots | covered |

## Next steps to switch over

1. Writes of topic notes (read-only today): `touch`, `next`, `echeance`, `absence` — edit the frontmatter without touching the human body.
2. Per-session state: `get_last_topic` / `set_last_topic`, per-turn mini packet (`topic_mini_packet`, `micro_rappel`).
3. Source `[]` (`R-` references) for `cmd_source` / `cmd_verifier`.
4. Tiers/heat: `cmd_hot`, `cmd_tiers`, `age_days`, `age_label`, `voyant`.
5. Only then: `anima` shim in place of `mem` (same API) + replay gate 1 (3 fresh sessions).

## Update 2026-12-23 — what really stays in Python

The Hermes plugin is loaded by the gateway as a Python module (`register(ctx)` → hooks):
it cannot be a Rust binary. What is viable is a **minimal Python shell + all the logic in
Rust**. Status verified in the code:

Already in Rust (called by the plugin or ready): `wake`, `brief`, `verifier`, `source`,
`echeances_dues` (chaleur.rs), `voyant`, `match_topics`, `match_topics_gated`, `micro_rappel`,
`mini_paquet` (mini.rs), `observation_session`, `set_last_topic`, `get_last_topic` (session.rs),
`extract_assertions`, `route_capture`, `a_secret` (capture.rs), `sujets`, `search`.

Still called from Python in `__init__.py` (memory_logic.py):
- `constellation` (2 calls) + `emotion_label` (heuristic, no model)
- `response_uses_topic` (1)
- `decision_lines` (1)
- `_coupe_phrase` (1)
- `topic_mini_packet` (fallback if `anima mini` fails; Rust `mini_paquet` is simplified)
- `supersede_target` (partial)

Cost measurement: one `anima` CLI call = 5.5 ms (`last`) to 14.8 ms (`rappel` with vault) →
speed is not the issue (the LLM call takes seconds). The gain of the full port is
**a single source of truth** (no more duplicated Python/Rust rule), not performance.

Proposed order: port these 6 functions to Rust (one CLI command each), wire the plugin to
them, delete `memory_logic.py`, then replay gate 1 (3 fresh sessions).

## 2026-12-23 — parity COMPLETE (commit aee2116)

`memory_logic.py` removed from the anima-test profile (renamed `.bak-2026-12-23`); everything
goes through the `anima` binary:

- `anima plugin decisions <text>` → JSON of explicit decisions;
- `anima plugin constellation <text> --vault V` → JSON (slug, coeur, charge, indice, coeur_coupe);
- `anima plugin usage <slug> <reply> --vault V` → `1`/`0` (topic usefulness);
- `anima plugin match <text> [--seuil] --vault V` → JSON (score, slug);
- `anima plugin echeances --horizon N --vault V` → JSON (slug, title, echeance, nxt, days);
- `anima plugin capture <text> --vault V` → JSON (slug, via, secret, assertions);
- `anima plugin supersede <slug> <text>` → JSON (mode, id);
- `anima plugin note-block <budget> <text>` → note reinjection block;
- `anima session note <etat.json> <Sessions> --json` → (path, texte, lignes, chars, wrote).

Tests: 76 `anima-core` tests (5 new in `parite.rs`). Real run of the plugin hooks (fake
ctx): wake, mini packet on mention, constellation by anchor, decision — all OK without
`memory_logic.py`. Remaining: replay gate 1 (3 fresh sessions).

## 2026-12-23 — gate 1 replay and Hermes Plugin SDK migration

**Gate 1 replayed on the Rust engine** (3 fresh sessions, sandboxed `ANIMA_HOME`):
10/10 assertions routed to the right topic (3 facts created, 7 duplicates recognised),
0 secret leaked, 0 noise fact (weather, film). Two stray facts from the replay landed in
the real `~/.anima` and were rejected with a motive (`anima fait ecarte`) — never deleted.
Journal after the incident: 53 events, 41 live facts, chain valid.

**Plugin moved to the Hermes Plugin SDK (`hermes_sdk`, Hermes 1.1)** — `register(ctx)` removed:

- `plugin = Plugin()`; `@plugin.setup` keeps `ctx.services`; settings are read through
  `services.settings.get(...)` (a small proxy keeps the `get_config` name);
- four typed subscriptions: `turn.before_start` (wake, returns `AddContext`),
  `turn.reply_ready` (capture/decisions), `session.compacted` (session note),
  `turn.end` (observations);
- tool `anima_mem` declared with `@plugin.tool(toolset="anima")` and a typed signature
  (`action, sujet, question, text, date, ref, budget`), description taken from the docstring.

Checks: `hermes plugins validate --require-sdk` OK, `hermes plugins doctor` OK (1 tool,
4 hooks), manifest regenerated, offline `TestHost` run 14/14 (wake, mini packet, tool).
Installed (0.9.0) and enabled on all 9 Hermes profiles.
