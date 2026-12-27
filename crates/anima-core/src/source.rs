//! `R-` sources: follow a reference back to the original message (state.db, read-only)
//! and the `verifier` feedback loop (the bundle doesn't know → the store answers, otherwise the absence
//! is recorded and dated).

use crate::capture::mots;
use crate::sujets;
use rusqlite::{Connection, OpenFlags};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Finds Hermes' message database (argument, env, then profiles).
pub fn trouver_state_db(explicit: &str) -> Option<PathBuf> {
    if !explicit.is_empty() && Path::new(explicit).exists() {
        return Some(PathBuf::from(explicit));
    }
    if let Ok(p) = std::env::var("HERMES_STATE_DB") {
        if !p.is_empty() && Path::new(&p).exists() {
            return Some(PathBuf::from(p));
        }
    }
    let home = std::env::var("HOME").ok()?;
    let profs = Path::new(&home).join(".hermes").join("profiles");
    let mut cands: Vec<PathBuf> = std::fs::read_dir(profs)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path().join("state.db"))
        .filter(|p| p.exists())
        .collect();
    cands.sort();
    cands.into_iter().next()
}

/// Last `[s:…]` reference in a note's journal (and its needle).
fn derniere_ref(body: &str) -> Option<String> {
    for l in body.lines().rev() {
        if let Some(i) = l.rfind("[s:") {
            let rest = &l[i + 1..];
            if let Some(j) = rest.find(']') {
                return Some(rest[..j].to_string());
            }
        }
    }
    None
}

/// cmd_source: arg = « s:<session>/m:<id> » · « m:<id> » · « s:<session> » · or a topic.
pub fn cmd_source(db: &Path, sujets_dir: &Path, arg: &str, needle: &str) -> Result<String, String> {
    let arg = arg.trim();
    if arg.is_empty() {
        return Err("source : référence attendue".into());
    }
    let mut rref = arg.to_string();
    let aiguille = needle.trim().to_string();
    if !arg.contains(':') {
        let Some(path) = sujets::trouver_fichier(sujets_dir, arg) else {
            return Ok(format!(
                "aucune référence pour « {arg} » (les lignes captées portent [s:…])"
            ));
        };
        let note = sujets::lire_note(&path)?;
        match derniere_ref(&note.body) {
            Some(r) => rref = r,
            None => {
                return Ok(format!(
                    "aucune référence pour « {arg} » (les lignes captées portent [s:…])"
                ))
            }
        }
    }
    // parse « s:<sess>/m:<id> » or « m:<id> »
    let mut sess = String::new();
    let mut mid: Option<i64> = None;
    if let Some(rest) = rref.strip_prefix("s:") {
        sess = rest.split('/').next().unwrap_or("").to_string();
    }
    if let Some(i) = rref.find("/m:") {
        if let Ok(n) = rref[i + 3..].parse::<i64>() {
            mid = Some(n);
        }
    } else if let Some(rest) = rref.strip_prefix("m:") {
        if let Ok(n) = rest.parse::<i64>() {
            mid = Some(n);
        }
    }
    if mid.is_none() && sess.is_empty() {
        return Ok(format!("référence incomplète : {rref}"));
    }
    let cx = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| e.to_string())?;
    let sql_cols = "SELECT id, session_id, role, COALESCE(content, ''), CAST(timestamp AS TEXT) FROM messages ";
    let mut lines: Vec<String> = Vec::new();
    let mut extraire =
        |row: &rusqlite::Row<'_>| -> rusqlite::Result<(i64, String, String, String, String)> {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        };
    if let Some(m) = mid {
        let mut st = cx
            .prepare(&format!("{sql_cols}WHERE id = ?1"))
            .map_err(|e| e.to_string())?;
        if let Ok(row) = st.query_row([m], &mut extraire) {
            lines.push(format_row(&row));
        }
    } else if !aiguille.is_empty() {
        let mut st = cx
            .prepare(&format!("{sql_cols}WHERE session_id = ?1 AND role = 'assistant' AND content LIKE ?2 ORDER BY id DESC LIMIT 1"))
            .map_err(|e| e.to_string())?;
        let like = format!("%{}%", aiguille.chars().take(48).collect::<String>());
        let params: [&dyn rusqlite::ToSql; 2] = [&sess, &like];
        if let Ok(row) = st.query_row(params, &mut extraire) {
            lines.push(format_row(&row));
        }
    } else {
        let mut st = cx
            .prepare(&format!(
                "{sql_cols}WHERE session_id = ?1 ORDER BY id DESC LIMIT 1"
            ))
            .map_err(|e| e.to_string())?;
        if let Ok(row) = st.query_row([sess.as_str()], &mut extraire) {
            lines.push(format_row(&row));
        }
    }
    if lines.is_empty() {
        Ok(format!(
            "aucun message trouvé pour {rref} (aiguille : {aiguille})"
        ))
    } else {
        Ok(lines.join("\n"))
    }
}

fn format_row(r: &(i64, String, String, String, String)) -> String {
    let (id, sess, role, content, ts) = r;
    let court: String = content.chars().take(500).collect();
    format!("[m:{id} · s:{sess} · {role} · {ts}]\n{}", court.trim())
}

