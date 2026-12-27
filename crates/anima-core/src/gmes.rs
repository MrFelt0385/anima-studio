//! Adaptateur GMES v1.0 (user-space) — le contrat JSONL du noyau, tenu en mémoire.
//!
//! Référence : https://github.com/gmes-org/gmes — `SPEC.md` §5 et `adapters/ADAPTER_CONTRACT.md`.
//! Deux étages physiquement séparés : l'histoire entre (Stage 1 : `ingest`, sans question),
//! la question n'arrive qu'après (Stage 2A : `query` → `ranked_turn_ids` en 1A, `items` en 1B ;
//! Stage 2B : `list_tools` / `tool_call` en piste 2). Aucun modèle, aucun réseau, aucun disque.
//!
//! La recherche est le BM25 de `lecture::bm25` (le même que le contexte), appliqué aux tours.

use crate::lecture::{bm25, Ligne};
use serde_json::{json, Value};

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Turn {
    pub turn_id: String,
    #[serde(default)]
    pub session: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub date_raw: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub text: String,
}

#[derive(Default)]
pub struct Adaptateur {
    pub turns: Vec<Turn>,
    lignes: Vec<Ligne>,
    pub track: String,
    pub question_vue: bool,
}

impl Adaptateur {
    pub fn new() -> Self {
        Self::default()
    }

    fn version() -> String {
        format!("anima-{}", crate::VERSION)
    }

    fn ok_ingest(&self) -> Value {
        json!({
            "ok": true,
            "version": Self::version(),
            "ingest_ms": 0.0,
            "ingest_llm_tokens": 0,
            "ingest_embedding_calls": 0,
            "ingest_usd": 0.0
        })
    }

    /// Stage 1 : chaque tour devient une ligne cherchable (sujet = rôle, repère = turn_id).
    pub fn ingerer(&mut self, turns: Vec<Turn>) {
        for t in turns {
            let role = t.role.clone().unwrap_or_default();
            self.lignes.push(Ligne {
                date: t.date.clone().unwrap_or_default(),
                sujet: role,
                texte: t.text.clone(),
                repere: t.turn_id.clone(),
                genre: "tour",
                tags: Vec::new(),
                poids: 1.0,
            });
            self.turns.push(t);
        }
    }

    fn indices(&self, question: &str, k: usize) -> Vec<usize> {
        if self.lignes.is_empty() || k == 0 {
            return Vec::new();
        }
        let mut p = bm25(&self.lignes, question, k);
        if p.is_empty() {
            // question sans terme commun : les derniers tours (la plus récente mémoire)
            p = (0..self.turns.len()).rev().take(k).collect();
        }
        p
    }

