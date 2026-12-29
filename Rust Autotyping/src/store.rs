//! Template and theme persistence. Port of `templates.py` (load/persist) and the
//! `themes.py` read/write. File formats are byte-compatible with the Python app.

use serde_json::{Map, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

pub fn app_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .unwrap_or_default();
            home.join("AppData").join("Roaming")
        });
    base.join("AutoTyping Mas Rori")
}

pub fn default_templates_path() -> PathBuf {
    app_dir().join("templates.json")
}

pub fn default_theme_path() -> PathBuf {
    app_dir().join("theme.json")
}

/// Ordered name -> text map (Python dict insertion order).
pub type Items = Map<String, Value>;

pub struct Store {
    pub path: PathBuf,
    pub items: Items,
    pub load_error: Option<String>,
}

impl Store {
    pub fn open(path: impl Into<PathBuf>) -> Store {
        let mut s = Store {
            path: path.into(),
            items: Items::new(),
            load_error: None,
        };
        s.load();
        s
    }

    fn load(&mut self) {
        if !self.path.exists() {
            return;
        }
        match read_items(&self.path) {
            Ok(items) => self.items = items,
            Err(e) => self.load_error = Some(e),
        }
    }

    pub fn names(&self) -> Vec<String> {
        self.items.keys().cloned().collect()
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.items.get(name).and_then(Value::as_str)
    }

    /// `persist`: atomic write, then adopt the new items.
    pub fn persist(&mut self, items: Items) -> Result<(), String> {
        if self.load_error.is_some() {
            return Err("File template gagal dibaca; perbaiki file terlebih dahulu".into());
        }
        write_items(&self.path, &items).map_err(|e| e.to_string())?;
        self.items = items;
        Ok(())
    }
}

fn read_items(path: &Path) -> Result<Items, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let text = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    let data: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    const UNKNOWN: &str = "Format file template tidak dikenali";
    let obj = data.as_object().ok_or(UNKNOWN)?;
    // Python: `data.get("version") != 1`; True == 1 and 1.0 == 1 are equal there.
    let version_ok = match obj.get("version") {
        Some(Value::Bool(true)) => true,
        Some(Value::Number(n)) => n.as_f64() == Some(1.0),
        _ => false,
    };
    let templates = match obj.get("templates") {
        Some(Value::Object(t)) if version_ok => t,
        _ => return Err(UNKNOWN.into()),
    };
    if templates.values().any(|v| !v.is_string()) {
        return Err("Nama dan isi template harus berupa teks".into());
    }
    Ok(templates.clone())
}

fn write_items(path: &Path, items: &Items) -> std::io::Result<()> {
    let mut root = Map::new();
    root.insert("version".into(), Value::from(1));
    root.insert("templates".into(), Value::Object(items.clone()));
    let text = serde_json::to_string_pretty(&Value::Object(root)).map_err(std::io::Error::other)?;
    atomic_write(path, ".templates-", text.as_bytes())
}

fn atomic_write(path: &Path, prefix: &str, bytes: &[u8]) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = dir.join(format!("{prefix}{}-{seq}.tmp", std::process::id()));
    let result = (|| {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)
    })();
    if tmp.exists() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ThemeMode {
    Dark,
    Default,
}

impl ThemeMode {
    pub fn value(self) -> &'static str {
        match self {
            ThemeMode::Dark => "dark",
            ThemeMode::Default => "default",
        }
    }
}

/// `read_mode`: anything unreadable or unknown falls back to dark.
pub fn read_theme(path: &Path) -> ThemeMode {
    let Ok(bytes) = fs::read(path) else {
        return ThemeMode::Dark;
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return ThemeMode::Dark;
    };
    let Ok(Value::Object(o)) = serde_json::from_str::<Value>(&text) else {
        return ThemeMode::Dark;
    };
    match o.get("theme").and_then(Value::as_str) {
        Some("default") => ThemeMode::Default,
        _ => ThemeMode::Dark,
    }
}

/// `json.dump({"theme": mode}, stream)` writes `{"theme": "dark"}` (with a space).
pub fn write_theme(path: &Path, mode: ThemeMode) -> std::io::Result<()> {
    let text = format!("{{\"theme\": \"{}\"}}", mode.value());
    atomic_write(path, ".theme-", text.as_bytes())
}
