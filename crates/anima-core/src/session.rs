//! Session note (observations): written deterministically from the session state.
//!
//! Port of `observation_session` (anima-memory plugin): ≤ 12 lines outside frontmatter,
//! ≤ 1,500 characters, idempotent (same `S-<date>-<6 key>.md` file for the session).

use crate::facts::{Facts, Statut};
use crate::sujets::Sujet;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SessionState {
    #[serde(default)]
    pub sid: String,
    #[serde(default)]
    pub first_ts: i64,
    #[serde(default)]
    pub touched: BTreeMap<String, i64>,
    #[serde(default)]
    pub facts_captured: Vec<String>,
    #[serde(default)]
    pub decisions: Vec<String>,
    #[serde(default)]
    pub ums: Vec<String>,
    #[serde(default)]
    pub last_slug: String,
}

#[derive(Clone, Debug)]
pub struct NoteSession {
    pub path: String,
    pub texte: String,
    pub lignes: usize,
    pub chars: usize,
    pub wrote: bool,
}

fn coupe(s: &str, max: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= max {
        return s;
    }
    let t: String = s.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", t.trim_end())
}

pub fn observation_session(
    st: &Facts,
    sujets_vault: &[Sujet],
    etat: &SessionState,
    dir: &Path,
) -> Result<NoteSession, String> {
    let dt = chrono::DateTime::from_timestamp(etat.first_ts, 0)
        .unwrap_or_else(chrono::Utc::now)
        .with_timezone(&chrono::Local);
    let date_s = dt.format("%Y-%m-%d").to_string();
    let id_s = format!("S-{}", dt.format("%Y%m%d-%H%M"));

    let mut touched: Vec<(&String, &i64)> = etat.touched.iter().collect();
    touched.sort_by(|a, b| b.1.cmp(a.1));
    let mut sujets: Vec<String> = touched.iter().take(4).map(|(k, _)| (*k).clone()).collect();
    let mut last_slug = etat.last_slug.clone();
    if last_slug.is_empty() {
        last_slug = touched
            .first()
            .map(|(k, _)| (*k).clone())
            .unwrap_or_default();
    }
    if !last_slug.is_empty() && !sujets.contains(&last_slug) {
        sujets.push(last_slug.clone());
    }
    let t_last: Option<&Sujet> = sujets_vault.iter().find(|s| s.topic == last_slug);
    let nxt_last = t_last
        .map(|s| coupe(&s.prochain_pas, 90))
        .unwrap_or_default();

    let mut fact_lines: Vec<String> = Vec::new();
    let start = etat.facts_captured.len().saturating_sub(6);
    for fid in &etat.facts_captured[start..] {
        if let Some(f) = st.get(fid) {
            if f.statut != Statut::Vive {
                continue;
            }
            fact_lines.push(format!(
                "- 🔴 Fait [{}] : {} ({})",
                f.sujet,
                coupe(&f.texte, 108),
                fid
            ));
        }
    }
    if fact_lines.len() > 3 {
        fact_lines = fact_lines[fact_lines.len() - 3..].to_vec();
    }

    let mut dec_lines: Vec<String> = Vec::new();
    let dstart = etat.decisions.len().saturating_sub(4);
    for d in &etat.decisions[dstart..] {
        let d = d.split_whitespace().collect::<Vec<_>>().join(" ");
        if !d.is_empty() {
            dec_lines.push(format!("- 🔴 Décision : {}", coupe(&d, 108)));
        }
    }
    if dec_lines.len() > 2 {
        dec_lines = dec_lines[dec_lines.len() - 2..].to_vec();
    }

    let mut sujet_lines: Vec<String> = Vec::new();
    if !last_slug.is_empty() {
        let stt = t_last.map(|s| s.status.clone()).unwrap_or_default();
        sujet_lines.push(format!(
            "- 🟡 Sujet : {} — {}{}",
            last_slug,
            if stt.is_empty() {
                "état inconnu".to_string()
            } else {
                stt
            },
            if nxt_last.is_empty() {
                String::new()
            } else {
                format!(" · {nxt_last}")
            }
        ));
    }

    let ustart = etat.ums.len().saturating_sub(3);
    let ums: Vec<String> = etat.ums[ustart..]
        .iter()
        .map(|u| u.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|u| !u.is_empty())
        .collect();
    let mut q_lines: Vec<String> = Vec::new();
    for u in ums.iter().rev() {
        if u.chars().count() > 8 && (u.ends_with('?') || u.ends_with(" ?")) {
            q_lines.push(format!("- 🟢 Question ouverte : {}", coupe(u, 108)));
            break;
        }
    }

    let mut obs: Vec<String> = fact_lines;
    obs.extend(dec_lines);
    obs.extend(sujet_lines);
    obs.extend(q_lines);
    if obs.len() > 7 {
        obs.truncate(7);
    }
    if obs.is_empty() {
        obs = vec!["- 🟢 Rien de marquant (échanges courants).".to_string()];
    }

    let tache = if !last_slug.is_empty() {
        format!(
            "{} — {}{}",
            last_slug,
            t_last
                .map(|s| if s.status.is_empty() {
                    "?"
                } else {
                    &s.status[..]
                })
                .unwrap_or("?"),
            if nxt_last.is_empty() {
                String::new()
            } else {
                format!(" · prochain pas : {nxt_last}")
            }
        )
    } else {
        "aucun sujet activé".to_string()
    };
    let mut reprise = ums
        .last()
        .map(|u| coupe(u, 160))
        .unwrap_or_else(|| "aucune demande".to_string());
    if !nxt_last.is_empty() {
        reprise = format!("{reprise} → {nxt_last}");
    }

    let build = |obs: &[String], tache_s: &str, reprise_s: &str| -> String {
        format!(
            "---\ntype: session\nid: {id_s}\ndate: {date_s}\nsession: {sid}\nsujets: [{sk}]\nstatus: brut\n---\n\n## Observations\n{obs}\n## Tâche en cours\n{tache_s}\n## Reprise suggérée\n{reprise_s}\n",
            sid = etat.sid,
            sk = sujets.iter().take(4).cloned().collect::<Vec<_>>().join(", "),
            obs = obs.join("\n"),
        )
    };

    let mut texte = build(&obs, &tache, &reprise);
    // Hard constraints: ≤ 12 lines outside frontmatter, ≤ 1,500 characters.
    let corps = texte.splitn(3, "---\n").nth(2).unwrap_or("").to_string();
    if corps.lines().count() > 12 {
        obs.truncate(9);
        texte = build(&obs, &coupe(&tache, 80), &coupe(&reprise, 110));
    }
    while texte.chars().count() > 1500 && obs.len() > 1 {
        obs.pop();
        texte = build(&obs, &coupe(&tache, 60), &coupe(&reprise, 80));
    }
    if texte.chars().count() > 1500 {
        let t: String = texte.chars().take(1499).collect();
        texte = format!("{}\n", t.trim_end());
    }

    let suffixe: String = if etat.sid.is_empty() {
        "ses000".to_string()
    } else {
        etat.sid
            .chars()
            .rev()
            .take(6)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    };
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("S-{date_s}-{suffixe}.md"));
    let old = std::fs::read_to_string(&path).ok();
    let wrote = old.as_deref() != Some(texte.as_str());
    if wrote {
        let tmp = path.with_extension("md.tmp");
        std::fs::write(&tmp, &texte).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    }
    Ok(NoteSession {
        path: path.to_string_lossy().to_string(),
        lignes: texte.lines().count(),
        chars: texte.chars().count(),
        texte,
        wrote,
    })
}

