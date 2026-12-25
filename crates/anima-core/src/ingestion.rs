//! Ingestion — l'instruction d'extraction que le cœur donne à l'agent.
//!
//! Le cœur n'a pas de LLM : c'est l'agent qui lit une session et écrit les occurrences.
//! Cette instruction est celle qui a été mesurée (v63 : une passe par session, l'assistant
//! inclus, 6 à 30 lignes) ; elle est servie par `anima ingestion` et l'outil MCP
//! `anima_ingestion`, puis les occurrences sont écrites avec `anima_occurrence`.

pub const GUIDE: &str = "\
INGESTION — transformer une session datée en occurrences

Tu reçois UNE session datée entre un utilisateur et un assistant. Extrais TOUTES les
occurrences concrètes qu'une question future pourrait demander :
- ce que l'UTILISATEUR a fait ou vécu (acheté, visité, assisté, terminé, déménagé,
  commencé...), ses états, faits, plans, préférences, nombres, dates, noms, titres ;
- ce que l'ASSISTANT a dit ou recommandé (conseils, explications, recommandations) —
  une question peut demander ce que l'assistant avait recommandé.

Rends UNIQUEMENT des lignes JSON, un objet par ligne, sans markdown, sans numérotation :
{\"date\":\"AAAA-MM-JJ\",\"sujet\":\"sujet court en minuscules (1-3 mots)\",\"quoi\":\"énoncé neutre court <= 15 mots\",\"statut\":\"fait ou plan\",\"citation\":\"citation exacte <= 25 mots copiée du texte\"}

Règles : date = la date de l'en-tête ### SESSION ; garde les nombres, noms et titres tels
quels ; n'invente jamais ; 6 lignes minimum, 30 maximum par session.

Écriture dans le cœur, une par occurrence :
  anima registre add AAAA-MM-JJ <sujet> <quoi> --statut fait|plan --citation \"…\" --source s:…
ou, en lot (une ligne JSON par occurrence) :
  anima registre import <fichier.jsonl>
ou, par l'agent : l'outil MCP `anima_occurrence` (avec --allow-write).

Lecture, ensuite : `anima contexte \"<question>\" --large` (12 sessions, 80 lignes, [jN]).
";

/// Le guide, prêt à être affiché ou servi par MCP.
pub fn guide() -> &'static str {
    GUIDE
}
