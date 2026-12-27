//! Import adapters: ChatGPT, Claude and Claude Code exports → the human's messages (text + date).
//!
//! Deterministic parsing only, no LLM. Each adapter returns `Conv { id, titre, msgs }` where
//! `msgs` are the *user* messages only (what the human said — the raw matter for assertions).

use chrono::{DateTime, Utc};
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Msg {
    /// YYYY-MM-DD (empty when the export carries no usable date).
    pub ts: String,
    pub texte: String,
}

#[derive(Clone, Debug, Default)]
pub struct Conv {
    pub id: String,
    pub titre: String,
    pub msgs: Vec<Msg>,
}

fn date_epoch(v: Option<&Value>) -> String {
    let f = match v.and_then(|x| x.as_f64()) {
        Some(f) => f,
        None => return String::new(),
    };
    DateTime::<Utc>::from_timestamp(f as i64, 0)
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

fn date_iso(s: &str) -> String {
    let t = s.trim();
    let b = t.as_bytes();
    if t.len() >= 10 && b[4] == b'-' && b[7] == b'-' {
        let d = &t[..10];
        if d.chars().all(|c| c.is_ascii_digit() || c == '-') {
            return d.to_string();
        }
    }
    String::new()
}

/// Text of a `content` field: a string, or an array of parts with `text` (or plain strings).
fn text_of_parts(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .filter_map(|p| {
                p.get("text")
                    .and_then(|t| t.as_str())
                    .or_else(|| p.as_str())
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// ChatGPT web export `conversations.json`: an array of conversations, each with a `mapping`
/// tree of nodes (`message.author.role == "user"`, `message.content.parts`).
pub fn chatgpt(v: &Value) -> Result<Vec<Conv>, String> {
    let arr = v
        .as_array()
        .ok_or_else(|| "ChatGPT export: an array of conversations was expected".to_string())?;
    let mut out = Vec::new();
    for c in arr {
        let id = c
            .get("id")
            .or_else(|| c.get("conversation_id"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let titre = c
            .get("title")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let mut msgs: Vec<(f64, Msg)> = Vec::new();
        if let Some(m) = c.get("mapping").and_then(|x| x.as_object()) {
            for node in m.values() {
                let msg = match node.get("message") {
                    Some(x) => x,
                    None => continue,
                };
                let role = msg
                    .get("author")
                    .and_then(|a| a.get("role"))
                    .and_then(|r| r.as_str())
                    .unwrap_or("");
                if role != "user" {
                    continue;
                }
                let content = match msg.get("content") {
                    Some(c) => c,
                    None => continue,
                };
                let ct = content
                    .get("content_type")
                    .and_then(|x| x.as_str())
                    .unwrap_or("text");
                if ct != "text" {
                    continue; // skip user_editable_context, tether_browsing_display, …
                }
                let texte = text_of_parts(content.get("parts").unwrap_or(&Value::Null));
                if texte.trim().is_empty() {
                    continue;
                }
                let ct_f = msg
                    .get("create_time")
                    .and_then(|x| x.as_f64())
                    .unwrap_or(0.0);
                msgs.push((
                    ct_f,
                    Msg {
                        ts: date_epoch(msg.get("create_time")),
                        texte,
                    },
                ));
            }
        }
        msgs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        out.push(Conv {
            id,
            titre,
            msgs: msgs.into_iter().map(|x| x.1).collect(),
        });
    }
    Ok(out)
}

/// Claude web export `conversations.json`: an array of conversations with `chat_messages`
/// (`sender` == "human" / "assistant", `text`, `created_at`).
pub fn claude(v: &Value) -> Result<Vec<Conv>, String> {
    let arr = v
        .as_array()
        .ok_or_else(|| "Claude export: an array of conversations was expected".to_string())?;
    let mut out = Vec::new();
    for c in arr {
        let id = c
            .get("uuid")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let titre = c
            .get("name")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let mut msgs = Vec::new();
        if let Some(cm) = c.get("chat_messages").and_then(|x| x.as_array()) {
            for m in cm {
                let sender = m.get("sender").and_then(|x| x.as_str()).unwrap_or("");
                if sender != "human" && sender != "user" {
                    continue;
                }
                let texte = m
                    .get("text")
                    .and_then(|x| x.as_str())
                    .map(String::from)
                    .unwrap_or_default();
                if texte.trim().is_empty() {
                    continue;
                }
                let ts = date_iso(m.get("created_at").and_then(|x| x.as_str()).unwrap_or(""));
                msgs.push(Msg { ts, texte });
            }
        }
        out.push(Conv { id, titre, msgs });
    }
    Ok(out)
}

/// Claude Code session transcript (JSONL): lines `{"type":"user","message":{"role":"user",
/// "content": …}}`. Tool results and sidechain lines are skipped.
pub fn claude_code(jsonl: &str, id: &str, titre: &str) -> Conv {
    let mut msgs = Vec::new();
    for l in jsonl.lines() {
        let line = l.trim();
        if line.is_empty() {
            continue;
        }
        let v: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if v.get("type").and_then(|x| x.as_str()) != Some("user") {
            continue;
        }
        if v.get("isSidechain")
            .and_then(|x| x.as_bool())
            .unwrap_or(false)
            || v.get("isMeta").and_then(|x| x.as_bool()).unwrap_or(false)
        {
            continue;
        }
        let texte = match v.get("message").and_then(|m| m.get("content")) {
            Some(c) => text_of_parts(c),
            None => String::new(),
        };
        if texte.trim().is_empty() {
            continue;
        }
        let ts = date_iso(v.get("timestamp").and_then(|x| x.as_str()).unwrap_or(""));
        msgs.push(Msg { ts, texte });
    }
    Conv {
        id: id.to_string(),
        titre: titre.to_string(),
        msgs,
    }
}

/// Google Takeout "Gemini Apps Activity" export: a JSON array of activity items, each with a
/// `title` (the human prompt) and a `time` (ISO timestamp). One conversation.
pub fn gemini(v: &Value) -> Result<Vec<Conv>, String> {
    let arr = v
        .as_array()
        .ok_or_else(|| "Gemini export: an array of activity items was expected".to_string())?;
    let mut msgs = Vec::new();
    for it in arr {
        let title = it
            .get("title")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim();
        if title.is_empty() {
            continue;
        }
        let ts = date_iso(it.get("time").and_then(|x| x.as_str()).unwrap_or(""));
        msgs.push(Msg {
            ts,
            texte: title.to_string(),
        });
    }
    Ok(vec![Conv {
        id: "gemini".to_string(),
        titre: "Gemini activity".to_string(),
        msgs,
    }])
}

/// Notion export page: the page body is one human message (the export carries no date).
pub fn notion(markdown: &str, id: &str, titre: &str) -> Conv {
    let texte = markdown.trim();
    let mut msgs = Vec::new();
    if !texte.is_empty() {
        msgs.push(Msg {
            ts: String::new(),
            texte: texte.to_string(),
        });
    }
    Conv {
        id: id.to_string(),
        titre: titre.to_string(),
        msgs,
    }
}

/// Notion names a page file `Title <32 hex>.md`: drop the trailing id when it looks like one.
pub fn notion_title(stem: &str) -> String {
    if let Some((head, tail)) = stem.rsplit_once(' ') {
        if tail.len() >= 16
            && tail.chars().all(|c| c.is_ascii_hexdigit())
            && !head.trim().is_empty()
        {
            return head.trim().to_string();
        }
    }
    stem.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn chatgpt_reads_user_messages_in_time_order() {
        let v = json!([{
            "id": "c1",
            "title": "Voyage à Rome",
            "mapping": {
                "b": {"message": {"author": {"role": "user"}, "create_time": 1684553400.0, "content": {"content_type": "text", "parts": ["Je préfère les trains de nuit."]}}},
                "a": {"message": {"author": {"role": "user"}, "create_time": 1684553200.0, "content": {"content_type": "text", "parts": ["J'habite à Bordeaux depuis 2019."]}}},
                "s": {"message": {"author": {"role": "system"}, "create_time": 1684553000.0, "content": {"content_type": "text", "parts": ["ignored"]}}},
                "c": {"message": {"author": {"role": "user"}, "create_time": 1684553500.0, "content": {"content_type": "user_editable_context", "parts": ["skip me"]}}}
            }
        }]);
        let cs = chatgpt(&v).unwrap();
        assert_eq!(cs.len(), 1);
        assert_eq!(cs[0].titre, "Voyage à Rome");
        let t: Vec<&str> = cs[0].msgs.iter().map(|m| m.texte.as_str()).collect();
        assert_eq!(
            t,
            vec![
                "J'habite à Bordeaux depuis 2019.",
                "Je préfère les trains de nuit."
            ]
        );
        assert_eq!(cs[0].msgs[0].ts, "2023-05-20");
    }

    #[test]
    fn claude_reads_human_messages() {
        let v = json!([{
            "uuid": "u1",
            "name": "Impôts",
            "chat_messages": [
                {"sender": "human", "text": "J'ai fait ma déclaration le 3 mai.", "created_at": "2026-05-04T09:12:00Z"},
                {"sender": "assistant", "text": "Bien noté.", "created_at": "2026-05-04T09:12:05Z"}
            ]
        }]);
        let cs = claude(&v).unwrap();
        assert_eq!(cs[0].msgs.len(), 1);
        assert_eq!(cs[0].msgs[0].ts, "2026-05-04");
    }

    #[test]
    fn claude_code_skips_tool_results() {
        let jsonl = concat!(
            r#"{"type":"user","message":{"role":"user","content":"Je veux un thème sombre."},"timestamp":"2026-01-02T10:00:00Z"}"#,
            "\n",
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"ok"}]}}"#,
            "\n",
            r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","content":"x"}]},"timestamp":"2026-01-02T10:01:00Z"}"#,
            "\n",
            r#"{"type":"user","isSidechain":true,"message":{"role":"user","content":"side"},"timestamp":"2026-01-02T10:02:00Z"}"#,
            "\n"
        );
        let c = claude_code(jsonl, "s1", "Session 1");
        assert_eq!(c.msgs.len(), 1);
        assert_eq!(c.msgs[0].texte, "Je veux un thème sombre.");
        assert_eq!(c.msgs[0].ts, "2026-01-02");
    }

    #[test]
    fn gemini_reads_prompts_in_order() {
        let v = json!([
            {"title": "Quelle est la météo à Bordeaux ?", "time": "2025-03-02T08:10:00.000Z"},
            {"title": "", "time": "2025-03-02T08:11:00.000Z"},
            {"title": "Rappelle-moi mon vol.", "time": "2025-03-03T19:00:00.000Z"}
        ]);
        let cs = gemini(&v).unwrap();
        assert_eq!(cs.len(), 1);
        assert_eq!(cs[0].msgs.len(), 2);
        assert_eq!(cs[0].msgs[0].ts, "2025-03-02");
        assert_eq!(cs[0].msgs[1].texte, "Rappelle-moi mon vol.");
    }

    #[test]
    fn notion_page_is_one_message_and_title_drops_the_id() {
        let c = notion("# Courses\n- pain\n- café\n", "page1", "Courses");
        assert_eq!(c.msgs.len(), 1);
        assert!(c.msgs[0].texte.starts_with("# Courses"));
        assert_eq!(
            notion_title("Courses 1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d"),
            "Courses"
        );
        assert_eq!(notion_title("Sans identifiant"), "Sans identifiant");
    }

    #[test]
    fn dates_from_iso_are_kept_short() {
        assert_eq!(date_iso("2024-06-12T09:00:00.000Z"), "2024-06-12");
        assert_eq!(date_iso("not a date"), "");
    }
}
