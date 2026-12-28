# Journal des incidents — ANIMA Studio

Trace des défauts **observés en fonctionnement réel**, pas des idées. Une entrée par incident :
symptôme observé, cause racine, correctif, ce que ça change dans la conception.

---

## 2026-12-28 — Le mini-paquet d'un sujet n'arrive pas : mauvais sujet, puis panique UTF-8

**Symptôme.** Session du 28/12, 20:33. François écrit « … quand j'aurai reçu mon nouveau Mac
mini m6 … ». Le bloc `MÉMOIRE (sujet touché)` injecté au tour suivant porte sur `bf3-app`,
pas sur un sujet qui parle du Mac mini. Au tour de 20:43 (« Tu connais déjà la date d'arrivée
du mini… »), le bloc `MÉMOIRE (sujet touché, anima-memory) :` est **vide** (seul le titre et
la règle), alors que l'état de session a bien noté `hermes-config` comme sujet touché. La date
(livraison M6 prévue 5–11 janvier 2027) n'est donc jamais remontée. L'agent l'a déclarée
« à préciser » au lieu de la chercher.

**Cause racine — deux étages.**

1. *Un seul sujet par tour + routage aveugle au journal.* `pre_llm_call` ne garde que
   `hits[0]` au-dessus de `topic_threshold` (2,0). Au message de 20:33, le match donnait
   `bf3-app: 4,91` puis `hermes-config: 2,77` : le premier, donc, a été injecté. Le score
   lexical ne lit que le « plein » du sujet (titre, cible, intention, prochain pas) — la date
   vit dans une ligne de **journal** (`hermes-config.md`, ligne du 2026-12-28) ou dans une note
   de `vault-obsidian` (2026-12-18) : invisibles pour le routage. Le sujet `ecole-dev` n'existait
   pas encore.
2. *Panique UTF-8 dans `pertinence()`.* `crates/anima-core/src/mini.rs:141` :
   `&w[..6.min(w.len())]` coupait une « racine de 6 » en **octets** sur un mot dont
   `chars().count() >= 6`. Un mot accentué dans ses 6 premiers octets (« connaître » : `î`
   aux octets 5..7) fait paniquer Rust : `byte index 6 is not a char boundary`. Le binaire
   sort en erreur ; `_anima_run` renvoyait `""` en **avalant code retour et stderr** ; le bloc
   `mini` était vide. Le plugin avait déjà enregistré `hermes-config` comme dernier sujet.

**Correctif (commit `be993e1`, poussé le 28/12 21:20).**

- racine calculée en caractères : `let racine: String = w.chars().take(6).collect();`
- test de non-régression `pertinence_ne_panique_pas_sur_un_accent_coupe` (« malgré » : 6 chars, 7 octets)
- départage par récence à score égal (la ligne la plus récente l'emporte)
- la dernière ligne du journal du sujet est toujours dans le mini-paquet : sur le message de
  20:43, la ligne du 28/12 ne finissait que 5e au score (2,0 contre 3,5) et n'aurait pas été
  servie ; sans ce point, le correctif du panique n'aurait pas suffi à voir la date
- vérifié : `anima mini hermes-config "<message du 20:43>" --budget 260` sort le paquet avec
  « 2026-12-28 — … Mac mini M6 entre le 5 et le 11 janvier ». `cargo test -p anima-core mini` : 5/5.

**Correctif côté plugin (hub Hermes, profil anima-test, 28/12 21:40).**

- jusqu'à `inject_topics_max` (3) sujets injectés par tour, tous ceux au-dessus du seuil ;
  anti-répétition : un sujet déjà servi au tour précédent n'est pas réinjecté
- journal de fonctionnement `~/.anima/runtime.log` : `wake`, `match` (hits + retenus),
  `mini_injecte` (slugs, chars), et surtout `anima_echec` (code retour + stderr du binaire) —
  l'échec qui a masqué ce bug serait apparu en clair au lieu d'un bloc vide
- testé par appel direct de `pre_llm_call` : 3 blocs servis (ecole-dev, bf3-app, hermes-config) ;
  au tour suivant, aucun (last_slugs)

**Leçons pour la conception.**

- Ne jamais trancher une chaîne par un index d'octets en Rust : `chars()` (`RUST.md`/clippy le rappellent).
- Un sous-processus qui échoue doit laisser une trace (code + stderr) ; `return ""` silencieux = trou de diagnostic.
- Un tour « sujet touché » avec un mini vide n'est pas un cas normal : le log doit le montrer.
- Le routage ne voit que le « plein » du sujet : un mot qui ne vit que dans le journal ne route pas.
  → voir la proposition « routage et journaux » ci-dessous.

### Proposition — routage qui ignore les journaux

1. **Ancres explicites (recommandé d'abord).** Le frontmatter porte déjà `ancres:` (lues par
   `parite.rs::constellation`). Aujourd'hui la constellation n'est consultée **qu'en secours**
   quand le score lexical est nul (`pre_llm_call` : `if not candidats and inject_on_anchor`).
   Changement : l'union lexical + ancres à chaque tour, l'ancre donne un bonus au score.
   Puis enrichir les ancres du sujet avec les entités qui le désignent dans les faits
   (ex. `hermes-config` : ajouter « Mac mini M6 », « livraison »). Coût : zéro moteur, éditorial.
2. **Journal indexé avec un poids faible (BM25F).** Ajouter les lignes `- 20xx` du sujet au
   match avec un poids réduit (0,5) et une normalisation par longueur (BM25, déjà l'idf du
   match). Ça ramène le sujet qui contient le mot sans qu'on ait à maintenir d'ancre — mais
   un sujet à gros journal remonte plus facilement. À mesurer sur les cas `hermes-config`, `vault-obsidian`.
3. **Entités multi-mots.** « Mac mini M6 » est une entité ; « mini » seul est ambigu (mini = petit).
   Détecter les groupes de mots à majuscule/chiffre et les pondérer plus fort serait la version
   générale de (1). Plus coûteux à régler — à garder pour plus tard.

Priorité : (1) tout de suite, (2) une fois que le banc peut le chiffrer.

**Mis en œuvre le 28/12 au soir.**

1. *Ancres* : le plugin calcule la constellation **à chaque tour** et place ses sujets en tête des
   candidats, avant les hits lexicaux (union, max 3). `hermes-config` a reçu les ancres `Mac mini M6`
   et `Mac mini` dans son frontmatter. Vérifié : message « … nouveau Mac mini m6 … » → candidats
   `hermes-config, ecole-dev, bf3-app` ; le paquet `hermes-config` porte la ligne du 28/12 (la date).
2. *Journal pondéré* : `mini.rs::match_topics` ajoute aux mots du « plein » ceux des lignes de
   journal, poids `POIDS_JOURNAL = 0.5`, BM25 (k1 = 1,2 ; b = 0,75), idf partagé. Test unitaire
   `match_topics_voit_le_journal_avec_un_poids_faible`. Effet mesuré sur le message du 20:43 :
   `hermes-config` passe de 5,9 à 10,8, mais `ecole-dev` (14,9) et `anima-reflexion` (11,0) passent
   devant — le journal fait remonter les sujets à gros journaux : poids à surveiller (0,5 pour l'instant).
3. *Multi-sujets* : `inject_topics_max = 3`, anti-répétition par `last_slugs` (state du plugin).
   Testé : 3 blocs servis, 0 au tour suivant.
4. *Log* : `~/.anima/runtime.log` — `wake`, `match` (hits, ancres, retenus), `mini_injecte`,
   `anima_echec` (code retour + stderr), `anima_exception`.
