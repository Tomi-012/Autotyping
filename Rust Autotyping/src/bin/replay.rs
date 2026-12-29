//! Replays the recorded cases against the Rust engine and prints one trace per case,
//! in the same shape `verify/py_golden.py` records from the original app.

use autotyping_mas_rori::engine::{self, Abort, Host};
use serde_json::{Value, json};

struct Mock {
    typing: bool,
    events: Vec<Value>,
    delay: String,
    speed: String,
    batch_size: String,
    batch_delay: String,
    method: String,
    stop_after: Option<usize>,
    writes: usize,
}

impl Mock {
    fn after_write(&mut self) {
        self.writes += 1;
        if Some(self.writes) == self.stop_after {
            engine::stop_typing(self);
        }
    }
}

impl Host for Mock {
    fn is_typing(&self) -> bool {
        self.typing
    }
    fn set_typing(&mut self, t: bool) {
        self.typing = t;
    }
    fn status(&mut self, s: &str) {
        self.events.push(json!(["status", s]));
    }
    fn buttons_idle(&mut self) {
        self.events.push(json!(["start", "normal"]));
        self.events.push(json!(["stop", "disabled"]));
    }
    fn sleep(&mut self, s: f64) -> Result<(), Abort> {
        if s < 0.0 {
            return Err(Abort);
        }
        self.events.push(json!(["sleep", s]));
        Ok(())
    }
    fn pyautogui_write(&mut self, t: &str) -> Result<(), Abort> {
        self.events.push(json!(["pyautogui", t]));
        self.after_write();
        Ok(())
    }
    fn keyboard_write(&mut self, t: &str) -> Result<(), Abort> {
        self.events.push(json!(["keyboard", t]));
        self.after_write();
        Ok(())
    }
    fn var_delay(&self) -> Result<i64, Abort> {
        engine::parse_int_var(&self.delay)
    }
    fn var_speed(&self) -> Result<f64, Abort> {
        engine::parse_double_var(&self.speed)
    }
    fn var_batch_size(&self) -> Result<i64, Abort> {
        engine::parse_int_var(&self.batch_size)
    }
    fn var_batch_delay(&self) -> Result<f64, Abort> {
        engine::parse_double_var(&self.batch_delay)
    }
    fn var_method(&self) -> String {
        self.method.clone()
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: replay cases.jsonl");
    let text = std::fs::read_to_string(path).unwrap();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let c: Value = serde_json::from_str(line).unwrap();
        let s = |k: &str| c[k].as_str().unwrap().to_string();
        let mut m = Mock {
            typing: false,
            events: vec![],
            delay: s("delay"),
            speed: s("speed"),
            batch_size: s("batch_size"),
            batch_delay: s("batch_delay"),
            method: s("method"),
            stop_after: c
                .get("stop_after")
                .and_then(Value::as_u64)
                .map(|v| v as usize),
            writes: 0,
        };
        let contents = format!("{}\n", s("text"));
        let mut aborted = false;
        if engine::begin(&mut m, &contents) {
            m.events.push(json!(["start", "disabled"]));
            m.events.push(json!(["stop", "normal"]));
            aborted = engine::perform_typing(&mut m, &contents).is_err();
        }
        println!(
            "{}",
            json!({"id": c["id"], "events": m.events, "aborted": aborted, "is_typing": m.typing})
        );
    }
}
