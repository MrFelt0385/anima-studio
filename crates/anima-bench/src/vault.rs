//! Harness du vault : **extract → rebuild → measure**, en une commande.
//!
//! - **extract** : chaque note `.md` du dossier (frontmatter minimal : `title`, `tags`, `created`).
//! - **rebuild** : un home ANIMA jetable, un fait par note soumis par l'arbitre
//!   (`source = s:vault/<chemin>`), puis les lignes du contexte relues depuis le journal.
//! - **measure** : N questions tirées au pas fixe, `bm25` du contexte → la note gold est-elle
//!   dans le top k ? Aucun modèle, aucun réseau : c'est gratuit et reproductible.
//!
//! La question est soit le titre de la note (`--question titre`, défaut), soit ses mots de
//! contenu (`--question corps` : les 8 mots les plus longs du corps, sans le titre).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anima_core::arbitre::{soumettre_en_lot, Issue};
use anima_core::facts::{NewFact, Preuve, TypeFait};
use anima_core::journal::Journal;
use anima_core::lecture::{bm25, lignes};

#[derive(Debug, Clone)]
pub struct Note {
    pub chemin: String,
    pub sujet: String,
    pub titre: String,
    pub texte: String,
    pub tags: Vec<String>,
    pub date: String,
}

fn fichiers_md(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            let nom = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
            if nom.starts_with('.') {
                continue;
            }
            if p.is_dir() {
                fichiers_md(&p, out);
            } else if p.extension().map(|x| x == "md").unwrap_or(false) {
                out.push(p);
            }
        }
    }
}

/// Frontmatter YAML minimal : les lignes `cle: valeur` avant le second `---`.
fn frontmatter(t: &str) -> (BTreeMap<String, String>, &str) {
    let mut map = BTreeMap::new();
    if let Some(reste) = t.strip_prefix("---\n") {
        if let Some(i) = reste.find("\n---\n") {
            for l in reste[..i].lines() {
                if let Some(j) = l.find(':') {
                    let k = l[..j].trim().to_string();
                    let v = l[j + 1..]
                        .trim()
                        .trim_matches('"')
                        .trim_matches('\'')
                        .to_string();
                    map.insert(k, v);
                }
            }
            return (map, &reste[i + 5..]);
        }
    }
    (map, t)
}

