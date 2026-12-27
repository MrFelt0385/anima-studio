//! Integration test: `anima ingestion --executer` drains the queue against a local
//! OpenAI-compatible stub (http), and leaves nothing behind.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_anima")
}

fn home(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "anima-ing-{}-{}-{}",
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

/// Reads one full HTTP request (headers + Content-Length body) from the socket.
fn lire_requete(c: &mut std::net::TcpStream) -> String {
    let mut req: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = match c.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        req.extend_from_slice(&buf[..n]);
        if let Some(pos) = req.windows(4).position(|w| w == b"\r\n\r\n") {
            let ent = String::from_utf8_lossy(&req[..pos]).to_string();
            let cl: usize = ent
                .lines()
                .find_map(|l| {
                    let l = l.to_lowercase();
                    l.strip_prefix("content-length:")
                        .map(|x| x.trim().parse().unwrap_or(0))
                })
                .unwrap_or(0);
            if req.len() >= pos + 4 + cl {
                break;
            }
        }
    }
    String::from_utf8_lossy(&req).to_string()
}

#[test]
fn le_runner_vide_la_file_contre_un_serveur_local() {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    let serveur = std::thread::spawn(move || {
        let (mut c, _) = l.accept().unwrap();
        let req = lire_requete(&mut c);
        assert!(req.starts_with("POST /v1/chat/completions"), "{req}");
        assert!(
            req.contains("snake plant"),
            "le prompt porte la session : {req}"
        );
        let contenu = concat!(
            "{\"date\":\"2023-05-20\",\"sujet\":\"jardin\",\"quoi\":\"bought a snake plant\",\"statut\":\"fait\",\"citation\":\"I got a snake plant\"}\n",
            "{\"date\":\"2023-05-20\",\"sujet\":\"jardin\",\"quoi\":\"waters weekly\",\"statut\":\"plan\",\"citation\":\"water weekly\"}"
        );
        let body = serde_json::json!({
            "choices": [{"message": {"content": contenu}}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 20}
        })
        .to_string();
        let rep = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        c.write_all(rep.as_bytes()).unwrap();
    });

    let h = home("run");
    let sess = serde_json::json!({
        "id": "s1",
        "date": "2023-05-20",
        "titre": "jardin",
        "tours": [{"role": "user", "texte": "I bought a snake plant."}]
    });
    let f = h.join("sess.jsonl");
    std::fs::write(&f, format!("{}\n", sess)).unwrap();
    let out = Command::new(bin())
        .args(["session", "import", f.to_str().unwrap()])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let out = Command::new(bin())
        .args([
            "ingestion",
            "--executer",
            "--url",
            &format!("http://{}/v1/chat/completions", addr),
            "--modele",
            "stub",
        ])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(stdout.contains("2 occurrence(s)"), "{stdout}");
    assert!(stdout.contains("reste 0 en attente"), "{stdout}");
    serveur.join().unwrap();

    let out = Command::new(bin())
        .args(["ingestion", "--a-faire", "--json"])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "[]");
}
