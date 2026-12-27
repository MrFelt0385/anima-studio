//! Topics (vault notes `2-Chantiers/*.md`): frontmatter read-only.
//! The human note stays the truth of the topic (target, next step, intention); the projection
//! and the wake read it without ever modifying it.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sujet {
    pub topic: String,
    pub title: String,
    pub status: String,
    pub horizon: String,
    pub domaine: String,
    pub last_touch: String,
    pub prochain_pas: String,
    pub cible: String,
    pub intention: String,
    pub echeance: String,
    pub chaud: String,
    #[serde(default)]
    pub sous_cibles: Vec<String>,
    pub fichier: String,
}

fn nettoie(v: &str) -> String {
    let s = v.trim();
    let s = s.trim_matches('"').trim_matches('\'');
    s.trim().to_string()
}

/// Minimal YAML frontmatter: `key: value` between the first pair of `---`.
pub fn lire_frontmatter(txt: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut lignes = txt.lines();
    match lignes.next() {
        Some(l) if l.trim() == "---" => {}
        _ => return out,
    }
    for l in lignes {
        if l.trim() == "---" {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            let k = k.trim();
            if !k.is_empty() && !k.starts_with('#') {
                out.push((k.to_string(), nettoie(v)));
            }
        }
    }
    out
}

fn champ(fm: &[(String, String)], k: &str) -> String {
    fm.iter()
        .find(|(a, _)| a == k)
        .map(|(_, v)| v.clone())
        .unwrap_or_default()
}

/// Loads the topics of a directory (`2-Chantiers`): .md files that carry a `topic`.
pub fn charger_sujets(dir: &Path) -> Vec<Sujet> {
    let mut out: Vec<Sujet> = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("md") {
            continue;
        }
        let Ok(txt) = std::fs::read_to_string(&p) else {
            continue;
        };
        let fm = lire_frontmatter(&txt);
        let topic = champ(&fm, "topic");
        if topic.is_empty() {
            continue;
        }
        out.push(Sujet {
            topic,
            title: champ(&fm, "title"),
            status: champ(&fm, "status"),
            horizon: champ(&fm, "horizon"),
            domaine: champ(&fm, "domaine"),
            last_touch: champ(&fm, "last_touch"),
            prochain_pas: champ(&fm, "prochain_pas"),
            cible: champ(&fm, "cible"),
            intention: champ(&fm, "intention"),
            echeance: champ(&fm, "echeance"),
            chaud: champ(&fm, "chaud"),
            sous_cibles: {
                let brut = champ(&fm, "sous_cibles");
                brut.trim_start_matches('[')
                    .trim_end_matches(']')
                    .split(',')
                    .map(|s| s.trim().trim_matches(|c| c == '"' || c == '\'').to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            },
            fichier: p.to_string_lossy().to_string(),
        });
    }
    out.sort_by(|a, b| a.topic.cmp(&b.topic));
    out
}

// ---------------------------------------------------------------------------
// Topic note writes (touch, next, echeance) — the frontmatter + the
// generated sections, never the rest of the human body.
// ---------------------------------------------------------------------------

/// Lines of the « Absences » section (memory of the « vérifié, aucune trace » entries).
pub fn extract_absences(body: &str) -> Vec<String> {
    let lignes: Vec<&str> = body.lines().collect();
    let Some((deb, fin)) =
        bornes_section(&lignes, "Absences").or_else(|| bornes_section(&lignes, "Absence"))
    else {
        return Vec::new();
    };
    lignes[deb + 1..fin]
        .iter()
        .map(|l| l.trim())
        .filter(|l| l.starts_with("- "))
        .map(|l| l[2..].trim().to_string())
        .collect()
}