/// Lightweight per-session state (file `session_state.json` in `~/.anima`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EtatsSession {
    #[serde(default)]
    pub sessions: BTreeMap<String, SessionMemo>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SessionMemo {
    #[serde(default)]
    pub last: String,
    #[serde(default)]
    pub touched: BTreeMap<String, i64>,
}

fn chemin_etats(home: &Path) -> std::path::PathBuf {
    home.join("session_state.json")
}

pub fn charger_etats(home: &Path) -> EtatsSession {
    std::fs::read_to_string(chemin_etats(home))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn ecrire_etats(home: &Path, etats: &EtatsSession) -> Result<(), String> {
    std::fs::create_dir_all(home).map_err(|e| e.to_string())?;
    let s = serde_json::to_string_pretty(etats).map_err(|e| e.to_string())?;
    let tmp = chemin_etats(home).with_extension("json.tmp");
    std::fs::write(&tmp, s).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, chemin_etats(home)).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn set_last_topic(home: &Path, session_id: &str, slug: &str) -> Result<(), String> {
    let mut e = charger_etats(home);
    let s = e.sessions.entry(session_id.to_string()).or_default();
    s.last = slug.to_string();
    ecrire_etats(home, &e)
}

pub fn get_last_topic(home: &Path, session_id: &str) -> String {
    charger_etats(home)
        .sessions
        .get(session_id)
        .map(|s| s.last.clone())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::{create, Facts, NewFact};
    use crate::journal::Journal;

    fn tmp_dir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!(
            "anima-sess-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn note_is_written_and_idempotent() {
        let d = tmp_dir("note");
        let j = Journal::in_home(&d.join("home"));
        let n = NewFact {
            sujet: "demo".into(),
            texte: "Le déploiement est fixé au 15 janvier 2027.".into(),
            source: "s:1".into(),
            ..Default::default()
        };
        let (id, _) = create(&j, &n).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let sujets = vec![Sujet {
            topic: "demo".into(),
            status: "actif".into(),
            prochain_pas: "Préparer la mise en production".into(),
            ..Default::default()
        }];
        let mut touched = BTreeMap::new();
        touched.insert("demo".to_string(), 10);
        let etat = SessionState {
            sid: "abc123def456".into(),
            first_ts: 1_766_450_000,
            touched,
            facts_captured: vec![id.clone()],
            decisions: vec!["On garde le 15 janvier.".into()],
            ums: vec!["On continue sur le déploiement ?".into()],
            last_slug: "demo".into(),
        };
        let n1 = observation_session(&st, &sujets, &etat, &d.join("Sessions")).unwrap();
        assert!(n1.wrote);
        assert!(n1.texte.contains("type: session"));
        assert!(n1.texte.contains(&id), "{}", n1.texte);
        assert!(n1.texte.contains("Décision"));
        assert!(n1.texte.contains("Question ouverte"));
        assert!(n1.texte.contains("prochain pas : Préparer"));
        assert!(n1.chars <= 1500);
        let n2 = observation_session(&st, &sujets, &etat, &d.join("Sessions")).unwrap();
        assert!(!n2.wrote);
        assert_eq!(n1.texte, n2.texte);
    }

    #[test]
    fn last_topic_per_session_persists() {
        let d = tmp_dir("last");
        assert_eq!(get_last_topic(&d, "sess-a"), "");
        set_last_topic(&d, "sess-a", "bf3-app").unwrap();
        set_last_topic(&d, "sess-b", "chronolex").unwrap();
        assert_eq!(get_last_topic(&d, "sess-a"), "bf3-app");
        assert_eq!(get_last_topic(&d, "sess-b"), "chronolex");
        set_last_topic(&d, "sess-a", "anima-memoire").unwrap();
        assert_eq!(get_last_topic(&d, "sess-a"), "anima-memoire");
    }

    #[test]
    fn supplanted_fact_not_in_note() {
        let d = tmp_dir("supp");
        let j = Journal::in_home(&d.join("home"));
        let n = NewFact {
            sujet: "demo".into(),
            texte: "Le déploiement est fixé au 15 janvier 2027.".into(),
            source: "s:1".into(),
            ..Default::default()
        };
        let (id1, _) = create(&j, &n).unwrap();
        let n2 = NewFact {
            sujet: "demo".into(),
            texte: "Le déploiement est reporté au 22 janvier 2027.".into(),
            source: "s:2".into(),
            remplace: id1.clone(),
            ..Default::default()
        };
        create(&j, &n2).unwrap();
        let st = Facts::from_events(&j.read_all().unwrap());
        let etat = SessionState {
            sid: "abcdef".into(),
            first_ts: 1_766_450_000,
            facts_captured: vec![id1.clone()],
            ..Default::default()
        };
        let n = observation_session(&st, &[], &etat, &d.join("Sessions")).unwrap();
        assert!(!n.texte.contains(&id1));
        assert!(n.texte.contains("Rien de marquant"));
    }
}
