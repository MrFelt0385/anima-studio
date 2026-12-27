# Typed relations, supersession, shared state — what the field says, what it costs us

Research notes, 27 Dec 2026. Three ideas that our own journal design runs into, looked up
outside: typed relations between facts, supersession (a fact replaces another), and a
shared state between several agents with permissions. Sources at the end. Nothing here is
implemented yet: this is the map, the gap, and a design proposal per theme.

---

## 1. Supersession — the hard part is not writing it, it is enforcing it at the read

**What the field found.**

- **Zep / Graphiti** (*arXiv 2501.13956*) popularised a bi-temporal edge: each edge has
  two time axes — when the fact was true in the world (`valid_at` / `invalid_at`) and
  when the system knew it (`created_at` / `expired_at`). An update invalidates the old
  edge instead of deleting it.
- **Revoked but Still Authoritative** (*arXiv 2609.08258*, Sept 2026) measured five
  systems (Graphiti/Zep, mem0, langmem, cognee) with a revoked policy and its
  replacement. **None enforces revocation at retrieval by default**: the revoked record
  is still returned, ranks above its replacement, and leads agents to the unsafe action
  in more than two trials out of five. With no defence, the tool-execution rate was
  17.2 % against 2.2 % with a retrieval filter. The fix is a **guard at the read** that
  withholds revoked records — where the revocation is visible; and two of the five
  systems did not even expose the label to the retrieval layer.
- **TEPA** (*arXiv 2608.07429*) calls it *memory pollution*: under a full reversal of the
  world, append-only memory and last-write-wins memory both score **0.210**, *below no
  memory at all* (0.309); with active revocation (TEPA) 0.950. Lifecycle revocation is a
  core operation, and revoked history stays for audit.
- **DISCERN** (*arXiv 2611.15729*, Amazon) states the rule as **preserve at write,
  resolve at read**: a strictly additive bi-temporal provenance graph that never merges
  confusable entities and never drops superseded values; at read, a zero-LLM tool
  surface ends in one of four gated terminal actions (answer, update, clarify,
  **abstain**). Abstention F1 0.924 against 0.802 for the best baseline; entity
  resolution 0.800 where no baseline passes 0.40; macro accuracy 0.861 against 0.806.
- **BELIEFMEM** (EMNLP 2026 Findings): the store never deletes; a superseded belief keeps
  a pointer to its successor, and a context-selection step decides, per query, whether
  to surface the old belief too.
- **Graphiti / MoM** (*arXiv 2609.25054*): validity intervals at query time.

**What ANIMA already has.** `Statut` (Vive, Supplantee, Ecartee, Dormante),
`remplace` / `remplace_par` (the chain), `valide_du` / `valide_jusqu_a` (world time),
`contestations`, `preuve` (Etabli, Demontre, Rapporte, Conteste), `origines`, `reserves`,
`source`, `acteur`, `pour_le_compte_de`, the hash-chained journal, `anima why`,
`anima fait vrai-au <date>`. `wake.rs`, `mini.rs`, `lecture::lignes()` (the dated context),
`docteur::dossier` and the projection already filter `Statut::Vive`. **Done 27 Dec:**
`index::search` (the BM25 search behind `anima search` and the MCP `anima_search` tool)
was returning superseded facts — it now filters `statut = 'vive'`, with a regression test
(`search_never_returns_a_supplanted_fact`) that fails without the filter; and
`le_contexte_ne_sert_jamais_un_fait_supplante` locks the context.

**What to add.**

1. **One read-time guard** *(started 27 Dec: search fixed; the rest stays to be unified)*. A single function (`faits_servables`) applied by every read
   path — wake, mini, dossier, MCP, contexte — that refuses any fact whose status is not
   `Vive` and can never rank a replaced fact above its replacement. This is the exact
   guard of 2609.08258.
2. **System time exposed.** The journal already carries it (`ts`); write `enregistre_le` /
   `supplante_le` into the fact view so both axes are queryable — a fact valid in March
   but recorded in December must be findable.
3. **Abstention.** The four terminal actions: answer, update, clarify, abstain. When no
   line is relevant, say so instead of returning the closest match (threshold on BM25,
   explicit « rien de pertinent »).