fn ajouter_absence(body: &str, line: &str) -> String {
    let lignes: Vec<&str> = body.lines().collect();
    if let Some((deb, fin)) =
        bornes_section(&lignes, "Absences").or_else(|| bornes_section(&lignes, "Absence"))
    {
        let mut out: Vec<String> = lignes[..fin].iter().map(|s| s.to_string()).collect();
        // drop the trailing empty lines of the block, then append the new line
        while out.len() > deb + 1 && out.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
            out.pop();
        }
        out.push(line.to_string());
        if fin < lignes.len() {
            out.push(String::new());
            out.extend(lignes[fin..].iter().map(|s| s.to_string()));
        }
        out.join("\n") + "\n"
    } else {
        format!("{}\n\n## Absences\n{line}\n", body.trim_end())
    }
}

/// absence: records a dated « vérifié, aucune trace » line in the Absences section.
pub fn absence(dir: &Path, q: &str, question: &str, date: &str) -> Result<String, String> {
    let path = trouver_fichier(dir, q).ok_or_else(|| format!("sujet introuvable : « {q} »"))?;
    let mut n = lire_note(&path)?;
    let question: String = question.trim().chars().take(160).collect();
    if question.is_empty() {
        return Err("absence : question vide".to_string());
    }
    let ql = question.to_lowercase();
    for a in extract_absences(&n.body) {
        if a.to_lowercase().contains(&ql) {
            let d: String = a.chars().take(10).collect();
            return Ok(format!("✓ absence déjà inscrite ({d})"));
        }
    }
    let line = format!("- {date} — vérifié, aucune trace : {question}");
    n.body = ajouter_absence(&n.body, &line);
    set_meta(&mut n.meta, "last_touch", date);
    ecrire_note(&path, &n)?;
    Ok(format!("✓ absence datée enregistrée ({date})"))
}

pub fn yaml_value(v: &str) -> String {
    let s = v;
    if s.is_empty()
        || s.starts_with('[')
        || s.starts_with('{')
        || s.starts_with('"')
        || s.starts_with('\'')
    {
        return s.to_string();
    }
    let first = s.chars().next().unwrap_or(' ');
    if "-?:,[]{}#&*!|>'%@`".contains(first) || s.contains(": ") || s.contains(" #") {
        return format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    }
    s.to_string()
}

#[derive(Clone, Debug, Default)]
pub struct Note {
    pub meta: Vec<(String, String)>,
    pub body: String,
}

pub fn lire_note(f: &Path) -> Result<Note, String> {
    let txt = std::fs::read_to_string(f).map_err(|e| e.to_string())?;
    let mut lignes: Vec<&str> = txt.lines().collect();
    let mut n = Note::default();
    if lignes.first().map(|l| l.trim()) != Some("---") {
        n.body = txt;
        return Ok(n);
    }
    let mut fin = None;
    for (i, l) in lignes.iter().enumerate().skip(1) {
        if l.trim() == "---" {
            fin = Some(i);
            break;
        }
    }
    let Some(fin) = fin else {
        n.body = txt;
        return Ok(n);
    };
    for l in &lignes[1..fin] {
        if let Some((k, v)) = l.split_once(':') {
            if !k.trim().is_empty() && !k.trim().starts_with('#') {
                n.meta.push((k.trim().to_string(), nettoie(v)));
            }
        }
    }
    n.body = lignes
        .drain(fin + 1..)
        .collect::<Vec<_>>()
        .join("\n")
        .trim_start_matches('\n')
        .to_string();
    if !n.body.ends_with('\n') && !n.body.is_empty() {
        n.body.push('\n');
    }
    Ok(n)
}

pub fn ecrire_note(f: &Path, n: &Note) -> Result<(), String> {
    let mut out = String::from("---\n");
    for (k, v) in &n.meta {
        out.push_str(&format!("{k}: {}\n", yaml_value(v)));
    }
    out.push_str("---\n\n");
    out.push_str(n.body.trim_start_matches('\n'));
    if !out.ends_with('\n') {
        out.push('\n');
    }
    let tmp = f.with_extension("md.tmp");
    std::fs::write(&tmp, &out).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, f).map_err(|e| e.to_string())?;
    Ok(())
}

