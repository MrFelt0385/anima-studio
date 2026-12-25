# Dogfood — one full session

`sh scripts/dogfood.sh` runs a complete session against a throw-away home (`ANIMA_HOME`,
removed at exit) with the release binary. Nothing touches the real memory. It covers:
write a fact, supersede it (the chain), rebuild the index, search, `why`, `dossier`,
`wake`, `export`, and the MCP server through a real stdio client (`scripts/mcp_smoke.py`).

Output (25/12/2026, binary `0.1.0-alpha.2`):

```
== home: $ANIMA_HOME (temporary)
== 1. two facts, the second supersedes the first
fait F-HFESYDPW créé
fait F-4QEF1PWT créé (supplante F-HFESYDPW)
== 2. search
- F-HFESYDPW [etabli] demo — Le cockpit tourne sur le port 3001
- F-4QEF1PWT [etabli] demo — Le cockpit tourne sur le port 3002
== 3. why (the chain, oldest -> newest)
F-HFESYDPW — « Le cockpit tourne sur le port 3001 »
sujet : demo · type : fait · statut : supplantee · preuve : établi
valide du 2026-12-25 [j20812] · valide jusqu'au 2026-12-25
acteur : A-2 · source : s:dogfood
supplanté par : F-4QEF1PWT
journal : 2 événement(s) lié(s)
  - E-JBWCKZA6 fait_cree 2026-12-25T17:50:21+01:00 [A-2]
  - E-FQMS2YKN fait_supplante 2026-12-25T17:50:21+01:00 [A-2]
== 4. dossier (living facts)
## demo — 1 fait(s) vivant(s)
- [2026-12-25, J-0 j20812] Le cockpit tourne sur le port 3002 [F-4QEF1PWT]
   ⟵ remplace [2026-12-25 j20812] Le cockpit tourne sur le port 3001 [F-HFESYDPW]

== 5. wake
— 198 tokens (budget 450), 1 fait(s) référencé(s)
Aujourd'hui : 2026-12-25 (les [J-N] comptent en jours avant aujourd'hui ; pour un écart de dates : compte en jours, puis convertis en semaines (÷7) ou en mois (÷30)).
## THEME — SUJETS ACTIFS
- demo : J-0 · 1 faits · Le cockpit tourne sur le port 3002 [F-4QEF1PWT]
## LE LEVIER — REPÈRES DE TEMPS
- demo : dernier 2026-12-25 (J-0, j20812) · ⟵ « Le cockpit tourne sur le port 3001 » (2026-12-25) · premier 2026-12-25 « Le cockpit tourne sur le port 3002 » [F-4QEF1PWT] · 1 faits
## VOIX FINE — DERNIERS FAITS
- [2026-12-25] (J-0, j20812) Le cockpit tourne sur le port 3002 [F-4QEF1PWT]
## PROTOCOLE — DEUX PASSES
1) Écris le TABLEAU DE PREUVES : une ligne par mention — date | citation | valeur | statut.
2) Réponds du tableau : compte les lignes, la date la plus récente gagne, écart = j2 − j1.
== 6. export
2 facts
== 7. MCP smoke
PASS initialize — {'name': 'anima-studio', 'version': '0.1.0-alpha.1'}
PASS capabilities.tools
PASS tools/list — anima_wake,anima_dossier,anima_search,anima_why
PASS anima_fact gated
PASS anima_wake — 794 chars
PASS anima_dossier
PASS anima_search — - F-HFESYDPW [etabli] demo — Le cockpit tourne sur le port 3001
PASS anima_why unknown ref is an error
PASS unknown tool is an error
9/9 checks passed
== dogfood OK
```

Notes from the session:
- the supplanted fact stays in the journal and still comes back in `search` (by design: the
  journal never erases); `dossier`, `wake` and `why` mark the status so the reader sees which
  claim is current;
- `why` works on a question (`cockpit port`) even without an index: it falls back to a scan
  of the facts;
- the MCP server passes 9/9 checks from a plain JSON-RPC client — the same handshake
  Claude Code / Cursor send (`initialize`, `notifications/initialized`, `tools/list`,
  `tools/call`).