/// verifier: the store answers a question, or records a dated absence.
pub fn verifier(
    sujets_dir: &Path,
    question: &str,
    sujet: &str,
    date: &str,
) -> Result<String, String> {
    let sujets = sujets::charger_sujets(sujets_dir);
    let ql = question.trim().to_lowercase();
    let ws = mots(&ql);
    let n_docs = sujets.len().max(1) as f64;
    let mut textes: Vec<(usize, String, String)> = Vec::new(); // (idx, full, body)
    for (i, s) in sujets.iter().enumerate() {
        let body = sujets::lire_note(Path::new(&s.fichier))
            .map(|n| n.body)
            .unwrap_or_default();
        let full = format!(
            "{} {} {} {} {}",
            s.title, s.cible, s.intention, s.prochain_pas, body
        )
        .to_lowercase();
        textes.push((i, full, body));
    }
    let mut idf: HashMap<String, f64> = HashMap::new();
    for w in &ws {
        let df = textes
            .iter()
            .filter(|(_, f, _)| f.contains(w.as_str()))
            .count();
        idf.insert(
            w.clone(),
            if df == 0 {
                0.0
            } else {
                (1.0 + n_docs / df as f64).ln()
            },
        );
    }
    let mut hits: Vec<(f64, usize, Vec<String>)> = Vec::new();
    for (i, full, body) in &textes {
        let mut sc = 0.0;
        for w in &ws {
            let c = full.matches(w.as_str()).count();
            if c > 0 {
                sc += (c.min(4) as f64) * *idf.get(w).unwrap_or(&0.0);
            }
        }
        if !ql.is_empty() && sujets[*i].title.to_lowercase().contains(&ql) {
            sc += 3.0;
        }
        if sc < 2.0 {
            continue;
        }
        let mut lignes: Vec<(usize, String)> = Vec::new();
        for l in body.lines() {
            let s = l.trim();
            if s.chars().count() < 18 || s.starts_with('#') {
                continue;
            }
            let n = ws
                .iter()
                .filter(|w| s.to_lowercase().contains(w.as_str()))
                .count();
            if n > 0 {
                lignes.push((n, s.to_string()));
            }
        }
        lignes.sort_by(|a, b| b.0.cmp(&a.0));
        hits.push((sc, *i, lignes.into_iter().take(3).map(|(_, s)| s).collect()));
    }
    hits.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    if hits.is_empty() {
        // absence on the requested topic, otherwise the hottest one (most recent last_touch)
        let cible = if !sujet.trim().is_empty() {
            sujets::trouver_fichier(sujets_dir, sujet)
                .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_string()))
                .or_else(|| sujets::get(&sujets, sujet).map(|s| s.topic.clone()))
        } else {
            sujets
                .iter()
                .max_by(|a, b| a.last_touch.cmp(&b.last_touch))
                .map(|s| s.topic.clone())
        };
        if let Some(c) = cible {
            if sujets::get(&sujets, &c).is_some() {
                let _ = sujets::absence(sujets_dir, &c, question, date);
                return Ok(format!(
                    "Absent de la mémoire au {date} : aucune trace pour « {question} ».\n  absence inscrite dans [{c}] (visible dans `anima resume {c}`)"
                ));
            }
        }
        return Ok(format!(
            "Absent de la mémoire au {date} : aucune trace pour « {question} »."
        ));
    }
    let mut out = format!(
        "VÉRIFIÉ — « {question} » : le magasin sait ({} sujet(s))\n",
        hits.len()
    );
    for (_, i, lignes) in hits.iter().take(2) {
        let s = &sujets[*i];
        let age = crate::chaleur::age_label(
            crate::chaleur::age_days(&s.last_touch, date).unwrap_or(0) as f64,
        );
        let tier = crate::chaleur::tier_of(&s.last_touch, date);
        out.push_str(&format!(
            "\n[{}] {}  ({}, {})\n",
            s.topic, s.title, tier, age
        ));
        for l in lignes {
            let court: String = l.chars().take(220).collect();
            out.push_str(&format!("   · {court}\n"));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "anima-src-{}-{}-{}",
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
    fn source_reads_message_from_sqlite() {
        let d = tmp_dir("db");
        let db = d.join("state.db");
        {
            let cx = Connection::open(&db).unwrap();
            cx.execute("CREATE TABLE messages (id INTEGER PRIMARY KEY, session_id TEXT, role TEXT, content TEXT, timestamp TEXT)", []).unwrap();
            cx.execute("INSERT INTO messages (id, session_id, role, content, timestamp) VALUES (42, 'sess-abc', 'assistant', 'Le cockpit Bf3 tourne sur le port 3001.', '2026-12-22 10:00:00')", []).unwrap();
        }
        let s = cmd_source(&db, &d, "s:sess-abc/m:42", "").unwrap();
        assert!(s.contains("[m:42 · s:sess-abc · assistant"), "{s}");
        assert!(s.contains("port 3001"));
        let s2 = cmd_source(&db, &d, "s:sess-abc", "").unwrap();
        assert!(s2.contains("port 3001"));
        let s3 = cmd_source(&db, &d, "inconnu", "").unwrap();
        assert!(s3.contains("aucune référence"));
    }

    #[test]
    fn verifier_answers_or_records_absence() {
        let d = tmp_dir("verif");
        std::fs::write(
            d.join("demo.md"),
            "---\ntopic: demo\ntitle: Démo cockpit\nstatus: actif\nlast_touch: 2026-12-22\ncible: Un cockpit fiable\n---\n\n## Journal\n\n- 2026-12-22 — Le cockpit tourne sur le port 3001 avec les widgets.\n",
        )
        .unwrap();
        let r = verifier(&d, "sur quel port tourne le cockpit ?", "", "2026-12-22").unwrap();
        assert!(r.contains("VÉRIFIÉ"), "{r}");
        assert!(r.contains("port 3001"), "{r}");
        let a = verifier(
            &d,
            "quel est le mot de passe du wifi ?",
            "demo",
            "2026-12-22",
        )
        .unwrap();
        assert!(a.contains("Absent de la mémoire au 2026-12-22"), "{a}");
        let n = sujets::lire_note(&d.join("demo.md")).unwrap();
        assert!(sujets::extract_absences(&n.body)
            .iter()
            .any(|x| x.contains("mot de passe")));
    }
}