fn set_meta(meta: &mut Vec<(String, String)>, k: &str, v: &str) {
    if let Some(e) = meta.iter_mut().find(|(a, _)| a == k) {
        e.1 = v.to_string();
    } else {
        meta.push((k.to_string(), v.to_string()));
    }
}

/// A topic's file (exact topic, otherwise title/slug containing q).
pub fn trouver_fichier(dir: &Path, q: &str) -> Option<std::path::PathBuf> {
    let sujets = charger_sujets(dir);
    let qn = q.trim().to_lowercase();
    if let Some(s) = sujets
        .iter()
        .find(|s| s.topic.to_lowercase() == qn || s.title.to_lowercase() == qn)
    {
        return Some(std::path::PathBuf::from(&s.fichier));
    }
    sujets
        .iter()
        .find(|s| s.topic.to_lowercase().contains(&qn) || s.title.to_lowercase().contains(&qn))
        .map(|s| std::path::PathBuf::from(&s.fichier))
}

fn est_titre(l: &str, nom: &str) -> bool {
    let t = l.trim();
    if !t.starts_with('#') {
        return false;
    }
    let sans = t.trim_start_matches('#').trim();
    sans.eq_ignore_ascii_case(nom)
}

fn bornes_section(lignes: &[&str], nom: &str) -> Option<(usize, usize)> {
    let mut deb = None;
    for (i, l) in lignes.iter().enumerate() {
        if est_titre(l, nom) {
            deb = Some(i);
            break;
        }
    }
    let deb = deb?;
    let mut fin = lignes.len();
    for (i, l) in lignes.iter().enumerate().skip(deb + 1) {
        if l.trim_start().starts_with('#') {
            fin = i;
            break;
        }
    }
    Some((deb, fin))
}

/// touch: records a contact (last_touch + a line in the Journal).
pub fn touch(
    dir: &Path,
    q: &str,
    note: &str,
    rref: &str,
    deduit: bool,
    date: &str,
) -> Result<String, String> {
    let path = trouver_fichier(dir, q).ok_or_else(|| format!("sujet introuvable : « {q} »"))?;
    let mut n = lire_note(&path)?;
    set_meta(&mut n.meta, "last_touch", date);
    if !n.body.contains("## Journal") {
        n.body = format!("{}\n\n## Journal\n", n.body.trim_end());
    }
    let mut texte = note.trim().to_string();
    if deduit && !texte.to_lowercase().starts_with('[') {
        texte = format!("[déduit] {texte}");
    }
    let suffixe = if rref.trim().is_empty() {
        String::new()
    } else {
        format!(" [{}]", rref.trim())
    };
    n.body = format!("{}\n- {date} — {texte}{suffixe}\n", n.body.trim_end());
    ecrire_note(&path, &n)?;
    Ok(format!("✓ contact enregistré ({date})"))
}

/// next: replaces the next step (« Prochain pas » section + frontmatter).
pub fn next(dir: &Path, q: &str, action: &str, date: &str) -> Result<String, String> {
    let path = trouver_fichier(dir, q).ok_or_else(|| format!("sujet introuvable : « {q} »"))?;
    let mut n = lire_note(&path)?;
    let action = action.trim();
    let sec = format!("## Prochain pas\n\n- [ ] {action}\n");
    let lignes: Vec<&str> = n.body.lines().collect();
    if let Some((deb, fin)) = bornes_section(&lignes, "Prochain pas") {
        let mut out: Vec<String> = lignes[..deb].iter().map(|s| s.to_string()).collect();
        out.push(sec.trim_end().to_string());
        if fin < lignes.len() {
            out.push(String::new());
            out.extend(lignes[fin..].iter().map(|s| s.to_string()));
        }
        n.body = out.join("\n") + "\n";
    } else if let Some((_, fin)) = bornes_section(&lignes, "État actuel") {
        let mut out: Vec<String> = lignes[..fin].iter().map(|s| s.to_string()).collect();
        if out.last().map(|l| !l.trim().is_empty()).unwrap_or(false) {
            out.push(String::new());
        }
        out.push(sec.trim_end().to_string());
        out.push(String::new());
        out.extend(lignes[fin..].iter().map(|s| s.to_string()));
        n.body = out.join("\n") + "\n";
    } else {
        n.body = format!("{sec}\n{}", n.body);
    }
    set_meta(&mut n.meta, "last_touch", date);
    set_meta(&mut n.meta, "prochain_pas", action);
    ecrire_note(&path, &n)?;
    Ok(format!(
        "✓ prochain pas = {}",
        action.chars().take(90).collect::<String>()
    ))
}

