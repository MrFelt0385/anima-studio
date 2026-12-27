//! Integration test: `anima export --format journal` then `anima verify` offline.

use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_anima")
}

fn home(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "anima-vf-{}-{}-{}",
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

#[test]
fn export_journal_then_verify_offline_and_detect_tampering() {
    let h = home("src");
    let out = Command::new(bin())
        .args([
            "fait",
            "new",
            "demo",
            "Le ciel est bleu",
            "--preuve",
            "etabli",
            "--source",
            "s:test",
        ])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let f = h.join("export.json");
    let out = Command::new(bin())
        .args([
            "export",
            "--format",
            "journal",
            "--out",
            f.to_str().unwrap(),
        ])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let txt = std::fs::read_to_string(&f).unwrap();
    assert!(txt.contains("\"format\": \"anima-journal\""));
    assert!(txt.contains("\"head\""));

    // Verify in an EMPTY home: the export is self-sufficient.
    let h2 = home("dst");
    let out = Command::new(bin())
        .args(["verify", f.to_str().unwrap()])
        .env("ANIMA_HOME", &h2)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("verify ok"), "stdout: {s}");

    // Tamper one payload byte → the hash no longer matches.
    let f2 = h.join("tampered.json");
    std::fs::write(&f2, txt.replace("Le ciel est bleu", "Le ciel est rouge")).unwrap();
    let out = Command::new(bin())
        .args(["verify", f2.to_str().unwrap()])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("ÉCHEC"));
}

#[test]
fn import_journal_restores_an_export_in_an_empty_home() {
    let h = home("src2");
    let out = Command::new(bin())
        .args([
            "fait",
            "new",
            "demo",
            "Le ciel est bleu",
            "--preuve",
            "etabli",
            "--source",
            "s:test",
        ])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let f = h.join("export.json");
    let out = Command::new(bin())
        .args([
            "export",
            "--format",
            "journal",
            "--out",
            f.to_str().unwrap(),
        ])
        .env("ANIMA_HOME", &h)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let h2 = home("dst2");
    let out = Command::new(bin())
        .args(["import", "journal", f.to_str().unwrap()])
        .env("ANIMA_HOME", &h2)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("chaîne vérifiée"), "{s}");

    let out = Command::new(bin())
        .args(["fait", "list"])
        .env("ANIMA_HOME", &h2)
        .output()
        .unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("ciel"), "le fait importé se lit : {s}");

    // A non-empty journal is refused.
    let out = Command::new(bin())
        .args(["import", "journal", f.to_str().unwrap()])
        .env("ANIMA_HOME", &h2)
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("n'est pas vide"));
}
