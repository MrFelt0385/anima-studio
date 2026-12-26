# Memory health — what the field says and what it means for ANIMA

Research note, 26 Dec 2026. Sources are arXiv papers, vendor docs and security standards
found for the question "what is memory health for an LLM agent".

## 1. The term itself

There is no canonical academic definition of "memory health": the phrase belongs to
product writing (Mem0, Atlan, memory layers) rather than to papers. What the papers do
name are the **diseases**, and they converge on a small set. Memory health is best read
as the state of upkeep of a memory — the opposite list of what breaks.

## 2. The diseases the literature names

- **Staleness / implicit conflict** — STALE (arXiv 2605.06527): a later observation
  invalidates an earlier memory *without explicit negation*; needs contextual inference.
  Three probes: state resolution, premise resistance, implicit policy adaptation. Even
  the best model scores 55.2 %. CUPMem (same paper) proposes write-time state
  consolidation and propagation-aware search.
- **Staleness as a time problem** — Mem0 (Sep 2026): "staleness isn't a data quality
  issue or a bug you can catch in a test. It's a time problem." The obvious version (a
  fact directly contradicted) is considered solved; the sneaky version (never
  confirmed, quietly stopped being true) is not. Remedies named: expiring memories on
  purpose, deleting them cleanly.
- **Memory hygiene across sessions** — DreamBench-SWE (arXiv 2608.20664): later tasks
  depend on non-inferable evidence from earlier sessions, scored by hidden oracles;
  no memory 21/180, verbatim event memory 82/180, one pinned hosted Mem0 configuration
  97/180.
- **Selective forgetting** — Bemula (arXiv 2610.18052): 135 forget requests, 6 types,
  1,742 test questions; **no evaluated system passes more than 1.5 % of forget requests
  end to end**, most pass none — the requested information stays extractable.
- **Poisoning** — OWASP ASI06:2026 "Memory & Context Poisoning"; the 2026 survey of
  3,283 papers reports memory poisoning at 81.7 % cross-session success against Claude
  Code.
- **Decay, not deletion** — Oblivion (arXiv 2604.00131, EMNLP 2026): accessibility
  decays and can be reactivated; separates the read path (when to consult memory) from
  the write path (what to strengthen); up to −73 % tokens at 120K spans.
- **Consolidation / dreaming** — Anthropic, "The components of agent memory" (Nov
  2026): transcripts → memory notes → representations → injected context; offline
  replay (sleep-time compute, arXiv 2504.13171) corrects mistakes and builds
  representations.

## 3. The dimensions worth measuring

- **Atlan, context observability** — four independently measurable dimensions:
  *freshness*, *completeness*, *provenance & traceability*, *scope-correctness*.
  "An agent can be confident, non-hallucinated, and still wrong, because the context
  it used was stale, partial, unsourced, or out of scope."
- **MemoryAgentBench** (arXiv 2507.05257) — four competencies: accurate retrieval,
  test-time learning, long-range understanding, **selective forgetting**.
- **The 3,283-paper survey** (openchamber, Oct 2026): the approaches with the strongest
  evidence are simple — keep the raw history, spend effort on retrieval, **version facts
  that change**, and **bind every record to its origin at write time**. Retrieval moves
  accuracy by ~20 points; the write strategy by 3–8. "Admission control" (writing to
  memory as its own problem) appears in 10.2 % of 2026 papers against 1.9 % in 2024.

## 4. What ANIMA already has

`anima sante` (crates/anima-core/src/sante.rs, CLI only, read-only, no LLM):
fact counts by status (Vive, Supplantee, Ecartee, Dormante); **orphans** (a fact whose
topic is not in the vault); **contested** facts (contestations or Preuve::Conteste);
**overdue deadlines**; **topics without activity** for N days; **topics without a
fact**; topic count. Journal statuses and `valide_du` already exist.

## 5. The gap against the literature

| Dimension | Literature | ANIMA today |
| --- | --- | --- |
| Freshness / staleness | STALE implicit conflict; Mem0 expiring | contested flag only, no expiry, no implicit-conflict probe |
| Consistency | supersession chains, propagation | statut Supplantee exists; no contradiction propagation |
| Provenance | bind every record to its origin at write time | `source` field on facts (to audit) |
| Completeness | coverage per topic | topics without fact (exists), coverage % missing |
| Redundancy | duplicates | not measured |
| Forgetting | Bemula: honour explicit requests | no user-request deletion path measured |
| Poisoning | OWASP ASI06 | nothing |
| Age / dormancy | decay + reactivation | dormant status exists, no score |
| Readability | health view in the app | CLI only — issue #12 |

## 6. Proposal: one number, four letters

A per-vault **health report** built only from what the engine already computes, then
extended:

