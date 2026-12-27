//! Append-only event journal: one JSON line per event, hash-chained.
//!
//! Line: `{"ref":"E-…","seq":1,"ts":"2026-12-22T…+01:00","kind":"fait_cree","acteur":"A-2",
//!          "objet":"F-…","source":{…},"sujet":"bf3-app","payload":{…},"prev":"","hash":"…"}`
//! `hash` = SHA-256 of the canonical JSON (sorted keys) of the fields without `hash`.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use crate::refs;
use crate::RefKind;

/// Known event kinds (notebook §6).
pub const KINDS: &[&str] = &[
    "sujet_cree",
    "sujet_maj",
    "fait_cree",
    "fait_supplante",
    "fait_ecarte",
    "fait_dormant",
    "fait_reveille",
    "decision",
    "correction",
    "echec",
    "observation_session",
    "validation",
    "alias",
    "archivage",
    "preuve_apportee",
    "efface",
    "fait_contrat",
    "occurrence_cree",
    "session_cree",
    "lien_cree",
    "entite_alias",
    "retracte",
    "conteste",
    "fait_promu",
    // historique : écrit par `anima nuit` le 24/12 (couche rêve retirée le 25/12), toujours
    // présent dans les journaux existants — on l'accepte, on ne l'écrit plus.
    "nuit",
];

pub fn is_known_kind(k: &str) -> bool {
    KINDS.contains(&k)
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Event {
    #[serde(rename = "ref")]
    pub ref_: String,
    pub seq: u64,
    pub ts: String,
    pub kind: String,
    pub acteur: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objet: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sujet: Option<String>,
    pub payload: Value,
    pub prev: String,
    pub hash: String,
}

/// Hexadecimal SHA-256 of the event's canonical JSON, without `hash`.
pub fn compute_hash(ev: &Event) -> String {
    let body = json!({
        "ref": ev.ref_,
        "seq": ev.seq,
        "ts": ev.ts,
        "kind": ev.kind,
        "acteur": ev.acteur,
        "objet": ev.objet,
        "source": ev.source,
        "sujet": ev.sujet,
        "payload": ev.payload,
        "prev": ev.prev,
    });
    let s = serde_json::to_string(&body).unwrap_or_default();
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    hex(&h.finalize())
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

#[derive(Clone)]
pub struct Journal {
    pub path: PathBuf,
}

impl Journal {
    pub fn in_home(home: &Path) -> Journal {
        Journal {
            path: home.join("journal.jsonl"),
        }
    }
    pub fn new(path: PathBuf) -> Journal {
        Journal { path }
    }

    pub fn read_all(&self) -> std::io::Result<Vec<Event>> {
        let mut out = Vec::new();
        if !self.path.exists() {
            return Ok(out);
        }
        let f = fs::File::open(&self.path)?;
        // Un écrivain tient un verrou exclusif pendant son ajout : le verrou partagé pris
        // ici attend la fin de l'écriture, au lieu de lire une ligne tronquée.
        f.lock_shared()?;
        for line in BufReader::new(f).lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let ev: Event = serde_json::from_str(&line)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            out.push(ev);
        }
        Ok(out)
    }

    /// Appends an event to the end of the journal and returns the written event.
    ///
    /// The read-head → compute-seq → write sequence holds an exclusive advisory lock on
    /// the file, so two writers cannot compute the same `seq` and fork the chain
    /// (#28 — the write-contention failure mode named by the survey).
    pub fn add(
        &self,
        kind: &str,
        acteur: &str,
        objet: Option<&str>,
        sujet: Option<&str>,
        source: Option<Value>,
        payload: Value,
    ) -> std::io::Result<Event> {
        if let Some(p) = self.path.parent() {
            fs::create_dir_all(p)?;
        }
        let mut f = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(&self.path)?;
        f.lock()?;
        // Le dernier événement se lit en fin de fichier : lire tout le journal à chaque
        // écriture rendait un rebuild en O(n²) (1 000 écritures × fichier de ~1 Mo).
        let (seq, prev) = match Self::dernier(&mut f)? {
            Some(e) => (e.seq + 1, e.hash.clone()),
            None => (1, String::new()),
        };
        // 8 caractères sur 32 = 32⁸ ≈ 1,1×10¹² : une collision est hors de portée ;
        // `verify` signale de toute façon toute référence dupliquée.
        let r = refs::gen_ref(RefKind::Evenement);
        let ts = chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false);
        let mut ev = Event {
            ref_: r,
            seq,
            ts,
            kind: kind.to_string(),
            acteur: acteur.to_string(),
            objet: objet.map(String::from),
            source,
            sujet: sujet.map(String::from),
            payload,
            prev,
            hash: String::new(),
        };
        ev.hash = compute_hash(&ev);
        writeln!(f, "{}", serde_json::to_string(&ev).unwrap_or_default())?;
        Ok(ev)
    }

    /// Dernier événement du journal, lu depuis la fin du fichier (tail), sans relecture complète.
    fn dernier(f: &mut fs::File) -> std::io::Result<Option<Event>> {
        use std::io::{Read, Seek, SeekFrom};
        let len = f.seek(SeekFrom::End(0))?;
        if len == 0 {
            return Ok(None);
        }
        let mut bloc = 65_536u64;
        loop {
            let start = len.saturating_sub(bloc);
            f.seek(SeekFrom::Start(start))?;
            let mut buf = vec![0u8; (len - start) as usize];
            f.read_exact(&mut buf)?;
            let txt = String::from_utf8_lossy(&buf);
            let mut lignes: Vec<&str> = txt.lines().filter(|l| !l.trim().is_empty()).collect();
            // Si on n'est pas au début du fichier, la première ligne peut être coupée.
            if start > 0 && !lignes.is_empty() {
                lignes.remove(0);
            }
            if let Some(last) = lignes.last() {
                let ev: Event = serde_json::from_str(last)
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
                return Ok(Some(ev));
            }
            if start == 0 {
                return Ok(None);
            }
            bloc *= 4;
        }
    }

    /// Verifies the chain: continuous seq (1, 2, …), `prev` = previous hash, recomputed hash, unique refs.
    pub fn verify(&self) -> Result<usize, String> {
        let evs = self.read_all().map_err(|e| e.to_string())?;
        verifier_evenements(&evs)
    }
}

