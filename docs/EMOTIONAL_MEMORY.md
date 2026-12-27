# Emotional salience and memory — what the amygdala literature says, and what it is worth for ANIMA

Reading note, 28 Dec 2026 (tracked as issue #60 — board: Todo, Area Core). Started from Carlos Rebolleda's thread on the amygdala
(x.com/RebolledaGil/status/2136993206868791325): the amygdala is not one "fear centre"
but ~13 nuclei and cortical fields with distinct wiring (LA = sensory input; BLA =
learning, emotional memory, fear, reward; BM = motivation; CE = physical responses;
ME = stress; Co = olfaction; IN = inhibitory interneurons; PL = internal signalling),
talking to the cortex, hippocampus, hypothalamus and brainstem — Šimić et al. 2021.

The question asked: is there something useful for ANIMA in the memory part of that?

## 1. What the research says about memory (beyond the thread)

- **Arousal strengthens consolidation, through the BLA.** Emotional arousal releases
  stress hormones; the basolateral amygdala fires longer and more synchronously (gamma),
  has unusually high post-synaptic NMDA expression, and potentiates the cortical
  synapses recruited during the experience — by tagging them for replay or boosting the
  replay itself. REM sleep favours emotional memory consolidation. (Paré & Headley 2023,
  Neurobiology of Stress 24:100529 — the review that makes "replay" the mechanism.)
- **Arousal also sharpens *specificity*, not just strength.** Gulmez Karaca, Schwabe &
  Roozendaal (Trends in Neurosciences 49(12):1078–1092, Dec 2026): noradrenaline acts
  as a *specificity gate*, recruiting pattern separation so that memories under
  interference stay distinct and non-overlapping; it improves context binding and
  temporal separation, and an effect shortly after encoding keeps the hippocampus
  involved in remote recall. — The part everyone forgets: emotion does not just turn
  the volume up, it makes the memory *more precise*.
- **Different nuclei, different signals.** The thread's own point matters here:
  "emotional" is not "negative". BLA handles reward as well as fear; BM handles
  motivation. A memory system that only flags threats is half an amygdala.
- **Reactivation makes a trace labile** before it re-stabilises (reconsolidation): a
  recalled memory can be updated, not only reinforced.

## 2. What the field of AI memory already built from it (2026)

- **Learning to Forget: Emotional Salience as a Compression Mechanism for Long-Term AI
  Memory** — Yoo & Im, KDD '26 short paper, DOI 10.1145/3770855.3818653. Thesis: a
  store-everything memory causes digital hoarding and *proactive interference*.
  Their Affective Memory Architecture keeps high-arousal core memories in rich
  episodic detail, aggressively downsamples low-salience routines (to summary /
  minimal tokens), and "crystallises" frequently reactivated patterns into semantic
  insights. Goal stated plainly: *from total recall to meaningful retention*.
  (Quantitative proof-of-concept, not a public benchmark.)
- **Emotion-Disentangled Memory Management Framework for LLM Agents (EMMA)** —
  Liu et al., arXiv:2612.01725, Dec 2026. Two routes at encoding: an affective route
  (polarity + intensity) and a contextual route (factual progress), separated by a
  gating network so that *emotion does not decay during consolidation*; a hot pool
  updated continuously plus an archive; hybrid two-stage retrieval. Evaluated on
  EvoEmo and HLME: >10 % on emotional recall, personalisation alignment and dialogue
  consistency. (Preprint, not yet reproduced.)

Both papers take the same two mechanisms from the amygdala: **salience decides how
much detail is kept** (resolution), and **salience decides what survives forgetting**.

## 3. Where ANIMA stands today

`crates/anima-core/src/chaleur.rs` already has a heat and a rudimentary charge:

- `heat = trace_strength × 0.5^(age / HL)` with `HL = 7 d`, stretched by spaced
  recalls (up to 2.5×), `trace_strength` growing with touches and recalls.
- `charge(body)` = keyword score (pos / neg / urgency word lists), max over the
  journal lines of a topic, 0..1 — tested by `charge("... ERREUR grave ...") > 0.5`
  and `charge("contact calme") == 0`.
- `chaleur_sujet` = `heat × (1 + 0.3 × charge)`.

Three facts measured on the code today:

1. **The charge never reaches the memory.** `chaleur_sujet` is only used for display
   (`heat` in CLI output). Nothing in `wake.rs`, `lecture.rs`, `facts.rs` or `index.rs`
   reads heat or charge. In other words: the amygdala is painted on the dashboard, it
   does not modulate anything.
2. **The charge does not date.** It is recomputed from the topic note's whole body,
   every time; a journal event has no arousal/valence field (`journal::KINDS` has no
   such kind and `Event` no such field).
3. **Half-life is one constant** (7 d for everyone), whatever the charge.

## 4. What is worth taking, ordered by cost

1. **Charge at write time, optional field on the event** (`fait_cree`: optional
   `charge` 0..1, absent = 0) **inside `payload`**, which is already a free JSON
   `Value` on `Event` — no schema change, old journals stay valid. Cleaner than
   reading the whole note later; lets the writer (human or agent) say "this mattered".
   Cost: touching `Event`, `NewFact`, the CLI/MCP schema, verify (accept unknown
   optional fields already? check) — a small, typed change.
2. **Charge modulates the half-life, not (only) the multiplier.** One line, no new
   data: `HL_eff = HL × (1 + k·charge)`. Then measure whether it helps at all.
3. **Salience controls resolution (the KDD'26 idea).** High-charge facts keep their
   detail and their dates; cold facts are compressed to a one-line canonical summary
   at consolidation — this is also a *token economy* lever at wake time, and it joins
   the knowledge compiler and the parked dream layer. Expensive to build properly;
   pilot on the vault bench.
4. **Specificity (Trends 2026)**: a charged memory should be *more* discriminating,
   not just heavier: keep its temporal binding (when, in which session) intact, and
   let it resist merging by the dedup. Our dedup `(date, quoi)` and sujets are
   already the place where this would be decided.
5. **Do not treat "emotional" as "negative"**: the pos/neg/urgency triple already
   says so; positive charge should carry weight too.

## 5. What to measure before coding (free, no LLM)

- vault bench (`anima-bench`, 522 notes, 97 questions, recall@1/@3/@6) — add heat or
  charge as a score factor in `search` and compare recall; today it is not in the
  score at all, so the null hypothesis is testable in minutes.
- share of facts with charge > 0 in `~/.anima/journal.jsonl` — if the keyword charge
  fires on almost nothing (likely: it looks at topic notes, not facts), the whole
  lever needs a better signal before it is worth any code.
- only then: LME-S 500 on the cloud credits, if a gain is visible on the cheap bench.

## Sources

- Šimić G. et al. (2021). Understanding Emotions: Origins and Roles of the Amygdala.
  Biomolecules 11(6):823. doi:10.3390/biom11060823 — PMC8228195.
- Paré D. & Headley D.B. (2023). The amygdala mediates the facilitating influence of
  emotions on memory through multiple interacting mechanisms. Neurobiol Stress 24:100529
  — PMC10034520.
- Gulmez Karaca K., Schwabe L., Roozendaal B. (2026). Beyond memory strengthening:
  noradrenergic control of memory specificity. Trends Neurosci 49(12):1078–1092.
  doi:10.1016/j.tins.2026.10.005 (open access).
- Yoo S. & Im S. (2026). Learning to Forget: Emotional Salience as a Compression
  Mechanism for Long-Term AI Memory. KDD '26 short paper, pp. 13259–13264.
  doi:10.1145/3770855.3818653.
- Liu P. et al. (2026). Emotion-Disentangled Memory Management Framework for LLM Agents
  (EMMA). arXiv:2612.01725.
