# Agent memory — mechanisms and pitfalls from the survey (arXiv 2512.13564)

Reading notes on *Memory in the Age of AI Agents: Forms, Functions and Dynamics* (Hu et al.,
46 authors, Dec 2025, v2 Jan 2026) — https://arxiv.org/abs/2512.13564 — and what each
mechanism means for ANIMA. Written 27 Dec 2026.

## 1. The lifecycle is three operators, not three modules

The survey models a memory system as `Formation F` (choose what to keep from an artifact),
`Evolution E` (consolidate, resolve conflicts, discard, restructure) and `Retrieval R`
(construct a task-aware query and return the relevant signal). Its sharpest remark: short-
term and long-term memory **emerge from the temporal pattern with which F, E and R are
engaged**, not from separate architectural boxes; and a system may validly call each one at
a different cadence (retrieval at task start only, formation per step, evolution at task
boundaries).

→ ANIMA already has the three: formation = the ingestion queue, evolution = supersession,
retraction, the dream, forgetting = sleep/ecarter; retrieval = contexte + expansions. What
the survey adds: the **cadence is a design choice**, and we should be able to say what it
is (ingestion on demand, dream on demand, retrieval per question). We do not claim a
periodic pass yet; that is fine as long as it is said.

## 2. Evolution — the three operations and their documented failure modes

**2.1 Consolidation** (local merge → cluster-level fusion → global integration). It
prevents loss of detail and extracts reusable patterns, but: « it risks **information
smoothing**, where outlier events or unique exceptions are lost during the abstraction
process, potentially reducing the agent's sensitivity to anomalies and specific events. »
→ Our dream only merges near-duplicates (≥ 60 % of content words) and never summarises
into an abstraction; that is the right side of the risk. Keep it that way: any future
summary must leave the original facts reachable.

**2.2 Updating**. Naive replace/delete is called out explicitly: « destructive replacement,
erasing valuable historical context and **breaking temporal continuity** »; Zep introduced
invalid timestamps instead of deletion (soft, time-aware update); MOOM / LightMem do a
**two-phase** update (a soft online pass, then an offline reflective consolidation) to keep
latency low; RL systems learn *when* to update. The summary names the central dilemma:
« the **stability–plasticity** dilemma: determining when to overwrite existing knowledge
versus when to treat new information as noise. Incorrect updates can overwrite critical
information, leading to knowledge degradation and faulty reasoning. »
→ ANIMA: the journal never deletes (append-only), a supplanted fact is kept and resolved
at read (the guard), and promotion / retraction belong to the `validation` authority — the
human. The dilemma is answered by « a write never erases; a human validates ». The two-
phase idea (soft online + offline reflection) is exactly what our `anima reve` pass is for.

**2.3 Forgetting** — time-based (decay, eviction), frequency-based (LFU, LRU), importance-
driven (time + frequency + semantics). « Unbounded memory accumulation leads to increased
noise, retrieval delays, and interference from outdated knowledge … Yet overly aggressive
pruning risks **erasing rare but essential knowledge**, harming reasoning continuity. »
→ ANIMA has `dormir` / `ecarter` (explicit, by an actor) but **no decay and no access
count**. Two things to check: (a) is a dormant fact still reachable when a question needs
it? (b) nothing drops decision `ecartee` facts from `lignes()` — `vivants()` only; that is
the conservative choice the survey recommends. Do not add frequency-based forgetting: an
exception the user mentioned once is precisely what the survey warns we would lose.

## 3. Retrieval — four stages, each with a trap

**3.1 Timing and intent.** Automated retrieval-timing looks cheaper but carries « a
potential vulnerability … a **silent failure mode** in which knowledge gaps may lead to
hallucinated outputs » when the agent overestimates what it already knows.
→ Our retrieval is explicit (the agent calls `anima contexte`), so the silent-failure risk
sits with the caller, not with the engine. The engine's side of the bargain is the
protocol rule: when nothing is relevant, say so — never return the closest match as if it
were an answer.

