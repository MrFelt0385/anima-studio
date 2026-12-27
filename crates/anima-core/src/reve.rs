//! Le rêve — la passe de consolidation hors ligne.
//!
//! Elle ne juge pas seule : elle **propose**. Le journal reste la vérité, rien ne
//! s'écrit sans accord (`anima reve --appliquer <id>`).
//!
//! Le plan reprend le diagnostic du docteur (doublons exacts, périmés, contestés,
//! orphelins, échéances) et y ajoute ce que la santé ne voit pas : les **quasi-doublons**
//! — deux faits vivants du même sujet dont les mots porteurs se recouvrent (Jaccard
//! ≥ 0,6) — proposés en fusion, le plus récent gardé.

use crate::docteur::{diagnostiquer, Ordonnance, Soin};
use crate::facts::Facts;
use crate::sujets::Sujet;
use std::collections::HashSet;

/// Mots porteurs d'un texte : 4 lettres et plus, minuscules.
fn porteurs(t: &str) -> HashSet<String> {
    t.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4)
        .map(|w| w.to_string())
        .collect()
}

/// Similarité de Jaccard entre deux ensembles de mots.
fn jaccard(a: &HashSet<String>, b: &HashSet<String>) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let inter = a.intersection(b).count() as f64;
    let union = a.union(b).count() as f64;
    inter / union
}

fn court(t: &str, n: usize) -> String {
    let s: String = t.chars().take(n).collect();
    if t.chars().count() > n {
        format!("{s}…")
    } else {
        s
    }
}

/// Seuil de recouvrement au-dessus duquel deux faits du même sujet sont un quasi-doublon.
pub const SEUIL_QUASI: f64 = 0.6;

/// Le plan de consolidation : les ordonnances du diagnostic, plus les quasi-doublons.
pub fn plan(facts: &Facts, sujets: &[Sujet], today: &str) -> Vec<Ordonnance> {
    let s = crate::sante::rapport(facts, sujets, today, 30);
    let mut os = diagnostiquer(&s, facts, sujets, today);
    let mut n = os.len();
    let deja: HashSet<(String, String)> = s
        .doublons
        .iter()
        .flat_map(|(a, b)| [(a.clone(), b.clone()), (b.clone(), a.clone())])
        .collect();
    let vivants = facts.vivants();
    for i in 0..vivants.len() {
        for j in (i + 1)..vivants.len() {
            let (a, b) = (vivants[i], vivants[j]);
            if a.sujet != b.sujet {
                continue;
            }
            if deja.contains(&(a.id.clone(), b.id.clone())) {
                continue;
            }
            let (ma, mb) = (porteurs(&a.texte), porteurs(&b.texte));
            if ma.len() < 3 || mb.len() < 3 {
                continue;
            }
            let sim = jaccard(&ma, &mb);
            if sim < SEUIL_QUASI {
                continue;
            }
            // on garde le plus récent (à date égale, le premier cité)
            let (garde, ancien) = if b.valide_du > a.valide_du {
                (b, a)
            } else {
                (a, b)
            };
            n += 1;
            os.push(Ordonnance {
                id: format!("O{n}"),
                genre: "quasi-doublon".into(),
                constat: format!(
                    "{} ≈ {} — recouvrement {:.0} % — « {} »",
                    ancien.id,
                    garde.id,
                    sim * 100.0,
                    court(&garde.texte, 70)
                ),
                soin: Soin::Fusionner {
                    garde: garde.id.clone(),
                    ancien: ancien.id.clone(),
                },
            });
        }
    }
    os
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::{NewFact, Preuve};
    use crate::journal::Journal;

    fn journal_vide(tag: &str) -> (Journal, std::path::PathBuf) {
        let d = std::env::temp_dir().join(format!(
            "anima-reve-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        (Journal::in_home(&d), d)
    }

    #[test]
    fn le_reve_propose_le_quasi_doublon_et_garde_le_plus_recent() {
        let (j, _d) = journal_vide("quasi");
        for (t, v) in [
            ("Le vélo Barnabé dort dans l'atelier", "2026-12-20"),
            (
                "Le vélo Barnabé dort dans l'atelier rouge, près du garage",
                "2026-12-24",
            ),
        ] {
            crate::arbitre::soumettre(
                &j,
                &NewFact {
                    sujet: "velo".into(),
                    texte: t.into(),
                    preuve: Preuve::Rapporte,
                    source: "s:t".into(),
                    valide_du: v.into(),
                    ..Default::default()
                },
            )
            .unwrap();
        }
        let facts = Facts::from_events(&j.read_all().unwrap());
        let os = plan(&facts, &[], "2026-12-25");
        let q: Vec<_> = os.iter().filter(|o| o.genre == "quasi-doublon").collect();
        assert!(!q.is_empty(), "un quasi-doublon est proposé : {os:?}");
        match &q[0].soin {
            Soin::Fusionner { garde, ancien } => {
                assert_eq!(facts.get(garde).unwrap().valide_du, "2026-12-24");
                assert_eq!(facts.get(ancien).unwrap().valide_du, "2026-12-20");
            }
            autre => panic!("attendu Fusionner, reçu {autre:?}"),
        }
    }

    #[test]
    fn deux_faits_du_meme_sujet_mais_differents_ne_sont_pas_proposes() {
        let (j, _d) = journal_vide("distincts");
        for t in [
            "Le vélo Barnabé dort dans l'atelier près du mur",
            "Les clés de l'atelier sont chez la voisine Marie-Noëlle",
        ] {
            crate::arbitre::soumettre(
                &j,
                &NewFact {
                    sujet: "velo".into(),
                    texte: t.into(),
                    preuve: Preuve::Rapporte,
                    source: "s:t".into(),
                    valide_du: "2026-12-20".into(),
                    ..Default::default()
                },
            )
            .unwrap();
        }
        let facts = Facts::from_events(&j.read_all().unwrap());
        let os = plan(&facts, &[], "2026-12-25");
        assert!(
            os.iter().all(|o| o.genre != "quasi-doublon"),
            "rien de proposé : {os:?}"
        );
    }
}
