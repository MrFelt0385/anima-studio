# Experiential memory — the "how it was done", what the field does with it

Deep reading on **experiential memory** for LLM agents: what systems store, what has been
measured, what fails — and what ANIMA could hold. Written 27 Dec 2026 for the card #31.

What we already know of it: the survey of 27 Dec (`docs/SURVEY_AGENT_MEMORY.md` §6,
arXiv 2512.13564) puts experiential memory on three rungs — **case-based** (a trajectory,
a solution that worked), **strategy-based** (an insight, a workflow, a pattern),
**skill-based** (code, a function, an API call) — and says it is the function ANIMA does
not have: facts and working memory only.

## 1. The frame: storage → reflection → experience

*From Storage to Experience: A Survey on the Evolution of LLM Agent Memory Mechanisms*
(Luo et al., arXiv 2605.06716, ACL 2026 Findings) formalises the field as three stages:

- **Storage** — keep the trajectory faithfully.
- **Reflection** — a loop that evaluates and refines the records.
- **Experience** — abstract high-level behaviour patterns and strategies out of clustered
  interactions, to guide the *next* task before it happens.

Drivers of the ladder: long-range consistency, dynamic environments, continual learning.
The frontier stage names two mechanisms of its own — **proactive exploration** and
**cross-trajectory abstraction** — and lists what is still missing: task-type-driven
triggering, a real working memory, **datasets built for the Experience stage**, shared
distributed memory, multimodal memory.

Where ANIMA sits: storage is the journal (done), reflection is the dream and the doctor
(partial), experience is empty.

## 2. What the systems actually store

Seven families, from the founding papers to this autumn's:

| Family | System | What is stored |
|---|---|---|
| Reflection after a failure | **Reflexion** (Shinn et al. 2023) — verbal reinforcement learning | one sentence: which action was wrong, what should have replaced it; the store is bounded to 1–3 experiences, evicted by recency |
| Insights distilled across tasks | **ExpeL** (Zhao et al., AAAI-24, 2308.10144) | natural-language insights extracted from success/failure pairs, each with an importance count (starts at 2, deleted at 0); retrieved with past experiences at inference |
| Executable skills | **Voyager** (2023) | a library of code skills, verified by running them, indexed for retrieval |
| Reusable workflows | **Agent Workflow Memory** (Wang et al., 2409.07429) | routines induced from trajectories and handed selectively to the agent: +24.6 % (Mind2Web) and +51.1 % (WebArena) relative success rate, fewer steps |
| Distilled reasoning strategies | **ReasoningBank** (Ouyang et al., 2509.25140) | generalisable strategies distilled from *self-judged* successes **and** failures; retrieval + write-back of new learnings; MaTTS scales the experiences to get contrastive signals |
| Synthetic reflections | **Generative Agents** (Park et al. 2023, 2304.03442) | a memory stream plus higher-level reflections regenerated over time and retrieved dynamically |
| Structured procedural memory | **SPEM** (2605→2610.26995, AAAI 2027) | atomic skills + **Skill-DAG** compositions learned from successful runs; 87.1 % ALFWorld, 38.38 % SkillsBench reward, lower token and runtime cost than flat retrieval |

And three managerial papers around them:

- **AFTER** (2606.23127) — 382 enterprise tasks, 6 roles, 22 procedural skills. One
  refinement round is worth **+3.7 to +6.7 points**; skills evolved from *multi-model*
  traces reach **73.1 %** cross-model accuracy; and some skills specialise to a role and
  **lose effectiveness under transfer**.
- **Self-Direction** (2610.31846) — a lesson is distilled into a low-rank adapter
  (~0.02 % of the weights per adapter), kept in a library, routed to related problems:
  **+8.9 to +17.0 points** on GAIA, Claw-Eval, Terminal-Bench 2.1, fewer repeated mistakes.
- **Behavioural rules** (2607.13091) — every accepted review comment becomes a rule in a
  versioned instruction file: 5 → 18 rules, 18 language standards, 15-item checklist,
  **0 % recurrence** of ruled-against error classes — no weight change at all.

Theoretical backbone: **case-based reasoning** (Review, 2504.06943) — retrieve, adapt,
revise, retain; a mathematical model of the four steps, and the argument that a case
gives the agent explicit, accountable knowledge instead of a hallucinated one.

## 3. The critique — a stored lesson is an untested counterfactual

*« A Lesson Is an Untested Counterfactual »* (Mahendrakar, 16 Sep 2026) takes the stored
object apart. One sentence bundles three claims that different things license:

- **C1 — the trajectory failed.** Checked — by a grader, a test, a heuristic.
- **C2 — this step is why, and the alternative would have worked.** A counterfactual
  about a world that was never run. **No published evaluation scores it.**
- **C3 — the correction applies to the next task.** Measured only by end-task success,
  which cannot separate a lesson that is right from a lesson that was retrieved.

And it gathers the numbers that should stop anyone from storing self-judged lessons:

- ExpeL's own ablation: feeding Reflexion-style reflections into its insight extractor
  drops HotpotQA success from **39.0 to 29.0** against a **28.0** baseline — attributed
  to hallucinated reflections.
- A 2026 framework names the **self-confirmation trap**: adding self-verification to a
  single agent slightly *lowers* performance.
- Injecting **erroneous but internally coherent** experience into 10 % of a memory bank
  costs **5.3 points of Pass@1**.

None of the retention rules in the literature keys on C2: they evict by recency
(Reflexion), by an importance counter (ExpeL), by decay or budgeted net value (2026).
All proxies.

