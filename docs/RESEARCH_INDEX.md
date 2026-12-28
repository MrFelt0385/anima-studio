# Research index — what we learned, where it lives, what is not used yet

Before designing anything for ANIMA (engine, bench, 500 questions), read this index and
then the linked note for the topic. Quote the section you use. A new note adds its line.
When a result contradicts a note, update the note the same day.

| Topic | Note | Already used in | Still to take |
|---|---|---|---|
| Preferences | PREFERENCES.md | `preferences.rs` (`extraire`, MARQUES, nature aime/deteste/habitude/changement/condition, datées), `anima preferences`, SYS_REC 29/30 | revealed preference (LME 135, 145); condition/global (VARS) not surfaced |
| Time | TEMPS_REFERENCES.md, ALGEBRE_TEMPS.md | `temps.rs` (`comprendre(question, today)` → `Quand`), `anima temps`, [jN] in context | R-relative partly, monthly sets missing; the ledger loop did NOT call it before essai 9 |
| Emotional salience | EMOTIONAL_MEMORY.md (#60) | `chaleur.rs` (charge, display only) | write-time charge, half-life |
| Memory health | SANTE_MEMOIRE.md | `docteur.rs`, `anima docteur` | — |
| Experiential memory | EXPERIENTIAL_MEMORY.md | — (card #31) | not built |
| Relations, supersession, shared spaces | RELATIONS_ETAT_PARTAGE.md | `liens.rs`, `facts` suppléance, espaces (#13) | — |
| Context packs | CONTEXT_PACKS.md | — (#32) | not built |
| Survey of agent memory | SURVEY_AGENT_MEMORY.md | BM25F, récence, dormance | — |
| Retention / privacy | RETENTION.md | `oubli.rs`, dormance | — |
| Judge tiers | JUGE_TIERS.md | judge choice in the bench | — |
| LME levers | LME_PRIORITES.md, RESEARCH.md | bench scripts | the remaining levers |
| Beyond the ceiling | THEORY_BEYOND_CEILING.md (#61) | essais 1–13 ; `reponse.rs` (somme, comptage, ordre) branché dans `lecture::contexte` (§16) | 47/47 oracle-only ; boucle sans oracle 8/47 |
| Cost benchmark | COST_BENCH.md | — (protocol only) | the comparatif |
| Knowledge compiler, autolinker, Mirabase | KNOWLEDGE_COMPILER.md, SEMANTIC_AUTOLINKER.md, MIRABASE_TAKEAWAYS.md | — | per cards |
| Research crossings (28 Dec) | RESEARCH_CROSSINGS.md | — | 6 pistes classées : spec+executor (TallyMem), routeur unique (SelRoute), règles du ledger (LEDGER), dense tunnel (AgentOS), consolidation (Synapse/SCM), dates à l'ingestion (SodaMem) |
| Engram — conditional memory table (28 Dec) | ENGRAM_TAKEAWAYS.md | lecture.rs (`ANIMA_MAX_CHARS`, défaut 40 000) | verdict: the table does not transfer (rows are learned); gate tested 29 Dec — stage 0: 85.8% weak, −21% text, 4/500 gold lost; stage 1 (100 q, $0.88): 86 → 76/100 → **rejected**; allocation by type: flat at stage 0 (500); cap curve 80k 86 / 40k 84 (ns) / 24k 80 → **défaut 40 000 chars adopté** (29 Dec); MMR + outcome salience from the homonym |
| Audit / plan | AUDIT.md, AUDIT_CODE.md, REMEDIATION_PLAN.md | — | dossiers en cours |

## Rules

1. Before a design or a bench run: read this index, open the linked note, name it.
2. Never rebuild by hand what a module already does (`temps::comprendre`, `preferences::extraire`).
3. A new research note (or a new result) adds or updates its line here the same day.
