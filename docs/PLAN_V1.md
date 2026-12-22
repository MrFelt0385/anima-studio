# ANIMA Studio — plan de construction de la v1

**22 décembre 2026 — cahier v1.1.** Ce plan applique les décisions de la porte 3 (§22) et les réponses aux questions d'architecture (§23). Il définit l'ordre de construction, les modules et les critères de « fini » de chaque étape.

## 1. Dépôt et arborescence

- Dépôt public : `github.com/MrFelt0385/anima-studio` (licence MIT) — créé localement dans `~/Projects/anima-studio`.
- Workspace Rust (cargo) :

```
anima-studio/
  Cargo.toml                 # workspace
  crates/anima-core/         # bibliothèque : journal, références, faits, wake, arbitre, lint,
                             #   compteur, acteurs, index — zéro LLM, zéro réseau
  crates/anima-cli/          # binaire `anima` (façade de mem)
  crates/anima-bench/        # bancs (LongMemEval oracle, banc privé, Q14, Q15, acteurs)
  apps/studio/               # app Tauri : src-tauri/ (Rust) + interface (vue système)
  docs/                      # cahier, schéma, décisions (ADR)
  tests/                     # jeux d'intégration
```

- Données utilisateur : `~/.anima/` → `journal.jsonl` (canonique), `index.sqlite` (jetable), `acteurs.json`, `capture.log`. Le vault Obsidian ne porte que la **projection lisible** (`Hermes/Memory/…`).
- Compteur de tokens : `max(1, len(txt) // 4)` (même formule que `mem.est_tokens`, française).
- « Zéro LLM dans le cœur » : aucun appel réseau ni modèle dans `anima-core` ; les bancs, eux, appellent le lecteur (deepseek) comme aujourd'hui.

## 2. Ordre de construction et critères de fini

### Étape 0 — Squelette
- Workspace, licence MIT, README, `.gitignore`, `cargo test` vert, `anima --version`.
- **Fini** : le dépôt compile et les tests passent.

### Étape 1 — Journal JSONL et références (le socle)
- `Event { ref: E-…, seq, ts (ISO 8601 avec fuseau), kind, acteur, objet, source, sujet, payload, prev, hash }` — append-only, chaîne de hachage (`chain.py` comme référence).
- Référence `TYPE-XXXXXXXX` : 8 caractères base32 Crockford, tirés au hasard, unicité vérifiée et registre (jamais réutilisés) ; types `F` fait, `D` décision, `O` observation, `S` session, `N` entité, `R` source, `E` événement, `A` acteur.
- Horodatage `connu_le`, `valide_du`, `valide_jusqu_a`, `seq`.
- Provenance `source: {ref: S-…#m12, de: A-…, citation}` ou `{ref: R-…, passage}` ; empreinte SHA-256 distincte de la référence (dédup).
- Commandes : `anima journal add`, `anima journal verify`, `anima ref <REF>` (fiche complète : type, texte, date, validité, provenance, statut, remplace/remplace_par, sujet, événements liés).
- **Fini** : `anima journal verify` vert ; `anima ref F-…` rend la fiche ; références existantes (`F-…` hex) acceptées telles quelles.

### Étape 2 — Faits temporels, preuve et index
- Faits : `ref, texte, sujet, entites[], valide_du, valide_jusqu_a, connu_le, vu, source, remplace, remplace_par, statut (vive|supplante|dormant|ecarte), preuve (demontre|etabli|rapporte|conteste), contestation[], reserves[], type (fait|recit), origine, empreinte`.
- Opérations : créer, supplanter, écarter, dormir — jamais supprimer (tombstones). Dédup par empreinte.
- Requêtes : `vrai au <date>`, `appris le <date>` ; un fait supplanté n'est jamais servi comme vrai.
- Index SQLite dérivé (FTS5) reconstructible : `anima index rebuild` ≤ 2 s pour 12 sujets / ~1 000 notes.
- Lint : unicité, résolution complète, immuabilité, 0 anomalie.
- **Fini** : les 21 tests de `test_faits.py` rejoués en Rust ; 0 fait supplanté servi comme vrai ; lint 0 anomalie.

