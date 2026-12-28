//! ANIMA Studio — core.
//!
//! Non-negotiable rules: zero LLM, zero network, files are the truth
//! (append-only JSONL journal), the index is disposable. Nothing is ever deleted
//! except by you — and then it is written (`anima oublie` → event `efface`).

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod acteurs;
pub mod arbitre;
pub mod calendrier;
pub mod capture;
pub mod chaleur;
pub mod conversations;
pub mod docteur;
pub mod entites;
pub mod facts;
pub mod gmes;
pub mod home;
pub mod import;
pub mod index;
pub mod ingestion;
pub mod janus;
pub mod journal;
pub mod lecture;
pub mod liens;
pub mod mini;
pub mod oubli;
pub mod parite;
pub mod preferences;
pub mod projection;
pub mod refs;
pub mod registre;
pub mod reponse;
pub mod reve;
pub mod sante;
pub mod session;
pub mod sessions;
pub mod source;
pub mod sujets;
pub mod temps;
pub mod vecteurs;
pub mod veille;
pub mod wake;

/// Immutable reference types (Crockford alphabet, 8 characters drawn at random).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefKind {
    Fait,        // F-
    Decision,    // D-
    Observation, // O-
    Session,     // S-
    Entite,      // N-
    Source,      // R-
    Evenement,   // E-
    Acteur,      // A-
}

impl RefKind {
    pub fn prefix(self) -> char {
        match self {
            RefKind::Fait => 'F',
            RefKind::Decision => 'D',
            RefKind::Observation => 'O',
            RefKind::Session => 'S',
            RefKind::Entite => 'N',
            RefKind::Source => 'R',
            RefKind::Evenement => 'E',
            RefKind::Acteur => 'A',
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prefix_letters() {
        assert_eq!(RefKind::Fait.prefix(), 'F');
        assert_eq!(RefKind::Acteur.prefix(), 'A');
    }
}