/// echeance: sets a YYYY-MM-DD date, or removes it with « - ».
pub fn echeance(dir: &Path, q: &str, date: &str) -> Result<String, String> {
    let path = trouver_fichier(dir, q).ok_or_else(|| format!("sujet introuvable : « {q} »"))?;
    let mut n = lire_note(&path)?;
    let d = date.trim();
    if d.is_empty()
        || d == "-"
        || d.eq_ignore_ascii_case("aucune")
        || d.eq_ignore_ascii_case("none")
    {
        n.meta.retain(|(k, _)| k != "echeance");
        ecrire_note(&path, &n)?;
        return Ok("échéance retirée".to_string());
    }
    let court: String = d.chars().take(10).collect();
    if chrono::NaiveDate::parse_from_str(&court, "%Y-%m-%d").is_err() {
        return Err("date attendue AAAA-MM-JJ (ou « - » pour retirer)".to_string());
    }
    set_meta(&mut n.meta, "echeance", &court);
    ecrire_note(&path, &n)?;
    Ok(format!("✓ échéance = {court}"))
}

pub fn get<'a>(sujets: &'a [Sujet], topic: &str) -> Option<&'a Sujet> {
    sujets.iter().find(|s| s.topic == topic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontmatter_parsed() {
        let txt = "---\ntopic: demo\ntitle: \"Un sujet\"\nstatus: actif\ncible: \"Une cible : précise\"\nprochain_pas: Faire ceci\n---\n\nCorps.\n";
        let fm = lire_frontmatter(txt);
        assert_eq!(champ(&fm, "topic"), "demo");
        assert_eq!(champ(&fm, "title"), "Un sujet");
        assert_eq!(champ(&fm, "cible"), "Une cible : précise");
        assert_eq!(champ(&fm, "prochain_pas"), "Faire ceci");
    }

    fn dossier_test(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!(
            "anima-suj-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("demo.md"), "---\ntopic: demo\ntitle: Démo\nstatus: actif\nlast_touch: 2026-12-20\nprochain_pas: Ancien pas\n---\n\n## État actuel\n\nUn état.\n\n## Journal\n\n- 2026-12-20 — ancien contact\n").unwrap();
        d
    }

    #[test]
    fn touch_appends_journal_and_updates_last_touch() {
        let d = dossier_test("touch");
        touch(
            &d,
            "demo",
            "Nouveau contact sur le banc",
            "s:sess-1",
            false,
            "2026-12-22",
        )
        .unwrap();
        let n = lire_note(&d.join("demo.md")).unwrap();
        assert_eq!(champ(&n.meta, "last_touch"), "2026-12-22");
        assert!(n
            .body
            .contains("- 2026-12-22 — Nouveau contact sur le banc [s:sess-1]"));
        assert!(n.body.contains("## État actuel\n\nUn état.")); // human body intact
        touch(&d, "demo", "Déduit par l'agent", "", true, "2026-12-22").unwrap();
        let n = lire_note(&d.join("demo.md")).unwrap();
        assert!(n.body.contains("[déduit] Déduit par l'agent"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn next_replaces_prochain_pas_section() {
        let d = dossier_test("next");
        next(&d, "demo", "Faire le banc v2", "2026-12-22").unwrap();
        let n = lire_note(&d.join("demo.md")).unwrap();
        assert_eq!(champ(&n.meta, "prochain_pas"), "Faire le banc v2");
        assert_eq!(champ(&n.meta, "last_touch"), "2026-12-22");
        assert!(n.body.contains("## Prochain pas\n\n- [ ] Faire le banc v2"));
        assert!(n.body.contains("## État actuel\n\nUn état."));
        next(&d, "demo", "Faire le banc v3", "2026-12-22").unwrap();
        let n2 = lire_note(&d.join("demo.md")).unwrap();
        assert!(!n2.body.contains("banc v2"));
        assert!(n2.body.contains("- [ ] Faire le banc v3"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn absence_added_once_then_deduplicated() {
        let d = dossier_test("abs");
        absence(&d, "demo", "Le portail est-il ouvert ?", "2026-12-22").unwrap();
        let n = lire_note(&d.join("demo.md")).unwrap();
        assert!(n.body.contains("## Absences"));
        assert!(n
            .body
            .contains("- 2026-12-22 — vérifié, aucune trace : Le portail est-il ouvert ?"));
        assert_eq!(champ(&n.meta, "last_touch"), "2026-12-22");
        assert_eq!(extract_absences(&n.body).len(), 1);
        let r = absence(&d, "demo", "le portail est-il ouvert ?", "2026-12-23").unwrap();
        assert!(r.contains("déjà inscrite"), "{r}");
        let n2 = lire_note(&d.join("demo.md")).unwrap();
        assert_eq!(extract_absences(&n2.body).len(), 1);
        // the absence is appended after the existing ones without overwriting the rest
        absence(&d, "demo", "Une autre question", "2026-12-23").unwrap();
        let n3 = lire_note(&d.join("demo.md")).unwrap();
        assert_eq!(extract_absences(&n3.body).len(), 2);
        assert!(n3.body.contains("## État actuel\n\nUn état."));
        assert!(absence(&d, "demo", "   ", "2026-12-22").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn echeance_set_and_remove() {
        let d = dossier_test("ech");
        echeance(&d, "demo", "2027-03-01").unwrap();
        let n = lire_note(&d.join("demo.md")).unwrap();
        assert_eq!(champ(&n.meta, "echeance"), "2027-03-01");
        assert!(echeance(&d, "demo", "01/03/2027")
            .unwrap_err()
            .contains("AAAA-MM-JJ"));
        echeance(&d, "demo", "-").unwrap();
        let n = lire_note(&d.join("demo.md")).unwrap();
        assert!(n.meta.iter().all(|(k, _)| k != "echeance"));
        assert!(echeance(&d, "inconnu", "2027-03-01")
            .unwrap_err()
            .contains("introuvable"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn yaml_value_quotes_when_needed() {
        assert_eq!(yaml_value("simple"), "simple");
        assert_eq!(yaml_value("Une cible : précise"), "\"Une cible : précise\"");
        assert_eq!(yaml_value("- début"), "\"- début\"");
        assert_eq!(yaml_value("[a, b]"), "[a, b]");
    }

    #[test]
    fn charger_sujets_reads_dir() {
        let dir = std::env::temp_dir().join(format!("anima-sujets-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("demo.md"), "---\ntopic: demo\ntitle: Démo\nstatus: actif\nlast_touch: 2026-12-22\nprochain_pas: Continuer\ncible: Aller loin\n---\n\nCorps\n").unwrap();
        std::fs::write(dir.join("_MOC.md"), "# Sommaire\n").unwrap();
        let s = charger_sujets(&dir);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].topic, "demo");
        assert_eq!(s[0].cible, "Aller loin");
        assert_eq!(get(&s, "demo").unwrap().prochain_pas, "Continuer");
        assert!(get(&s, "absent").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