1. **F** — freshness: share of live facts touched in the last N days, count of facts
   whose topic deadline passed, count of facts never re-confirmed.
2. **C** — coherence: open contests, superseded chains length, duplicated facts (same
   topic, near-identical text).
3. **T** — traceability: share of facts with a source and a date (worm).
4. **O** — orphans & silences: orphans, topics without fact, topics asleep > N days.

Plus one counter the literature insists on: **forget requests honoured** (today: not
implemented). And a per-topic line: last touch, live facts, contested, deadline.

## 7. Implemented (26 Dec)

`anima sante` now carries the four dimensions and one number:
- freshness: `perimes` (live fact whose `valide_jusqu_a` has passed);
- coherence: `doublons` (same topic, word-jaccard >= 0.8 among live facts), `chaines`
  (facts with `remplace_par`);
- traceability: `sans_source` (empty `source` field);
- orphans & silences: unchanged (orphans, topics without fact, topics asleep N days);
- `indice` = % of **live** facts that are sourced and uncontested (a superseded or
  discarded fact is history, not a disease — it must not drag the index down).

First run on the real vault (52 facts, 13 topics): indice 94 %, 1 supersession chain,
2 topics without fact, 0 perime, 0 doublon, 0 sans source.
Still missing: implicit-conflict detection (needs a reader, cf. STALE), forget requests,
poisoning, and the view in the Studio app (issue #12).

## 8. Memory doctor (26 Dec)

`anima docteur [--vault V] [--jours N] [--json] [--appliquer O1]`
- diagnosis (deterministic, no LLM): doublons, perimes, contestes, orphelins, echeances
  depassees, sujets sans fait -> numbered ordonnances O1, O2, ...
- two cures are applicable by the tool: **Fusionner** (supplant the duplicate by the most
  recent fact) and **EcarterPerime**; each writes ONE journal event (`fait_supplante` /
  `fait_ecarte`), so the cure is auditable and reversible;
- the rest is « a la main » (arbitrate a contested fact, attach an orphan, push a
  deadline, feed an empty topic);
- nothing is written without `--appliquer`.

Reserved for the LLM step, always under user validation: implicit conflicts (STALE),
semantic duplicates, and drafting a fact for an empty topic - the doctor would propose,
the user accepts, then the event is written.

## 9. LLM tier (26 Dec)

The engine stays LLM-free. `anima docteur --dossier` prints a JSON dossier (live facts + topic
map); the runner `bench/scripts/docteur_llm.py` reads it on stdin, asks a model for implicit
conflicts / semantic duplicates / plain inconsistencies, and prints JSON propositions;
`anima docteur --propositions <file>` shows them as L1, L2... alongside the deterministic
O1..., and `--appliquer L1` applies one after a guard (every cited fact must exist in the
journal). Nothing is written without `--appliquer`.

First run on the real vault: 3 propositions — a conflict (F-3VHTK4F5 says delegation escalates
to deepseek on model failure, F-0CD33YPJ says never), a conflict to settle by hand
(Qwen4-35B-A3B in MLX: holds vs discarded), and a semantic duplicate the word heuristic
missed (F-6QSBY2B0 ~ F-Z9EGNVPR on noritaka-anime).

## 10. TODO — front (not started)

- Studio UI: a « Santé » tab showing `sante` (indice, faits par statut, sujets, perimes,
  doublons, sans source, contestes, orphelins) and `ordonnances` (O1… deterministic,
  L1… from `--propositions`).
- `anima snapshot` must add `"sante": Sante::to_json(30, journal_msg)` and
  `"ordonnances": [diagnostiquer(...).to_json()]` to the JSON the UI reads.
- Pitfall: the `.panneau` blocks are hidden while `body.sans-ecriture` is set.

## 11. Implicit conflicts on STALE (26 Dec)

STALE (arXiv 2605.06527 ; HF `STALEproj/STALE`, 400 instances : M_old, M_new, un conflit
implicite) passé au docteur par `bench/scripts/stale_docteur.py` : chaque instance devient
un dossier de deux faits datés (F-OLD, F-NEW, sans étiquette), prompt du docteur, puis on
regarde l'ordonnance.

- 100 conflits : **95/100** écarts portent sur l'ancien fait ; 4 sans ordonnance, 1 autre.
- 100 paires non liées (M_old de i + M_new de j) : 84/100 sans ordonnance ; les 16 cas
  signalés ressemblent à de vrais conflits créés par le mélange (Seattle vs « living out of
  a carry-on » ; vie en pause vs entraînement au marathon ; soirées libres vs boulangerie
  qui ouvre à 3 h 45). Le taux de fausse alarme n'est donc pas mesurable par paires
  aléatoires.