4. **Never merge confusable entities** (DISCERN: entity resolution 0.80 vs 0.40) — our
   entity index (#10) must stay conservative and keep aliases as links, not as merges.
5. **Re-promotion.** A superseded fact can come back (TEPA) — a new event, never an edit.
6. **A revocation suite.** Load a revoked fact and its replacement; ask; check the
   revoked one is never returned and never outranks the replacement. Nine scenarios, as
   in the study, run as a `cargo test` suite.

---

## 2. Typed relations — a small, closed ontology in the journal, not a graph database

**What the field found.**

- A knowledge graph = entities as nodes, **typed** relations as edges. A schema is what
  makes it a graph and not a pile: Neo4j Agent Memory's extraction pipeline says
  relations are decoded *only* when the ontology declares the relationship types.
- « Agent memory is only as good as its schema » (DailyDoseOfDS): left free, the
  extraction LLM invents its own structure on every call.
- GraphRAG (Edge et al., Microsoft, 2024): community summaries and traversals on top of
  a typed graph; multi-hop questions are exactly where plain BM25/vector fails.

**What ANIMA already has.** Topics, facts, `remplace` / `remplace_par`, occurrences,
sources. No relation between two facts or two entities except replacement.

**What to take — a minimal design, journal-first.**

- A **closed ontology** of 6–8 relation types, chosen only where a question needs them:
  `depend_de`, `fait_partie_de`, `bloque`, `decoule_de`, `concerne` (fact → topic),
  `contredit`, plus `remplace` which already exists. No free-form relations.
- **Storage**: an event `lien_cree` in the journal — `{source: F-…, relation: "depend_de",
  cible: F-…}` — with the same actor, proof and source fields as a fact. The mirror is
  two columns in the SQLite index (`liens(src, rel, dst)`); two-hop queries use SQLite
  `WITH RECURSIVE`. **No graph database** — the journal stays the truth, the index
  stays disposable.
- **Links have a status** (living, retracted) — as a new event, never an edit.
- **Uses**: the wake packet prints links around served facts in one line; `anima why`
  and `anima dossier` traverse them; `anima contexte` can expand two hops from a hit.
- **Measure before adopting**: run LongMemEval multi-hop with and without two-hop
  expansion; if the gain is not there, the relation stays a reading aid.

**Done 27 Dec — the typed links, journal-first.** `liens::RELATIONS` holds the closed
ontology (`depend_de`, `fait_partie_de`, `bloque`, `decoule_de`, `concerne`, `contredit`,
`remplace`); `liens::creer` writes a `lien_cree` event (the source fact is the objet, the
relation and the target sit in the payload) after checking the relation is known, both
ends exist and are alive, no duplicate, and the actor has the `ecriture` authority.
`liens::from_events` replays them and drops what a `retracte` voided. CLI:
`anima lien <F-…> <relation> <F-…>`, `anima lien liste [--id F-…]`.
**Done 27 Dec (later) — the SQLite mirror and the expansion.** The index carries a
`liens (src, rel, dst)` table (rebuilt with the facts, from the replayed links) and
`index::voisins(home, id, hops)` walks it one or two hops in either direction.
`lecture::contexte_de` extends the BM25 picks with up to five linked neighbours — never a
duplicate — each shown as `↳ via <relation>`; `contexte_pour_avec(…, expansion)` and the
CLI flag `anima contexte --sans-liens` allow an A/B. Still open: the one-line links in the
wake packet and the LongMemEval multi-hop measure (#27, after the 500-question run).

**Done 27 Dec — the entity index (#10), deterministic and derived.** `entites::candidats`
finds proper names in a fact's text (capitalised words that are not a common word
opening a sentence; consecutive names grouped to « Camille Dufour »), and `entites::cle`
normalises them (lowercase, accents stripped). Nothing is stored: `entites::from_events`
rebuilds the index from the living facts on each read; `entite_alias` events declare that
two names are one (« actually it's X, not Y ») and are honoured on replay. `co_mentions`
returns the facts that share a name with a given fact. In the dated context
(`contexte_de`), up to five co-mentioned facts are added next to the link expansion, each
shown `↳ via entite <name>`. CLI: `anima entites [--sujet S]`, `anima entite <name>`,
`anima entite alias <alias> <canonical>`. Not done: the entity tables in the SQLite index
(not needed for the read path), and the measure of the co-mention expansion (#27).

---

## 3. Shared state multi-agent, with permissions — the scope ladder and who may write

**What the field found.**

- **Scopes** (Maximem, AgentEngineering, Zylos): per-agent, per-run, per-team, per-user,
  per-tenant, global. The scope is assigned **at write time**, reads compose **upward
  only**, and the scope is chosen before retrieval ranks anything.
- **Default write access to shared scopes is « no »**; give it per role. Keep the brief
  and agreed conclusions in a namespace workers cannot overwrite.
- **Provenance** required on every shared write: writing agent (identity and role),
  acting on behalf of, scope, source evidence, time stored and time the event happened,
  confidence, **what it replaced**. « A provenance field the writer can set is not
  provenance » (100-agent study, arXiv 2612.07908): attribution must not be forgeable.
- **Semantic conflicts** (two agents assert incompatible facts): never overwrite — keep
  both, mark the older historical, link it to its replacement, so the system can still
  answer what it used to believe and why it changed. Watch the vague newer statement
  that replaces a precise older one.
- **Write conflicts** (two agents update the same record): one writer per record,
  optimistic locking with version numbers, compare-and-swap; **stable IDs per unit of
  work** so a retry replaces its earlier attempt instead of duplicating it.
- **Retraction is a first-class operation** — reverse a specific write, restore what it
  displaced, with the reason. Removal of the writer works where a content filter does
  not.
- **Promotion path**: private (agent, run) → team when checked or independently repeated
  → user / organisation when durable. Each promotion is a write and gets the same check.
- **Permissions follow the information**: recheck at read time, including when the
  audience changes or a permission is revoked mid-run.
- **Poisoning** (arXiv 2610.12822): a bad memory in a team is the premise every other
  agent recalls; gate writes into shared scopes, never store an outcome without the
  evidence behind it.
- **Tests** (Mastra list + team cases): two people ask with different permissions; a
  private discussion continues in a shared conversation; a private fact survives a
  summary; a permission changes mid-call; a retry does not count twice; a planted bad
  note — measure how many agents repeat it.

**What ANIMA already has.** One journal, `acteur` (A-1 the human, A-2 the agent, …),
`pour_le_compte_de` (acting on behalf of — already in the struct), the hash-chained
journal as audit, `anima acteurs`, and issue #13 (*Shared journal / multi-agent with
permissions*). No namespace, no policy, no promotion.

**What to take — the smallest thing that matches the journal.**

1. **A scope on facts and topics**: `espace` field, default `partage`; `perso:<acteur>`
   for private. Two levels first (private per actor, shared) — the ladder can grow later.
2. **Read rules**: an actor sees its private space plus the shared one; never another
   actor's private space.
3. **Write rules in a small policy file**: per actor → rights per space (read, propose,
   write, supersede, forget). Default for an agent: write its own private space, and
   *propose* in the shared one — promotion is validated.
4. **Forgeable-free attribution**: the actor is set by the engine from the caller's
   identity (the MCP server knows who calls), never from a field the caller writes.
5. **Semantic conflict**: keep both, mark the older, link `remplace` — already our model;
   add `conteste` as a first-class state when two live facts clash.
6. **Retraction**: an event `retracte` that reverses one event and restores what it
   displaced (once revocation is a real event, not a flag).
7. **Promotion**: private → shared by an event, with evidence, never automatic.
8. **Retention**: a run's private notes age out (dormant) when the run ends.
9. **The guard of §1 applies to every actor's read.**

**Not taken.** Neo4j, CRDTs (one central journal — no replication), the jury/vote
mechanisms of the 100-agent study.

**Done 27 Dec — the rights core.** `acteurs::peut(acteur, action)` reads the registry and
maps each action to the authority it needs (`ecriture`, `validation`, `cibles`; the
`humain` role passes always, unknown or inactive actors never). It is enforced in the
four core write paths — `facts::create`, `ecarter`, `dormir`, `ajouter_preuve`: an actor
without `ecriture` is refused, unless it writes `pour_le_compte_de` someone who has it
(`A-3`, the sub-agent, passes only when it acts for `A-2`). Tests: `les_droits_par_defaut`,
`un_acteur_sans_autorite_ne_cree_pas_de_fait`.

**Done 27 Dec — the `espace` field and the first read rule.** Facts and new facts carry an
`espace` (`""`/`partage` = shared, `perso:<acteur>` = private); `create` refuses a private
space that is not the writer's own; `Facts::pour(reg, lecteur)` returns the shared space
plus `perso:<lecteur>` (a `humain` actor sees everything), and the wake packet is built
from that view — `ANIMA_ACTEUR` picks the reader (default `A-2`), and `fait new` defaults
its actor to the same variable. Tested end to end: a note written `--espace perso:A-2`
appears for A-2, not for A-3; A-3 without a mandate is refused (`autorité`), with
`--pour A-2` it passes.

**Done 27 Dec — the view on the search and the context, and promotion.** `index::search`
takes the reader and filters on its spaces in the same SQL (a `humain` actor sees all);
`lecture::contexte_pour` / `contexte_large_pour` build the dated context from `lignes_pour`;
both are what the CLI uses, on `ANIMA_ACTEUR`. `facts::promouvoir` turns a private fact
shared via a `fait_promu` event — `validation` authority only, so A-2 is refused and A-1
passes; `ecarter`, `dormir`, `ajouter_preuve` now take the reader's actor as well.
Tested end to end: a private note is found by A-2 and by nobody else (`search`, `contexte`,
`wake`); once A-1 promotes it (A-2 refused), A-3 finds it.

**Done 27 Dec — retraction and contestation.** A `retracte` event (objet = the ref of any
journal event, `R-…`/`E-…`) voids that event on replay: nothing is deleted, and what the
event had displaced comes back (retracting a `fait_supplante` wakes the old fact again).
Only the `validation` authority (A-1) may retract; a double retraction is refused. A
`conteste` event flags a living fact with a `Contestation` (par, date, texte) — the fact
stays alive and `anima sante` lists it among the contested. CLI: `anima fait retracte
<R-…> --motif "…"`, `anima fait conteste <F-…> --texte "…"`.

**Done 27 Dec — the per-space write policy.** An actor may declare the spaces it is allowed
to write into: `espaces` on `Acteur` (empty = the historical rule, the `ecriture` authority
alone; `*` = every space). `Registre::peut_ecrire_dans(acteur, espace)` checks it — a
`humain` is never restricted — and `facts::create` calls it after the authority check, with
the space empty meaning `partage`. CLI: `anima acteurs espaces A-2 perso:A-2` to restrict,
`anima acteurs espaces A-2` to lift it; `anima acteurs` prints the list. Tested: A-2
restricted to `perso:A-2` is refused on the shared space (clear message), passes in its
private space, and writes shared again once lifted. Unit test `espaces_par_acteur`.

**Done 27 Dec — the other records carry a space too.** `Occurrence` (payload `espace` of
`occurrence_cree`, written by `registre::ajouter_dans`), `Session` (`session_cree`,
`conversations::ajouter_dans`) and `Preference` (inherits the space of its session) each
have `from_events_pour(evs, reg, lecteur)` on the same rule as `Facts::pour`;
`Registre::voit(lecteur, espace)` is the single implementation. The context builder, the
warm lines, `anima registre`, `anima session`, `anima preferences`, the MCP call and the
import commands use the filtered views (`--espace perso:A-2` on `anima registre add`, an
`espace` field accepted on both JSONL imports and on the MCP tools). Old events without the
field stay shared (`""`). Unit tests: `une_occurrence_privee_ne_se_voit_que_par_son_acteur`,
`une_session_privee_ne_se_voit_que_par_son_acteur`, `une_preference_suit_l_espace_de_sa_session`.

**Still out of scope** (no notion of a *run* in ANIMA yet): a run's private notes ageing out
when the run ends.

**Next.** Typed relations — the entity index (#10) and the small closed ontology in the
journal.

---

## Sources

- Zep / Graphiti — arXiv 2501.13956 — temporal knowledge graph architecture for agent memory
- Revoked but Still Authoritative — arXiv 2609.08258 (Sept 2026)
- TEPA — arXiv 2608.07429 — revoking stale memories
- DISCERN — arXiv 2611.15729 (Amazon) — preserve at write, resolve at read
- BELIEFMEM — ACL Anthology, EMNLP 2026 Findings — belief-revising memory
- MoM: Memory of Memory — arXiv 2609.25054
- AI Agents Can Self-Govern — arXiv 2612.07908 (DeepMind, Dec 2026)
- Shared-memory propagation — arXiv 2610.12822
- Maximem — « Multi-Agent Shared Memory » (Oct 2026)
- AgentEngineering — « Agent Memory Management for Multi-Agent Systems » (Aug 2026)
- Zylos — multi-agent memory architectures; Mastra — fine-grained context
- Neo4j Agent Memory — extraction pipeline, ontology-declared relations
- GraphRAG — Edge et al., Microsoft, 2024