/// Current local timestamp, ISO 8601 (seconds).
pub fn maintenant() -> String {
    chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false)
}

/// Verifies any list of events (the live journal, or an export file): same rules as `verify()`.
pub fn verifier_evenements(evs: &[Event]) -> Result<usize, String> {
    let mut prev = String::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (i, ev) in evs.iter().enumerate() {
        let want_seq = (i as u64) + 1;
        if ev.seq != want_seq {
            return Err(format!(
                "seq {} attendu à la ligne {}, trouvé {}",
                want_seq,
                i + 1,
                ev.seq
            ));
        }
        if ev.prev != prev {
            return Err(format!("chaîne rompue au seq {} : prev inattendu", ev.seq));
        }
        let h = compute_hash(ev);
        if h != ev.hash {
            return Err(format!("hash invalide au seq {}", ev.seq));
        }
        if !seen.insert(ev.ref_.clone()) {
            return Err(format!("référence dupliquée {}", ev.ref_));
        }
        if !is_known_kind(&ev.kind) {
            return Err(format!(
                "type d'événement inconnu « {} » au seq {}",
                ev.kind, ev.seq
            ));
        }
        prev = ev.hash.clone();
    }
    Ok(evs.len())
}

/// Dossier of a reference: the event itself or the events pointing to it (`objet`).
pub fn fiche(evs: &[Event], target: &str) -> Option<String> {
    let own = evs.iter().find(|e| e.ref_ == target);
    let related: Vec<&Event> = evs
        .iter()
        .filter(|e| e.objet.as_deref() == Some(target))
        .collect();
    if own.is_none() && related.is_empty() {
        return None;
    }
    let mut out = String::new();
    out.push_str(&format!("{target}\n"));
    if let Some(e) = own {
        out.push_str(&format!("type : événement ({})\n", e.kind));
        out.push_str(&format!("seq : {} · ts : {}\n", e.seq, e.ts));
        out.push_str(&format!("acteur : {}\n", e.acteur));
        if let Some(s) = &e.sujet {
            out.push_str(&format!("sujet : {s}\n"));
        }
        if let Some(o) = &e.objet {
            out.push_str(&format!("objet : {o}\n"));
        }
        if let Some(src) = &e.source {
            out.push_str(&format!("source : {src}\n"));
        }
        out.push_str(&format!(
            "payload : {}\n",
            serde_json::to_string(&e.payload).unwrap_or_default()
        ));
    } else {
        out.push_str("type : objet référencé (fiche détaillée à l'étape 2)\n");
    }
    out.push_str(&format!("événements liés : {}\n", related.len()));
    for e in related.iter().take(10) {
        out.push_str(&format!(
            "  - {} {} {} (acteur {})\n",
            e.ref_, e.kind, e.ts, e.acteur
        ));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_journal(tag: &str) -> (Journal, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "anima-test-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        (Journal::in_home(&dir), dir)
    }

    #[test]
    fn append_and_verify_chain() {
        let (j, _d) = tmp_journal("chain");
        let e1 = j
            .add(
                "fait_cree",
                "A-2",
                Some("F-AAAA1111"),
                Some("anima"),
                None,
                json!({"texte": "un"}),
            )
            .unwrap();
        let e2 = j
            .add(
                "fait_cree",
                "A-2",
                Some("F-BBBB2222"),
                Some("anima"),
                None,
                json!({"texte": "deux"}),
            )
            .unwrap();
        assert_eq!(e1.seq, 1);
        assert_eq!(e2.seq, 2);
        assert_eq!(e2.prev, e1.hash);
        assert!(e1.ref_.starts_with("E-"));
        assert!(refs::is_valid_ref(&e1.ref_));
        assert_eq!(j.verify().unwrap(), 2);
    }

    #[test]
    fn tampering_is_detected() {
        let (j, _d) = tmp_journal("tamper");
        j.add(
            "fait_cree",
            "A-2",
            None,
            None,
            None,
            json!({"texte": "vrai"}),
        )
        .unwrap();
        let content = fs::read_to_string(&j.path).unwrap();
        let bad = content.replace("vrai", "faux");
        fs::write(&j.path, bad).unwrap();
        assert!(j.verify().is_err());
    }

    #[test]
    fn middle_gap_is_detected() {
        let (j, _d) = tmp_journal("gap");
        j.add("fait_cree", "A-2", None, None, None, json!({}))
            .unwrap();
        j.add("fait_cree", "A-2", None, None, None, json!({}))
            .unwrap();
        j.add("fait_cree", "A-2", None, None, None, json!({}))
            .unwrap();
        let content = fs::read_to_string(&j.path).unwrap();
        let lines: Vec<&str> = content.lines().collect();
        // Remove the middle line: the next `prev` no longer matches.
        fs::write(&j.path, format!("{}\n{}\n", lines[0], lines[2])).unwrap();
        assert!(j.verify().is_err());
    }

    #[test]
    fn fiche_finds_event_and_links() {
        let (j, _d) = tmp_journal("fiche");
        let e1 = j
            .add(
                "fait_cree",
                "A-2",
                Some("F-CCCC3333"),
                Some("bf3"),
                None,
                json!({"texte": "x"}),
            )
            .unwrap();
        let evs = j.read_all().unwrap();
        let f = fiche(&evs, &e1.ref_).unwrap();
        assert!(f.contains("fait_cree"));
        let f2 = fiche(&evs, "F-CCCC3333").unwrap();
        assert!(f2.contains(&e1.ref_));
        assert!(fiche(&evs, "F-ZZZZ9999").is_none());
    }
}

#[cfg(test)]
mod test_concurrence {
    use super::*;
    use serde_json::json;

    #[test]
    fn deux_ecrivains_concurrents_ne_forkent_pas_la_chaine() {
        let d = std::env::temp_dir().join(format!(
            "anima-conc-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        let j = Journal::in_home(&d);
        let mut hs = Vec::new();
        for t in 0..4 {
            let jj = j.clone();
            hs.push(std::thread::spawn(move || {
                for i in 0..25 {
                    jj.add(
                        "fait_cree",
                        "A-2",
                        None,
                        Some("demo"),
                        None,
                        json!({"t": t, "i": i}),
                    )
                    .unwrap();
                }
            }));
        }
        for h in hs {
            h.join().unwrap();
        }
        let evs = j.read_all().unwrap();
        assert_eq!(evs.len(), 100);
        assert!(j.verify().is_ok(), "chaîne valide : {:?}", j.verify());
        let seqs: Vec<u64> = evs.iter().map(|e| e.seq).collect();
        assert_eq!(seqs, (1..=100).collect::<Vec<u64>>());
    }

    #[test]
    fn la_lecture_attend_un_ecrivain() {
        let d = std::env::temp_dir().join(format!(
            "anima-readlock-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        let j = Journal::in_home(&d);
        j.add(
            "fait_cree",
            "A-2",
            None,
            Some("demo"),
            None,
            json!({"i": 0}),
        )
        .unwrap();
        let f = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&j.path)
            .unwrap();
        f.lock().unwrap();
        let j2 = j.clone();
        let h = std::thread::spawn(move || j2.read_all().map(|v| v.len()));
        std::thread::sleep(std::time::Duration::from_millis(150));
        assert!(
            !h.is_finished(),
            "la lecture doit attendre le verrou exclusif"
        );
        drop(f);
        let n = h.join().unwrap().unwrap();
        assert_eq!(n, 1);
    }

    #[test]
    fn verify_refuse_un_type_inconnu() {
        let dir = std::env::temp_dir().join(format!("anima-test-kind-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let j = Journal::in_home(&dir);
        j.add(
            "fait_cree",
            "A-2",
            Some("F-AAAA1111"),
            Some("demo"),
            None,
            serde_json::json!({"texte": "ok"}),
        )
        .unwrap();
        let mut evs = j.read_all().unwrap();
        assert!(verifier_evenements(&evs).is_ok());
        // un genre inconnu, même correctement haché, ne doit pas passer
        let mut e = evs[0].clone();
        e.ref_ = "F-ZZZZZZZZ".into();
        e.kind = "genre_inexistant".into();
        e.seq = 2;
        e.prev = evs[0].hash.clone();
        e.hash = compute_hash(&e);
        evs.push(e);
        let err = verifier_evenements(&evs).unwrap_err();
        assert!(err.contains("type d'événement inconnu"), "{err}");
    }
}
