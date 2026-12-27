//! Integration tests for the MCP server (`anima mcp`) and `anima why`.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::Value;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_anima")
}

fn home(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!(
        "anima-it-{}-{}-{}",
        std::process::id(),
        tag,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn mcp_session(h: &std::path::Path, extra: &[&str], msgs: &[String]) -> Vec<Value> {
    let mut child = Command::new(bin())
        .arg("mcp")
        .args(extra)
        .env("ANIMA_HOME", h)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    for m in msgs {
        writeln!(child.stdin.as_mut().unwrap(), "{m}").unwrap();
    }
    drop(child.stdin.take());
    let out = child.wait_with_output().unwrap();
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn tool_names(resp: &Value) -> Vec<String> {
    resp["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn mcp_handshake_and_tools_list() {
    let h = home("hs");
    let msgs = vec![
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#.to_string(),
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#.to_string(),
    ];
    let out = mcp_session(&h, &[], &msgs);
    assert_eq!(out.len(), 2, "a notification must not produce a reply");
    assert_eq!(out[0]["id"], 1);
    assert_eq!(out[0]["result"]["serverInfo"]["name"], "anima-studio");
    assert!(out[0]["result"]["capabilities"]["tools"].is_object());
    let names = tool_names(&out[1]);
    for want in ["anima_wake", "anima_dossier", "anima_search", "anima_why"] {
        assert!(names.contains(&want.to_string()), "missing tool {want}");
    }
    assert!(
        !names.contains(&"anima_fact".to_string()),
        "write tool must be off by default"
    );
}

#[test]
fn mcp_allow_write_exposes_fact_tool() {
    let h = home("write");
    let msgs = vec![
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#.to_string(),
    ];
    let out = mcp_session(&h, &["--allow-write"], &msgs);
    assert!(tool_names(&out[1]).contains(&"anima_fact".to_string()));
}

#[test]
fn mcp_unknown_tool_is_an_error_result() {
    let h = home("unk");
    let msgs = vec![
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"nope","arguments":{}}}"#
            .to_string(),
    ];
    let out = mcp_session(&h, &[], &msgs);
    assert_eq!(out[0]["result"]["isError"], true);
    assert!(out[0]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("unknown tool"));
}

#[test]
fn mcp_wake_on_empty_home_does_not_crash() {
    let h = home("wake");
    let msgs = vec![
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"anima_wake","arguments":{}}}"#.to_string(),
    ];
    let out = mcp_session(&h, &[], &msgs);
    assert_eq!(out[0]["result"]["isError"], false);
    assert_eq!(out[0]["result"]["content"][0]["type"], "text");
}

#[test]
fn why_explains_a_fact_with_its_chain() {
    let h = home("why");
    let mk = |texte: &str, extra: &[&str]| {
        let mut c = Command::new(bin());
        c.args(["fait", "new", "demo", texte, "--source", "s:test"])
            .args(extra)
            .env("ANIMA_HOME", &h);
        let o = c.output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    };
    mk("première version", &[]);
    let exp = Command::new(bin())
        .args(["export", "--format", "json"])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    let facts: Vec<Value> = serde_json::from_slice(&exp.stdout).unwrap();
    let old = facts[0]["id"].as_str().unwrap().to_string();
    mk("seconde version", &["--remplace", &old]);
    let out = Command::new(bin())
        .args(["why", &old])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("première version"), "{text}");
    assert!(text.contains("supplanté par"), "{text}");
    let out2 = Command::new(bin())
        .args(["why", "F-ZZZZ9999"])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    assert!(!out2.status.success());
}

#[test]
fn import_faits_from_json_is_idempotent() {
    let h = home("import");
    let f = h.join("faits.json");
    std::fs::write(&f, r#"[{"sujet": "demo", "texte": "le ciel est bleu", "preuve": "etabli", "valide_du": "2026-01-01"}]"#).unwrap();
    let run = || {
        Command::new(bin())
            .arg("import")
            .arg(&f)
            .env("ANIMA_HOME", &h)
            .output()
            .unwrap()
    };
    let o = run();
    assert!(o.status.success());
    let s = String::from_utf8_lossy(&o.stdout);
    assert!(s.contains("1 créé(s)"), "{s}");
    let o2 = run();
    let s2 = String::from_utf8_lossy(&o2.stdout);
    assert!(
        s2.contains("0 créé(s)") && s2.contains("1 déjà présent(s)"),
        "{s2}"
    );
    let exp = Command::new(bin())
        .args(["export", "--format", "json"])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    let facts: Vec<Value> = serde_json::from_slice(&exp.stdout).unwrap();
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0]["texte"], "le ciel est bleu");
}

#[test]
fn import_chatgpt_conversations_creates_assertions() {
    let h = home("chatgpt");
    let f = h.join("conversations.json");
    std::fs::write(
        &f,
        r#"[{"id":"c1","title":"Voyage à Rome","mapping":{"n1":{"message":{"author":{"role":"user"},"create_time":1684553200.0,"content":{"content_type":"text","parts":["J'habite à Bordeaux depuis 2019 et je préfère les trains de nuit."]}}}}}]"#,
    )
    .unwrap();
    let o = Command::new(bin())
        .args(["import", "chatgpt"])
        .arg(&f)
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    let s = String::from_utf8_lossy(&o.stdout);
    assert!(s.contains("1 créé(s)"), "{s}");
    let exp = Command::new(bin())
        .args(["export", "--format", "json"])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    let facts: Vec<Value> = serde_json::from_slice(&exp.stdout).unwrap();
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0]["sujet"], "voyage-a-rome");
}

#[test]
fn import_claude_code_transcript_skips_tool_results() {
    let h = home("cc");
    let f = h.join("session1.jsonl");
    std::fs::write(
        &f,
        concat!(
            r#"{"type":"user","message":{"role":"user","content":"Je préfère travailler le matin et je veux être prévenu par mail."},"timestamp":"2026-01-02T10:00:00Z"}"#, "\n",
            r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","content":"x"}]},"timestamp":"2026-01-02T10:01:00Z"}"#, "\n"
        ),
    )
    .unwrap();
    let o = Command::new(bin())
        .args(["import", "claude-code"])
        .arg(&f)
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    let s = String::from_utf8_lossy(&o.stdout);
    assert!(s.contains("1 message(s) humain(s)"), "{s}");
    assert!(s.contains("1 créé(s)"), "{s}");
}