fn tags_de(v: &str) -> Vec<String> {
    v.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|x| x.trim().trim_matches('"').trim_matches('\'').to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

fn mots_de(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .map(|w| w.to_lowercase())
        .filter(|w| w.len() >= 4)
        .collect()
}

pub fn lire_notes(dir: &Path) -> Vec<Note> {
    let mut fichiers = Vec::new();
    fichiers_md(dir, &mut fichiers);
    fichiers.sort();
    let today = anima_core::facts::today();
    let mut out = Vec::new();
    for p in fichiers {
        let brut = match std::fs::read_to_string(&p) {
            Ok(b) => b,
            Err(_) => continue,
        };
        let (fm, corps) = frontmatter(&brut);
        let titre = fm
            .get("title")
            .cloned()
            .filter(|x| !x.is_empty())
            .or_else(|| {
                corps
                    .lines()
                    .find(|l| l.starts_with("# "))
                    .map(|l| l.trim_start_matches("# ").trim().to_string())
            })
            .unwrap_or_else(|| {
                p.file_stem()
                    .and_then(|x| x.to_str())
                    .unwrap_or("")
                    .to_string()
            });
        let texte = corps.trim().to_string();
        if texte.is_empty() || titre.is_empty() {
            continue;
        }
        let chemin = p
            .strip_prefix(dir)
            .unwrap_or(&p)
            .to_string_lossy()
            .to_string();
        let sujet = p
            .parent()
            .and_then(|x| x.strip_prefix(dir).ok())
            .map(|x| x.to_string_lossy().to_string())
            .filter(|x| !x.is_empty())
            .unwrap_or_else(|| "racine".to_string());
        let date = fm
            .get("created")
            .or_else(|| fm.get("last_touch"))
            .or_else(|| fm.get("date"))
            .cloned()
            .filter(|d| d.len() >= 10)
            .map(|d| d[..10].to_string())
            .unwrap_or_else(|| today.clone());
        let tags = fm.get("tags").map(|v| tags_de(v)).unwrap_or_default();
        out.push(Note {
            chemin,
            sujet,
            titre,
            texte,
            tags,
            date,
        });
    }
    out
}

/// Exécute le harness sur `dir`. Renvoie (recall par k, nb de questions, nb de notes, résumé texte).
pub fn run_vault(
    dir: &Path,
    limit: Option<usize>,
    ks: &[usize],
    mode: &str,
) -> Result<(BTreeMap<usize, f64>, usize, usize, String), String> {
    let t0 = std::time::Instant::now();
    let notes = lire_notes(dir);
    let t_notes = t0.elapsed();
    if notes.is_empty() {
        return Err(format!("aucune note .md sous {}", dir.display()));
    }
    let n_notes = notes.len();

    // ---------- rebuild : home ANIMA jetable, un fait par note ----------
    let h = std::env::temp_dir().join(format!("anima-bench-vault-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&h);
    std::fs::create_dir_all(&h).map_err(|e| format!("home temporaire : {e}"))?;
    let j = Journal::in_home(&h);
    let mut ids: Vec<Option<String>> = Vec::with_capacity(n_notes);
    let mut n_cree = 0usize;
    let mut n_deja = 0usize;
    let mut refus: Vec<String> = Vec::new();
    // Un seul journal en mémoire : chaque fait est jugé sur le tampon, pas sur le disque.
    let mut tampon: Vec<anima_core::journal::Event> = Vec::new();
    let mut cache = anima_core::arbitre::CacheTokens::new();
    for n in &notes {
        let nf = NewFact {
            sujet: if n.sujet == "racine" {
                "vault".to_string()
            } else {
                n.sujet.clone()
            },
            texte: format!("{} — {}", n.titre, n.texte),
            valide_du: n.date.clone(),
            preuve: Preuve::Etabli,
            r#type: TypeFait::Fait,
            source: format!("s:vault/{}", n.chemin),
            tags: n.tags.clone(),
            acteur: "A-1".to_string(),
            vu: true,
            ..Default::default()
        };
        let id = match soumettre_en_lot(&j, &nf, &mut tampon, &mut cache) {
            Ok(Issue::Cree(id)) => {
                n_cree += 1;
                Some(id)
            }
            Ok(Issue::DejaPresent(id)) => {
                n_deja += 1;
                Some(id)
            }
            Ok(Issue::Refuse(r)) => {
                refus.push(r);
                None
            }
            Err(e) => {
                refus.push(e);
                None
            }
        };
        ids.push(id);
    }
    let t_rebuild = t0.elapsed();

    let evs = j.read_all().map_err(|e| format!("journal : {e}"))?;
    let ls = lignes(&evs);
    // position de la ligne de chaque note dans `ls` (par le repere = id du fait)
    let positions: Vec<Option<usize>> = ids
        .iter()
        .map(|id| match id {
            Some(i) => ls.iter().position(|l| &l.repere == i),
            None => None,
        })
        .collect();
    let n_faits = ls.len();

    // ---------- measure : échantillon au pas fixe ----------
    let n_q = limit.unwrap_or(100).min(n_notes);
    let pas = (n_notes / n_q.max(1)).max(1);
    let mut questions: Vec<(usize, String)> = Vec::new();
    let mut i = 0usize;
    while i < n_notes && questions.len() < n_q {
        if positions[i].is_some() {
            let q = if mode == "corps" {
                let mut m = mots_de(&notes[i].texte);
                m.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));
                m.dedup();
                m.truncate(8);
                m.join(" ")
            } else {
                notes[i].titre.clone()
            };
            if !q.trim().is_empty() {
                questions.push((i, q));
            }
        }
        i += pas;
    }
    let maxk = ks.iter().copied().max().unwrap_or(9);
    let mut hits: BTreeMap<usize, usize> = ks.iter().map(|k| (*k, 0usize)).collect();
    for (ni, q) in &questions {
        let Some(gold) = positions[*ni] else {
            continue;
        };
        let rang = bm25(&ls, q, maxk).iter().position(|x| *x == gold);
        if let Some(r) = rang {
            for k in ks.iter() {
                if r < *k {
                    if let Some(h) = hits.get_mut(k) {
                        *h += 1;
                    }
                }
            }
        }
    }
    let nq = questions.len().max(1);
    let recall: BTreeMap<usize, f64> = hits
        .iter()
        .map(|(k, v)| (*k, *v as f64 / nq as f64))
        .collect();

    // ---------- une ligne de résumé + nettoyage ----------
    let duree = t0.elapsed().as_secs_f64();
    let mut resume = format!(
        "extract {} note(s) en {:.2}s · rebuild {} fait(s) (créés {}, déjà {}, refusés {}) en {:.2}s · measure {} question(s) en {:.2}s · mode {}",
        n_notes,
        t_notes.as_secs_f64(),
        n_faits,
        n_cree,
        n_deja,
        refus.len(),
        (t_rebuild.saturating_sub(t_notes)).as_secs_f64(),
        questions.len(),
        duree - t_rebuild.as_secs_f64(),
        mode
    );
    if let Some(r) = refus.first() {
        resume.push_str(&format!(" · 1er refus : {r}"));
    }
    // le home jetable (le temps du bench seulement)
    if std::env::var("ANIMA_BENCH_GARDER").is_err() {
        let _ = std::fs::remove_dir_all(&h);
    }
    Ok((recall, questions.len(), n_notes, resume))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_extrait_reconstruit_et_mesure() {
        let d = std::env::temp_dir().join(format!("anima-bench-vault-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sujets")).unwrap();
        std::fs::write(
            d.join("sujets/velo.md"),
            "---\ntitle: Le vélo de Barnabé\ncreated: 2026-01-10\ntags: [velo, atelier]\n---\n\nLe vélo de randonnée s'appelle Barnabé ; l'antivol dort dans le tiroir bleu de l'atelier.\n",
        )
        .unwrap();
        std::fs::write(
            d.join("sujets/ruisseau.md"),
            "---\ntitle: Le ruisseau Clair-Ruisseau\ncreated: 2026-02-03\ntags: [meteo]\n---\n\nLe ruisseau derrière la maison s'appelle Clair-Ruisseau et gèle dès la mi-novembre.\n",
        )
        .unwrap();
        let notes = lire_notes(&d);
        assert_eq!(notes.len(), 2);
        assert!(notes
            .iter()
            .any(|n| n.titre == "Le vélo de Barnabé" && n.tags.contains(&"atelier".to_string())));
        assert!(notes.iter().all(|n| n.sujet == "sujets"));

        let (recall, nq, nn, resume) = run_vault(&d, Some(2), &[1, 2], "titre").unwrap();
        assert_eq!(nn, 2);
        assert_eq!(nq, 2);
        assert!(resume.contains("rebuild 2 fait(s)"), "{resume}");
        assert!(recall[&1] >= 0.5, "{recall:?}");
        assert!(recall[&2] >= 0.5, "{recall:?}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