### Étape 3 — Wake LIGHT (THEME + LEVIER + VOIX)
- Compose le wake (≤ 450 t) : chaque fait porte sa référence (Q11 A) ; niveau, date, source et origines indépendantes visibles (Q14 A).
- Juge S/M/L déterministe : usage réel (0-2) + complexité-fragilité (0-2) → L si ≥ 4, M si ≥ 2, sinon S ; paliers S 450 / M 550 / L 700 t, cadre 4 lignes, expiration 30 j.
- **Fini** : wake ≤ 450 t ; latence < 50 ms ; rejoue l'ablation : LIGHT ≈ FULL (86,5 % sur LongMemEval oracle 500) ; classes ChronoLex S · Bf3 L · Généalogie M.

### Étape 4 — Écriture protégée (L1, L2, L3)
- **L1 arbitre** avant écriture : contrôle séparé — cible existante, date cohérente, contradiction avec un fait plus récent, support présent ; refus motivé, journalisé et compté.
- **L2 lint des références mortes** : cible supprimée/supplantée signalée « référence morte », jamais servie comme valide.
- **L3 compteur d'écritures manquées** : candidats / écrits / non routés motivés ; écart inexpliqué = 0.
- **Fini** : banc Q15 rejoué — arbitre 8/8, références mortes 12/12 (contre 0/12 sans), compteur écart 0.

### Étape 5 — Acteurs et attribution (P1–P5)
- `acteurs.json` (`A-1` François humain toutes autorités, `A-2` Hermès anima-test, `A-3` sous-agent éphémère hors registre, `A-4` crons/veille, `A-5` autres bots) ; champs `de`, `pour_le_compte_de`, `acteurs[]` ; provenance `{ref, message, de, citation}`.
- Autorité : seules les cibles et intentions de `A-1` font autorité ; le lint signale toute cible sans auteur `A-1`.
- Recherche et vues par acteur (« parlé par », « écrit par », « décidé par »).
- **Fini** : banc acteurs rejoué — A 12/12 ; 0 cible sans `A-1` ; coût ≤ 3 t par mention, 0 en mono-acteur.

### Étape 6 — CLI `anima`, façade de `mem`, capture Hermès
- Sous-commandes : `wake`, `pull`, `ref`, `search`, `fait`, `acteurs`, `lint`, `index`, `sessions`, `export`, `bench` ; `mem` reste en dessous.
- Brancher le plugin Hermès `anima-memory` sur le journal JSONL (adaptateur) ; capture et note de session inchangées (R1 : originaux intacts).
- **Fini** : selftest 15/15, épreuve 64/64, porte 1 rejouée (3 sessions, 10/10, 0 secret) ; `anima` couvre ce que faisait `mem`.

### Étape 7 — Projection Markdown du vault
- Notes de sujets, sessions, MOC régénérées depuis le journal ; seules les sections générées sont réécrites ; originaux intacts (hash avant/après).
- **Fini** : hash identique après lecture ; la projection reconstruit les mêmes notes ; Obsidian les lit sans l'app.

### Étape 8 — Application Tauri
- D'abord **3 directions visuelles** (concept → 3 directions → critique, veille du 22/12), puis une choisie.
- Écrans : wake, fiche de fait (preuve, contestation, réserves), chronologie, acteurs, échéances ; lecture seule via l'API du cœur.
- Mouvement : cinq gestes (appui, feuilles, toasts, transitions directionnelles, drag 1:1), un seul « feel » (soft pour ANIMA), trois règles (partir à 70 %, jamais d'ease-in sur un appui, aucun mouvement sans cause).
- **Fini** : l'app lit le vrai journal ; latence correcte sur l'écran 65" ; aucune fenêtre bloquante.

### Étape 9 — Publication
- README, VISION en avant, licence MIT, ORCID 0009-0000-1482-3137, tag v1.0, DOI Zenodo ; dépôt public `anima-studio` ; tout est publié (méthodes et mémoire Jung incluses).

## 3. Points de vigilance

- Ne pas toucher le profil de production `prompt-engineer` : la bascule se fait après tests, sur `anima-test`.
- Compatibilité des références existantes (`F-…` hexadécimales acceptées).
- Jamais de suppression : tombstones, supplantation, écartement, dormance.
- Token compté avec la formule française (`len/4`) et vérifié sur chaque wake.
- Chaque étape a son banc : on n'avance pas sans chiffre.