The security survey (2604.16548) adds the attack side: six lifecycle phases — write,
store, retrieve, execute, share & propagate, forget & rollback — times four objectives
(integrity, confidentiality, availability, governance). A stored lesson is a write
surface, and a coherent poisoned one is *kept*.

## 4. What fails, listed plainly

1. **A wrong lesson is worse than no lesson** — 39.0 → 29.0, −5.3 pts, the self-confirmation trap.
2. **Attribution is confounded** — end-task success cannot tell "right lesson" from
   "lucky retrieval" (C2, C3).
3. **Specialisation without transfer** — a skill can stop working outside its role (AFTER).
4. **Abstraction smooths the exception** — the same risk the 27 Dec survey named for
   consolidation ("information smoothing"); a summary of a case loses what it did not guess.
5. **Eviction by proxy** — recency and counters are not validity.

## 5. What ANIMA can take — the design constraints

1. **An experience is not a fact.** It carries a source (the session or trajectory it
   came from), a scope (the task or domain where it worked), a date, a status — the same
   four columns as a fact, plus **evidence** (a test, a human, a measure).
2. **Nothing self-judged enters the store.** C1 is checked, C2 is not: write the
   counterfactual as a *hypothesis* with its confidence, never as a truth. Entry requires
   an authority (A-1, validation) or a reproducible check, like a fact.
3. **The journal is the only store.** An `experience_cree` / `experience_validee` event,
   chained, with a link of type `tire_de` to its source — no new database, no file.
4. **Same guards as facts.** Contradiction → contestation / rétractation; a fact wins
   over a lesson when they clash; the read-time guard applies (`fait_supplant`, `Dormante`,
   `Écartée`); `anima why` must be able to print the source sentence of a lesson too.
5. **Retrieval is separate.** A lesson is searched by task ("how do I do X here"), not by
   the same BM25 as the facts; and it enters the context only when asked for (a flag,
   like `--avec-dormants`), never by default. Cost in tokens is measured like everything else.
6. **No eviction by frequency.** Put it to sleep, écrater it, or let a human retract it —
   never a decay counter (the rule we already hold for facts).
7. **A measure before a mechanism.** Whatever is added must show a number on a bench
   before it enters the reference path (AFTER's +3.7–6.7 pts is the kind of bar).

## 6. The sketch (to discuss, not to build)

    experience_cree    { texte, sujet, cas: {ref de session, fait}, preuve:
                         {type: "humain"|"test"|"juge", ref, le}, confiance, le }
    experience_validee { par: "A-1" }
    lien_cree          { relation: "tire_de", cible: ref de session }

- Commands: `anima experiences [--sujet S]`, `anima experience <ref>`,
  `anima contexte "…" --avec-experiences`.
- The dream could *propose* an experience from a cluster of sessions — never write it
  without validation (the rule of the dream already: it proposes, the human applies).

## 7. Not to take

- **Parametric / adapter memory** (Self-Direction's LoRA) — outside the core: no model
  in the engine, no weights to train.
- **Self-judged lessons written straight to the store** (Reflexion-style, without
  verification) — the numbers above say no.
- **Workflow DAG / skill graphs** (SPEM) — elegant, but it needs a skill library and
  an executor; we have neither.
- **Decay, importance counters, recency eviction** — proxies, and we already said no.
- **Automated experience triggering** (the survey's own future direction) — a silent
  failure mode, the same reason we refuse automated retrieval.

## 8. Open questions for #31

1. Is the unit of an experience a *case* (this session went wrong this way), a
   *strategy* (when you ask a date question, do X), or a *skill* (a command that works)?
   — The literature separated them; ANIMA could pick one first.
2. Who validates? The human only, or an automatic check (a test, a measure) for the
   skills that are executable?
3. Does an experience live in the same journal, same refs, same guards — or in a
   separate `espace`? (Constraint 3 says same journal.)
4. What is its date — the day of the case, or the day of the lesson? (Bi-temporal logic
   again: the event date is the case's date.)

## Sources

- arXiv 2512.13564v2 — *Memory in the Age of AI Agents* (§4.2 experiential, §6 of our notes).
- arXiv 2605.06716 — *From Storage to Experience: A Survey on the Evolution of LLM Agent
  Memory Mechanisms* (ACL 2026 Findings). github.com/FeishuLuo/Evolving-LLM-Agent-Memory-Survey
- arXiv 2504.06943 — *Review of Case-Based Reasoning for LLM Agents*.
- arXiv 2308.10144 — *ExpeL: LLM Agents Are Experiential Learners* (AAAI-24).
- arXiv 2304.03442 — *Generative Agents* (Park et al. 2023).
- arXiv 2409.07429 — *Agent Workflow Memory* (Wang et al. 2024).
- arXiv 2509.25140 — *ReasoningBank: Scaling Agent Self-Evolving with Reasoning Memory*.
- arXiv 2610.26995 — *SPEM: Structure-Aware Procedural Memory for Efficient Skill Use*
  (AAAI 2027).
- arXiv 2606.23127 — *Managing Procedural Memory in LLM Agents: AFTER*.
- arXiv 2610.31846 — *Self-Directed Repair Turns Agent Mistakes Into Lasting Lessons*.
- arXiv 2607.13091 — *Self-Improving AI Coding Agents Through Accumulated Behavioral Rules*.
- arXiv 2604.16548 — *A Survey on Long-Term Memory Security in LLM Agents*.
- lifeofresearch.com/articles/29 — *A Lesson Is an Untested Counterfactual* (Mahendrakar,
  16 Sep 2026).