    /// Track 1A — au plus `max_items` turn_id uniques, du meilleur au moins bon.
    pub fn rangs_1a(&self, question: &str, max_items: usize) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for i in self.indices(question, max_items.saturating_mul(3)) {
            let id = &self.turns[i].turn_id;
            if !out.contains(id) {
                out.push(id.clone());
            }
            if out.len() >= max_items {
                break;
            }
        }
        out
    }

    fn item(&self, i: usize) -> Value {
        let t = &self.turns[i];
        json!({
            "text": t.text,
            "session": t.session,
            "date": t.date,
            "kind": t.role
        })
    }

    /// La taille formatée par le noyau : `[session | date | kind] text\n`.
    fn taille_item(&self, i: usize) -> usize {
        let t = &self.turns[i];
        let header = format!(
            "[{} | {} | {}] ",
            t.session.clone().unwrap_or_default(),
            t.date.clone().unwrap_or_default(),
            t.role.clone().unwrap_or_default()
        );
        header.len() + t.text.len() + 1
    }

    /// Track 1B — les items assemblés par le système, sous le plafond d'octets (en-têtes compris).
    /// Le meilleur du BM25 d'abord, puis les tours récents pour remplir le budget.
    pub fn items_1b(&self, question: &str, max_bytes: usize) -> Vec<Value> {
        let mut ordre = self.indices(question, self.turns.len().min(200));
        for i in (0..self.turns.len()).rev() {
            if !ordre.contains(&i) {
                ordre.push(i);
            }
        }
        let mut out = Vec::new();
        let mut used = 0usize;
        for i in ordre {
            let sz = self.taille_item(i);
            if used + sz > max_bytes {
                continue;
            }
            used += sz;
            out.push(self.item(i));
        }
        out
    }

    /// Track 2 — le catalogue d'outils en lecture seule (≤ 16 outils, noms uniques).
    pub fn outils() -> Value {
        json!([
            {"name": "search", "read_only": true,
             "description": "Search the ingested turns by keywords (BM25). Arguments: query (string), limit (int, default 5)."},
            {"name": "timeline", "read_only": true,
             "description": "List the sessions chronologically: id, first date, turn count. No arguments."},
            {"name": "read_session", "read_only": true,
             "description": "Read the turns of one session. Arguments: session (string), limit (int, default 20), offset (int, default 0)."}
        ])
    }

    /// Track 2 — `tool_call` : chaque outil rend des items {text, session, date, kind}.
    pub fn appeler(&self, outil: &str, arguments: &Value) -> Result<Vec<Value>, String> {
        match outil {
            "search" => {
                let q = arguments
                    .get("query")
                    .and_then(|x| x.as_str())
                    .unwrap_or("");
                let lim = arguments.get("limit").and_then(|x| x.as_u64()).unwrap_or(5) as usize;
                Ok(self
                    .items_1b(q, 24_000)
                    .into_iter()
                    .take(lim.max(1))
                    .collect())
            }
            "timeline" => {
                let mut vus: Vec<String> = Vec::new();
                let mut out = Vec::new();
                for t in &self.turns {
                    let s = t.session.clone().unwrap_or_default();
                    if vus.contains(&s) {
                        continue;
                    }
                    vus.push(s.clone());
                    let nb = self
                        .turns
                        .iter()
                        .filter(|x| x.session.clone().unwrap_or_default() == s)
                        .count();
                    let premier = t.date.clone().unwrap_or_default();
                    out.push(json!({
                        "text": format!("{s} — {nb} tour(s), premier {premier}"),
                        "session": s,
                        "date": t.date,
                        "kind": "session"
                    }));
                }
                Ok(out)
            }
            "read_session" => {
                let s = arguments
                    .get("session")
                    .and_then(|x| x.as_str())
                    .unwrap_or("");
                let lim = arguments
                    .get("limit")
                    .and_then(|x| x.as_u64())
                    .unwrap_or(20) as usize;
                let off = arguments
                    .get("offset")
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0) as usize;
                Ok(self
                    .turns
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| t.session.clone().unwrap_or_default() == s)
                    .skip(off)
                    .take(lim)
                    .map(|(i, _)| self.item(i))
                    .collect())
            }
            autre => Err(format!("outil inconnu « {autre} »")),
        }
    }

    /// Une ligne JSONL du noyau → la ligne de réponse. `None` = `close` (sortir en 0).
    pub fn traiter(&mut self, ligne: &str) -> Option<String> {
        let v: Value = match serde_json::from_str(ligne) {
            Ok(v) => v,
            Err(e) => {
                return Some(
                    json!({"ok": false, "error": format!("json invalide : {e}")}).to_string(),
                )
            }
        };
        let op = v.get("op").and_then(|x| x.as_str()).unwrap_or("");
        if let Some(t) = v.get("track").and_then(|x| x.as_str()) {
            self.track = t.to_string();
        }
        match op {
            "ingest" | "ingest_batch" => {
                let turns: Vec<Turn> = v
                    .get("turns")
                    .and_then(|x| x.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| serde_json::from_value(x.clone()).ok())
                            .collect()
                    })
                    .unwrap_or_default();
                self.ingerer(turns);
                Some(self.ok_ingest().to_string())
            }
            "ingest_done" => Some(self.ok_ingest().to_string()),
            "query" => {
                self.question_vue = true;
                let q = v.get("question").and_then(|x| x.as_str()).unwrap_or("");
                let max_items = v.get("max_items").and_then(|x| x.as_u64()).unwrap_or(10) as usize;
                let max_bytes = v
                    .get("max_bytes")
                    .and_then(|x| x.as_u64())
                    .unwrap_or(16_000) as usize;
                if self.track.eq_ignore_ascii_case("1A") {
                    Some(
                        json!({
                            "ok": true,
                            "ranked_turn_ids": self.rangs_1a(q, max_items.max(1)),
                            "search_ms": 0.0,
                            "search_llm_tokens": 0,
                            "search_usd": 0.0
                        })
                        .to_string(),
                    )
                } else {
                    Some(
                        json!({
                            "ok": true,
                            "items": self.items_1b(q, max_bytes),
                            "search_ms": 0.0,
                            "search_llm_tokens": 0,
                            "search_usd": 0.0
                        })
                        .to_string(),
                    )
                }
            }
            "list_tools" => Some(json!({"ok": true, "tools": Self::outils()}).to_string()),
            "tool_call" => {
                let outil = v.get("tool").and_then(|x| x.as_str()).unwrap_or("");
                let args = v.get("arguments").cloned().unwrap_or(json!({}));
                match self.appeler(outil, &args) {
                    Ok(items) => Some(json!({"ok": true, "items": items, "tool_ms": 0.0, "tool_llm_tokens": 0, "tool_usd": 0.0}).to_string()),
                    Err(e) => Some(json!({"ok": false, "error": e}).to_string()),
                }
            }
            "close" => None,
            autre => {
                Some(json!({"ok": false, "error": format!("op inconnue « {autre} »")}).to_string())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tour(id: &str, session: &str, date: &str, role: &str, text: &str) -> Turn {
        Turn {
            turn_id: id.into(),
            session: Some(session.into()),
            date: Some(date.into()),
            date_raw: None,
            role: Some(role.into()),
            text: text.into(),
        }
    }

    fn base() -> Adaptateur {
        let mut a = Adaptateur::new();
        a.track = "1A".into();
        a.ingerer(vec![
            tour(
                "s000t000",
                "s000",
                "2023-05-20T08:34:00Z",
                "user",
                "My bicycle is bright purple.",
            ),
            tour(
                "s000t001",
                "s000",
                "2023-05-20T08:35:00Z",
                "assistant",
                "Nice colour.",
            ),
            tour(
                "s001t000",
                "s001",
                "2023-06-02T10:00:00Z",
                "user",
                "I cooked a mushroom risotto.",
            ),
        ]);
        a
    }

    #[test]
    fn piste_1a_trouve_le_tour_et_rend_des_ids_uniques() {
        let a = base();
        let r = a.rangs_1a("What color is my bicycle?", 10);
        assert_eq!(r.first().map(String::as_str), Some("s000t000"), "{r:?}");
        let mut t = r.clone();
        t.sort();
        t.dedup();
        assert_eq!(t.len(), r.len(), "ids uniques");
        assert!(r.len() <= 10);
        // question sans terme commun : les derniers tours, pas le vide
        let r2 = a.rangs_1a("zzzz qqqq", 2);
        assert_eq!(r2, vec!["s001t000".to_string(), "s000t001".to_string()]);
    }

    #[test]
    fn piste_1b_respecte_le_plafond_d_octets_avec_les_entetes() {
        let a = base();
        let items = a.items_1b("bicycle", 16_000);
        assert_eq!(items.len(), 3);
        assert_eq!(items[0]["text"], "My bicycle is bright purple.");
        assert_eq!(items[0]["session"], "s000");
        assert_eq!(items[0]["kind"], "user");
        // plafond serré : seul le meilleur tient
        let un_seul = a.items_1b("bicycle", 120);
        assert!(un_seul.len() <= 1, "{un_seul:?}");
    }

    #[test]
    fn traiter_dialogue_jsonl_dans_l_ordre_du_contrat() {
        let mut a = Adaptateur::new();
        let r1 = a
            .traiter(&json!({"op":"ingest","track":"1B","turns":[{"turn_id":"s000t000","session":"s000","date":"2023-05-20T08:34:00Z","role":"user","text":"My bicycle is bright purple."}]}).to_string())
            .unwrap();
        let v1: Value = serde_json::from_str(&r1).unwrap();
        assert_eq!(v1["ok"], true);
        assert!(v1["version"].as_str().unwrap().starts_with("anima-"));
        // stage 1 ne connaît pas la question
        assert!(!r1.contains("question"));
        let r2 = a.traiter(&json!({"op":"query","question":"bicycle colour?","max_items":10,"max_bytes":16000}).to_string()).unwrap();
        let v2: Value = serde_json::from_str(&r2).unwrap();
        assert_eq!(v2["ok"], true);
        assert_eq!(v2["items"][0]["text"], "My bicycle is bright purple.");
        assert!(a.traiter(&json!({"op":"close"}).to_string()).is_none());
    }

    #[test]
    fn piste_2_outils_lecture_seule_et_reponses_items() {
        let mut a = base();
        let lt: Value =
            serde_json::from_str(&a.traiter(&json!({"op":"list_tools"}).to_string()).unwrap())
                .unwrap();
        let tools = lt["tools"].as_array().unwrap();
        assert!(tools.len() <= 16);
        assert!(tools.iter().all(|t| t["read_only"] == true));
        let s: Value = serde_json::from_str(&a.traiter(&json!({"op":"tool_call","tool":"search","arguments":{"query":"risotto","limit":2}}).to_string()).unwrap()).unwrap();
        assert_eq!(s["items"][0]["session"], "s001");
        let t: Value = serde_json::from_str(
            &a.traiter(&json!({"op":"tool_call","tool":"timeline","arguments":{}}).to_string())
                .unwrap(),
        )
        .unwrap();
        assert_eq!(t["items"].as_array().unwrap().len(), 2);
        let rs: Value = serde_json::from_str(
            &a.traiter(
                &json!({"op":"tool_call","tool":"read_session","arguments":{"session":"s000"}})
                    .to_string(),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(rs["items"].as_array().unwrap().len(), 2);
        let ko: Value = serde_json::from_str(
            &a.traiter(&json!({"op":"tool_call","tool":"rm -rf","arguments":{}}).to_string())
                .unwrap(),
        )
        .unwrap();
        assert_eq!(ko["ok"], false);
    }
}
