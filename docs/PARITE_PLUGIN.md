# Parité du plugin anima-memory — inventaire (22/12/2026)

Généré depuis `__init__.py` + `memory_logic.py` du plugin (profil anima-test).
Rappel : le plugin reste branché sur `mem.py` jusqu'à ce que la colonne « état » ne contienne plus de « à faire ».

## Fonctions de `mem` appelées par le plugin (22)

| fonction | côté Rust | état |
|---|---|---|
| `mem._facts_mod` | Facts (Rust) | couvert |
| `mem.age_days` | chaleur::age_days | couvert |
| `mem.age_label` | chaleur::age_label | couvert |
| `mem.cmd_absence` | sujets::absence | couvert |
| `mem.cmd_brief` | anima brief | partiel — sans agenda d'échéances |
| `mem.cmd_decide` | anima fait new --type decision | couvert |
| `mem.cmd_echeance` | sujets::echeance | couvert |
| `mem.cmd_fait` | anima fait new (arbitre) | couvert |
| `mem.cmd_find` | anima search | partiel — pas de classement méta |
| `mem.cmd_hot` | chaleur::chaleur_sujet + CLI hot | couvert |
| `mem.cmd_next` | sujets::next | couvert |
| `mem.cmd_resume` | anima resume <sujet> | couvert (lecture) |
| `mem.cmd_source` | source::cmd_source (state.db, lecture seule) | couvert |
| `mem.cmd_tiers` | chaleur::tier_of + CLI tiers | couvert |
| `mem.cmd_touch` | sujets::touch | couvert |
| `mem.cmd_verifier` | source::verifier | couvert |
| `mem.cmd_wake` | anima wake / wake::build_sujets | couvert |
| `mem.find_topic` | sujets::get | couvert |
| `mem.load_all` | sujets::charger_sujets | couvert (lecture frontmatter) |
| `mem.py` | — | n/a |
| `mem.record_recall` | — | à faire (rappel/dormance) |
| `mem.topics` | sujets::charger_sujets | couvert |

## Fonctions de `memory_logic` (44)

| fonction | côté Rust | état |
|---|---|---|
| `_capitalise` | — | hors périmètre v1 |
| `_clause_pert` | — | hors périmètre v1 |
| `_content_words` | — | hors périmètre v1 |
| `_coupe_phrase` | — | hors périmètre v1 |
| `_journal_relevance` | — | hors périmètre v1 |
| `_ligne_condensee` | — | hors périmètre v1 |
| `_norm_sentence` | — | hors périmètre v1 |
| `_obs_cut` | — | hors périmètre v1 |
| `_topic_index` | — | hors périmètre v1 |
| `_topic_name_words` | — | hors périmètre v1 |
| `_voisins_liens` | — | hors périmètre v1 |
| `add` | — | hors périmètre v1 |
| `affinite` | — | hors périmètre v1 |
| `affinites` | — | à faire |
| `build` | — | hors périmètre v1 |
| `constellation` | — | à faire (liens inter-sujets) |
| `decision_lines` | — | à faire |
| `ecarte` | — | hors périmètre v1 |
| `echeances_dues` | — | à faire |
| `emotion_label` | — | à faire |
| `etat_extrait` | — | à faire |
| `extract_assertions` | capture::extract_assertions | couvert |
| `get_last_topic` | session::get_last_topic | couvert |
| `has_secret` | capture::a_secret | couvert |
| `levier` | — | hors périmètre v1 |
| `liens_inter_sujets` | — | à faire |
| `list_sessions` | sessions::charger_sessions | couvert |
| `match_topics` | mini::match_topics | couvert (IDF) |
| `match_topics_gated` | mini::match_topics_gated | couvert (seuil) |
| `micro_rappel` | mini::micro_rappel | couvert |
| `obs_format` | — | à faire |
| `observation_session` | session::observation_session | couvert |
| `observations_bloc` | session.rs (bloc Observations) | couvert |
| `response_uses_topic` | — | à faire |
| `route_capture` | capture::route_capture | couvert |
| `session_note_block` | session.rs | couvert |
| `sessions_dir` | sessions::charger_sessions | couvert |
| `set_last_topic` | session::set_last_topic | couvert |
| `supersede_target` | arbitre (contradiction_recente) | partiel |
| `topic_mini_packet` | mini::mini_paquet | simplifié (sans saillance/liens) |
| `topics` | — | hors périmètre v1 |
| `total` | — | hors périmètre v1 |
| `voyant` | chaleur::voyant (sans cible_etat/sous-cibles) | partiel |
| `words` | capture::mots | couvert |

