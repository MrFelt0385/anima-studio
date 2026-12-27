# Preferences — the notion, the research, what ANIMA takes (27 Dec 2026)

Une préférence n'est pas un fait : c'est une **évaluation orientée** — « j'aime », « je
déteste », « je préfère X à Y » — qui peut **changer**, **dépendre d'un contexte**, et qui
est tantôt **dite** (stated), tantôt **montrée** (revealed). Ce document rassemble ce que la
recherche dit, puis ce que notre extracteur déterministe en prend.

## 1. What a preference is

- **Philosophie** (Stanford Encyclopedia of Philosophy, *Preferences*, 2006) : le mot
  couvre trois choses distinctes — une **évaluation comparative** (X vaut mieux que Y),
  une **priorisation** (ranger des options), un **favori** (aimer). Une préférence n'est donc
  pas seulement un goût : c'est aussi un ordre.
- **Économie** (Samuelson 1938 ; *Revealed preference*) : opposition entre **stated**
  (ce que la personne déclare, en réponse à une question) et **revealed** (ce que ses choix
  et répétitions montrent, sans qu'elle le dise). Les deux peuvent diverger.
- **Entre soi** : une préférence est une évaluation qui porte sur un objet (ce que l'on
  aime), ou sur une manière (comment on aime que les choses soient faites). La seconde —
  le style, le format — est celle qui compte le plus pour un assistant.

## 2. What the agent-memory research keeps (2026)

- **VARS — User Preference Modeling for Conversational LLM Agents** (arXiv 2603.20939) :
  une carte de préférence est un quadruplet **`note` · `condition` · `action` · `is_global`**
  — « *when presenting calculations* (condition) → *omit extra phrases* (action) », et le
  drapeau `is_global` dit si elle s'applique partout ou seulement sous condition. Deux
  échelles : un vecteur **long terme** (préférences stables, entre sessions) et un
  **court terme** (adaptation dans la session). Le gain principal est l'efficacité de
  l'interaction, pas la justesse brute.
  → À prendre : la **condition** et le drapeau **global / contextuel**.
- **PAMU — Preference-Aware Memory Update** (OpenReview, `aG2EsikgYl`) : l'utilisateur est
  **non stationnaire** ; une préférence dérive. Le changement est détecté par la
  divergence entre moyenne glissante (court terme) et EMA (long terme) avant de mettre à
  jour la mémoire. Sans détection, l'agent s'appuie sur du périmé.
  → À prendre : **la préférence est datée et remplaçable** ; une nouvelle déclaration
  explicite remplace l'ancienne, une simple fluctuation ne l'efface pas.
- **MEM-PROBE — Stability–Plasticity Tradeoffs** (arXiv 2609.30558) : six sondes par
  comportement — *valeur actuelle*, *valeur précédente*, *détection du changement*,
  *source*, *conflit*, *organisation temporelle*. Le constat le plus net : pour tous les
  systèmes mesurés, la justesse sur la **source** est bien inférieure à celle sur la
  valeur actuelle.
  → À prendre : **la provenance (session, phrase, date) fait partie de la préférence**.
- **Iter-Chat — Enhancing the Preference Extractor in Multi-turn Dialogues** (arXiv
  2508.01739) : la préférence se met à jour par **opérations atomiques** — « Actually… » →
  modifier ; « Instead of X… » → remplacer ; « Don't care about… » → supprimer ; priorité
  au tour courant sur l'état historique ; valeurs catégorielles *vs* texte libre.
  → À prendre : repérer les **marques de changement** comme des mises à jour, pas comme un
  goût de plus.
- **LongMemEval** (arXiv 2410.10813) : le type *single-session-preference* demande ce que
  l'utilisateur a dit préférer dans une session — c'est le type que notre moteur note le
  plus faible côté preference (63,3 % puis 70,0 % sur nos runs), derrière le multi-session.

## 3. What our extractor lacked (before 27 Dec, after the first version)

1. **la comparaison** — « plutôt que », « au lieu de », « mieux que », *instead of*,
   *rather than* ;
2. **la négation complète** — « je ne aime plus », « je n'aime plus », « j'aime pas » (la
   forme relâchée « j'aime pas » échappait à « je n'aime pas »), « je hais », « je ne peux
   pas supporter », *i do not like*, *i can not stand* ;
3. **l'habitude** — « toujours », « jamais », « d'habitude », « en général », *i usually*,
   *i always*, *i never* : une préférence **révélée**, pas dite sur le moment ;
4. **le changement** — « désormais », « maintenant », « à partir de maintenant »,
   « je préfère maintenant », *from now on*, *now i prefer*, *i no longer* ;
5. **la condition** — « je préfère quand… », « je préfère si… », *i prefer when*, *i'd rather
   when* : une carte `condition → action` (VARS) ;
6. **le style d'interaction** — « évite de », « ne me dis pas », « sois bref » : des
   préférences *méta* qui ne contiennent pas « je préfère » ;
7. **la nature** de la préférence n'était pas dite : une ligne « aime » et une ligne
   « changement » de même date se lisaient pareil.

## 4. What ANIMA takes (27 Dec, deterministic)

- `preferences::MARQUES` : table `marque → nature`, français et anglais, accents pliés,
  bornes de mots. Natures : **aime**, **deteste**, **habitude**, **changement**,
  **condition**. Les marques les plus longues passent avant les plus courtes (« je n'aime
  pas » avant « j'aime », « je préfère quand » avant « je préfère »).
- `Preference` porte `date`, `session`, `texte` (la phrase entière, condition comprise),
  `marque`, **`nature`** — et rien de plus : la provenance reste la référence de la
  session.
- Les préférences restent **dérivées** (aucune écriture, comme l'index d'entités) et
  **datées** : deux phrases contraires ne s'écrasent pas, la plus récente est servie
  d'abord (le protocole deux passes lit les dates).
- `anima preferences` affiche la nature à côté de la marque.

## 5. Not taken, and why

- **Vecteurs appris, EMA, gating** (VARS, PAMU) : il faut un modèle entraîné et une
  mise à jour en ligne — ANIMA reste journal-first, sans LLM.
- **Slots catégoriels fermés** (hôtel = prix / type / étoiles, Iter-Chat) : nos domaines
  sont ouverts ; une phrase garde son texte.
- **Le style d'interaction** n'est repéré qu'en marques explicites ; juger « sois bref »
  sans marque demande un lecteur, pas un motif.
- **La préférence révélée** (répétition d'un choix dans plusieurs sessions) : demandée
  plus tard, comme un comptage que l'index d'entités sait déjà porter.

## Sources

- Stanford Encyclopedia of Philosophy — *Preferences* — https://plato.stanford.edu/entries/preferences/
- Revealed preference — https://en.wikipedia.org/wiki/Revealed_preference
- VARS — arXiv 2603.20939 — https://arxiv.org/html/2603.20939v1
- PAMU — Preference-Aware Memory Update for Long-Term LLM Agents — https://openreview.net/pdf?id=aG2EsikgYl
- MEM-PROBE — arXiv 2609.30558 — https://arxiv.org/pdf/2609.30558
- Iter-Chat — arXiv 2508.01739 — https://arxiv.org/pdf/2508.01739v1
- LongMemEval — arXiv 2410.10813 — https://arxiv.org/html/2410.10813v2
