use autotyping_mas_rori::store::*;
use serde_json::{Map, Value};
use std::fs;

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rori-test-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    d.join(name)
}

#[test]
fn templates_roundtrip_is_byte_identical_to_python() {
    for f in ["templates.json", "empty.json"] {
        let src = format!("tests/fixtures/{f}");
        let want = fs::read(&src).unwrap();
        let mut s = Store::open(&src);
        assert!(s.load_error.is_none());
        let out = tmp(f);
        s.path = out.clone();
        let items = s.items.clone();
        s.persist(items).unwrap();
        assert_eq!(fs::read(&out).unwrap(), want, "{f}");
    }
}

#[test]
fn insertion_order_is_kept() {
    let s = Store::open("tests/fixtures/templates.json");
    assert_eq!(s.names(), ["Salam", "Kosong2", "a/b"]);
}

#[test]
fn atomic_overwrite_updates_existing_file_and_preserves_order() {
    let out = tmp("overwrite_templates.json");
    let _ = fs::remove_file(&out);
    let mut s = Store::open(&out);
    assert!(s.load_error.is_none());
    let mut items = Map::new();
    items.insert("Pertama".into(), Value::String("isi 1".into()));
    items.insert("Kedua".into(), Value::String("isi 2".into()));
    s.persist(items).unwrap();

    let mut updated = s.items.clone();
    updated.insert("Ketiga".into(), Value::String("isi 3".into()));
    updated.shift_remove("Pertama");
    s.persist(updated).unwrap();

    let reopened = Store::open(&out);
    assert!(reopened.load_error.is_none());
    assert_eq!(reopened.names(), ["Kedua", "Ketiga"]);
    assert_eq!(reopened.get("Kedua"), Some("isi 2"));
    assert_eq!(reopened.get("Ketiga"), Some("isi 3"));
}

#[test]
fn theme_files_match_python_and_overwrite_cleanly() {
    for (f, m) in [
        ("theme_dark.json", ThemeMode::Dark),
        ("theme_default.json", ThemeMode::Default),
    ] {
        let src = std::path::PathBuf::from(format!("tests/fixtures/{f}"));
        assert_eq!(read_theme(&src), m);
        let out = tmp("theme_overwrite.json");
        write_theme(&out, m).unwrap();
        assert_eq!(fs::read(&out).unwrap(), fs::read(&src).unwrap());
        assert_eq!(read_theme(&out), m);
    }
}

#[test]
fn bad_files_fall_back_or_report() {
    assert_eq!(
        read_theme(std::path::Path::new("nonexistent.json")),
        ThemeMode::Dark
    );
    for (name, body) in [
        ("a.json", "{"),
        ("b.json", "[]"),
        ("c.json", r#"{"version":2,"templates":{}}"#),
        ("d.json", r#"{"version":1,"templates":{"a":1}}"#),
    ] {
        let p = tmp(name);
        fs::write(&p, body).unwrap();
        let mut s = Store::open(&p);
        assert!(s.load_error.is_some(), "{name}");
        assert!(s.persist(Default::default()).is_err());
    }
    // Python accepts version: 1.0 and version: true because 1.0 == 1 and True == 1
    for (name, body) in [
        ("v_float.json", r#"{"version":1.0,"templates":{"a":"b"}}"#),
        ("v_bool.json", r#"{"version":true,"templates":{"a":"b"}}"#),
    ] {
        let p = tmp(name);
        fs::write(&p, body).unwrap();
        let s = Store::open(&p);
        assert!(s.load_error.is_none(), "{name}");
        assert_eq!(s.get("a"), Some("b"));
    }
}
