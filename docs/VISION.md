# VISION — ANIMA Studio

*A memory that serves the goal.*

## The problem

An assistant without memory restarts from zero every session. The usual answers —
re-embed the transcript, or call a model at write time to summarize — share two flaws:
they cost money on every message, and they put a summary where the evidence used to be.
The user then has to re-explain what matters; the details that decided yesterday are gone.

ANIMA starts from an older question: **how does a human mind keep a project?** Not as a
transcript, but as a *topic* — a name, a goal, a next step, a handful of sharp facts, and a
sense of what changed yesterday. Jung gives the image: complexes and archetypes are the
constellations a memory lights up when something touches it. ANIMA borrows the image
without the metaphysics: a memory is a set of topics linked to facts, and retrieval is the
art of lighting the right constellation at the right moment.

## What we believe (and have measured)

1. **The journal is the truth; the index is disposable.**
   Every fact, proof, correction, rejection is an immutable event in a hash-chained journal.
   The state of memory ("what is true now") is a computable view of that ledger — never a
   mutable table that time could corrupt.
2. **A fact needs a proof, not a summary.**
   A fact without a source or an origin is refused. Supersession is a new event, not an
   edit. What is forgotten is marked (`écarté`, `dormant`), never deleted.
3. **Verbatim beats paraphrase.**
   Our measurements are blunt: giving the reader the full anchor lines rather than a
   summary was the single largest gain of the whole project (+24 points). Details are the
   memory.
4. **The wake is cheap; memory should cost almost nothing.**
   A wake packet of about 1 000 tokens, once per session; a mini packet only when a topic
   is touched; retrieval, indexing, capture: deterministic local code, no LLM, no API key.
5. **Topic-first, not search-first.**
   Search is a tool; the default path is the subject: its goal, its next step, its age, its
   last line. A memory that answers "where were we?" before being asked.
6. **Measure, or shut up.**
   Every idea passes a free stage 0 (no LLM), then at most one paired stage 1 (120
   questions, +4 pts threshold, McNemar). Four hypotheses out of four failed at stage 1 —
   and that is a result, kept on file. A memory system that cannot show its negative
   results is advertising.

## What ANIMA is not

- Not a cloud service, not multi-user, not a vector database.
- Not a transcript summarizer: it never rewrites what was said.
- Not an LLM feature: it works with any reader — the reader is replaceable; the memory is
  the product.
- Not an oracle: when memory has nothing, it stays silent rather than inventing.

## What success looks like

Someone opens a project they left weeks ago and the assistant already knows its goal, its
state, its last decision — in one short paragraph, for the price of a few hundred tokens.
And anyone can verify how: the journal is auditable, the code is MIT, the benchmark is a
few seconds of Rust with no key.

*Local. Free. Sovereign. Honest about what it does not do.*