**3.2 Query construction** — decomposition, rewriting (HyDE, MemoRAG…). Already measured
here (#20 query expansion): no gain on our 500; kept as an option only for the weak
first-pass questions.

**3.3 Retrieval strategies.** Lexical (BM25) is precise and interpretable but « highly
sensitive to linguistic expression differences »; semantic is the default in most
frameworks but « semantic drift and forced top-K retrieval often introduce retrieval noise
and **spurious recall** »; graph retrieval expands from relevant nodes to K-hop neighbours
(AriGraph, HippoRAG with seeded PageRank, Zep for time-constrained entity subgraphs);
hybrid combines signals (recency + importance + relevance in Generative Agents).
→ Our answer to the lexical weakness is the light FR/EN stemmer + the entity co-mention
expansion + typed-link expansion — a graph step without a graph database. The survey
confirms the direction (K-hop expansion is a first-class strategy) and warns about the
forced top-K: our expansion is bounded (5 links, 5 entities), which is the right guard.

**3.4 Post-retrieval** — re-ranking and filtering, aggregation and compression (a token
budget). → `contexte_large` already truncates to a budget and `anima contexte --large` is
our compressed pack; a re-ranker is a candidate only after the measure.

## 4. Trustworthy memory — the section that matters for avoiding problems

The survey documents that memory « can leak private data through **indirect prompt-based
attacks**, highlighting the risk of memorization and **over-retention** » (Wang et al.
2025b), and that trustworthy memory must support « **explicit mechanisms for access
control, verifiable forgetting, and auditable updates** » (Wu et al. 2025g). It adds:
« users and developers still lack tools to trace **which memory items were retrieved, how
they influenced generation, or whether they were misused** ». Three pillars proposed:
privacy (granular permissions, user-governed retention, on-device storage), explainability
(traceable access paths, self-rationalising retrievals, counterfactuals), robustness
(abstention under low confidence, cross-checking). The long-term picture is « OS-like:
segmented, **version-controlled, auditable**, jointly managed by agent and user ».

→ ANIMA, point by point:
- *access control* — actors + authorities + `perso:<acteur>` spaces (yesterday's work).
- *verifiable forgetting / auditable updates* — the hash-chained journal, `retracte` as an
  event, `verify`; nothing is deleted, so everything stays auditable.
- *explainability* — refs (F-/E-), source `s:<id>`, `anima why`, the `[ref]` printed on
  every context line. The **retrieval trace** (what was retrieved for a question, and
  which expansion brought it in) is printed too (`↳ via …`).
- *over-retention / privacy* — the wake packet and the context carry private facts to
  whoever calls; `--sans-liens` exists; but a **policy of retention** (how long a private
  fact lives) does not.
Gap to consider, not urgent: a **counterfactual** query (« what would the context look
like without this fact? ») would be the survey's explainability ideal — we have half of it
with `--sans-liens`.

## 5. Shared memory in multi-agent systems

Early isolated memories → redundancy and fragmented context; central shared memory →
« memory clutter, **write contention**, and the lack of **role- or permission-aware access
control** »; the frontier is « agent-aware shared memory, where read and write behaviours
are conditioned on agent roles, expertise, and trust ».
→ Permissions and roles: done. **Write contention is the one real gap**: several writers
on a hash-chained append-only journal can interleave or fork the chain. A check-before-
append (optimistic: read the last seq/hash, refuse on change) is the remaining card of
#13 and the survey confirms it is a known failure mode of shared memory.

## 6. The function we do not have: experiential memory

The survey splits memory into factual (user / environment), **experiential** (case-based:
trajectories, solutions; strategy-based: insights, workflows, patterns; skill-based: code
snippets, functions/scripts, APIs, MCPs; hybrid) and working memory (single-turn
condensation, multi-turn state consolidation / hierarchical folding).
→ ANIMA is factual + working. The « how to do it » (a worked case, a procedure, a skill)
has no home in the journal today. Deep reading on that function: `docs/EXPERIENTIAL_MEMORY.md`. Not a defect to fix now, but the natural next function
after the dream — and it explains why the dream has little to consolidate: it only knows
facts.

## 7. What to do with all this — ordered

1. **Optimistic write check** (write contention): before an append, re-read the last
   event; refuse if it moved. Small, closes a real corruption path.
2. **Check the dormant reach**: is a dormant fact visible to `contexte` when the question
   needs it? Confirm in a test; the survey's warning about aggressive pruning is the
   reason to be sure.
3. **Retention policy note** (privacy/over-retention): say in the docs what the policy is
   today (« nothing is deleted; private spaces are per-actor; the wake/context is the only
   exit ») rather than leaving it implicit.
4. **Experiential memory** — a card, after the measure, not before.
5. **Post-retrieval re-ranking** — only if the 500 shows recall failures that re-ranking
   could fix; not before.

Cards opened from this reading: #28 (optimistic write check), #29 (dormant reachability),
#30 (`anima why` — the source sentence), #31 (experiential memory), #32 (context packs per
task), #33 (token cost in the bench), #35 (re-ranking, only if measured), #36 (retention
policy), #38 (memory graph, front).

Not to do: frequency-based forgetting (kills rare exceptions), automated retrieval
timing (silent failure), generative retrieval (needs training), latent/parametric memory
(no model in the core).

## Sources

arXiv 2512.13564v2, sections: §2.2 (lifecycle), §4.2 (experiential), §4.3 (working),
§5.2 (evolution), §5.3 (retrieval), §7.5 (shared memory), §7.7 (trustworthy memory).
