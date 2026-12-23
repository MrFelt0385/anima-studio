//! ANIMA Studio — cœur.
//!
//! Règles non négociables : zéro LLM, zéro réseau, les fichiers sont la vérité
//! (journal JSONL append-only), l'index est jetable, jamais de suppression.

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod acteurs;
pub mod arbitre;
pub mod capture;
pub mod chaleur;
pub mod facts;
pub mod home;
pub mod index;
pub mod journal;
pub mod mini;
pub mod parite;
pub mod projection;
pub mod refs;
pub mod source;
pub mod sujets;
pub mod session;
pub mod sessions;
pub mod wake;

/// Types de références immuables (alphabet Crockford, 8 caractères tirés au hasard).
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