## Prochaines étapes pour basculer

1. Écritures des notes de sujet (lecture seule aujourd'hui) : `touch`, `next`, `echeance`, `absence` — modifier le frontmatter sans toucher au corps humain.
2. État par session : `get_last_topic` / `set_last_topic`, mini-paquet du tour (`topic_mini_packet`, `micro_rappel`).
3. Source `[]` (références `R-`) pour `cmd_source` / `cmd_verifier`.
4. Paliers/chaleur : `cmd_hot`, `cmd_tiers`, `age_days`, `age_label`, `voyant`.
5. Alors seulement : shim `anima` à la place de `mem` (même API) + rejouer la porte 1 (3 sessions neuves).

## Mise à jour 23/12/2026 — ce qui reste vraiment en Python

Le plugin Hermès est chargé par le gateway comme module Python (`register(ctx)` → hooks) :
il ne peut pas être un binaire Rust. Ce qui est visable, c'est **coquille Python minimale +
toute la logique en Rust**. État vérifié dans le code :

Déjà en Rust (appelé par le plugin ou prêt) : `wake`, `brief`, `verifier`, `source`,
`echeances_dues` (chaleur.rs), `voyant`, `match_topics`, `match_topics_gated`, `micro_rappel`,
`mini_paquet` (mini.rs), `observation_session`, `set_last_topic`, `get_last_topic` (session.rs),
`extract_assertions`, `route_capture`, `a_secret` (capture.rs), `sujets`, `search`.

Encore appelé en Python depuis `__init__.py` (memory_logic.py) :
- `constellation` (2 appels) + `emotion_label` (heuristique, aucun modèle)
- `response_uses_topic` (1)
- `decision_lines` (1)
- `_coupe_phrase` (1)
- `topic_mini_packet` (fallback si `anima mini` échoue ; `mini_paquet` Rust est simplifié)
- `supersede_target` (partiel)

Mesure du coût : un appel CLI `anima` = 5,5 ms (`last`) à 14,8 ms (`rappel` avec vault) → la
vitesse n'est pas un enjeu (l'appel LLM dure des secondes). Le gain du port complet =
**une seule source de vérité** (plus de règle dupliquée Python/Rust), pas la performance.

Ordre proposé : porter ces 6 fonctions en Rust (une commande CLI chacune), brancher le plugin
dessus, supprimer `memory_logic.py`, puis rejouer la porte 1 (3 sessions neuves).

## 23/12/2026 — parité TERMINÉE (commit aee2116)

`memory_logic.py` retiré du profil anima-test (renommé `.bak-2026-12-23`) ; tout passe par le
binaire `anima` :

- `anima plugin decisions <texte>` → JSON des décisions explicites ;
- `anima plugin constellation <texte> --vault V` → JSON (slug, coeur, charge, indice, coeur_coupe) ;
- `anima plugin usage <slug> <reponse> --vault V` → `1`/`0` (utilité du sujet) ;
- `anima plugin match <texte> [--seuil] --vault V` → JSON (score, slug) ;
- `anima plugin echeances --horizon N --vault V` → JSON (slug, title, echeance, nxt, days) ;
- `anima plugin capture <texte> --vault V` → JSON (slug, via, secret, assertions) ;
- `anima plugin supersede <slug> <texte>` → JSON (mode, id) ;
- `anima plugin note-block <budget> <texte>` → bloc de réinjection de la note ;
- `anima session note <etat.json> <Sessions> --json` → (path, texte, lignes, chars, wrote).

Tests : 76 tests `anima-core` (dont 5 nouveaux dans `parite.rs`). Essai réel des hooks du
plugin (faux ctx) : réveil, mini-paquet sur mention, constellation par ancre, décision —
tous OK sans `memory_logic.py`. Reste : rejouer la porte 1 (3 sessions neuves).
