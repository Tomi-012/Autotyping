//! Typing engine. Port of the recovered `AutoTypingApp` methods
//! `start_typing`, `perform_typing`, `type_char_by_char`, `type_by_batch`,
//! `type_with_keyboard_api`, `stop_typing` and `clear_text` (AutoTyping.recovered.pyc).
//! Behaviour is kept as the original has it, including its quirks.

/// The Python worker thread died with an uncaught exception (bad spinbox text,
/// negative sleep, pyautogui fail-safe). The UI is left exactly as it was.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Abort;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Method {
    Char,
    Batch,
    Keyboard,
}

impl Method {
    pub fn value(self) -> &'static str {
        match self {
            Method::Char => "char",
            Method::Batch => "batch",
            Method::Keyboard => "keyboard",
        }
    }
    pub fn from_value(v: &str) -> Option<Method> {
        match v {
            "char" => Some(Method::Char),
            "batch" => Some(Method::Batch),
            "keyboard" => Some(Method::Keyboard),
            _ => None,
        }
    }
}

/// Everything the worker touches. Variables are read live, at the same points
/// the original calls `.get()` on its Tk variables.
pub trait Host {
    fn is_typing(&self) -> bool;
    fn set_typing(&mut self, typing: bool);
    fn status(&mut self, text: &str);
    /// start button enabled, stop button disabled (`finished == true`).
    fn buttons_idle(&mut self);
    /// `time.sleep(secs)`; negative values raise ValueError in Python.
    fn sleep(&mut self, secs: f64) -> Result<(), Abort>;
    /// `pyautogui.write(text)`, including its 0.1 s default pause.
    fn pyautogui_write(&mut self, text: &str) -> Result<(), Abort>;
    /// `keyboard.write(text)`.
    fn keyboard_write(&mut self, text: &str) -> Result<(), Abort>;
    fn var_delay(&self) -> Result<i64, Abort>;
    fn var_speed(&self) -> Result<f64, Abort>;
    fn var_batch_size(&self) -> Result<i64, Abort>;
    fn var_batch_delay(&self) -> Result<f64, Abort>;
    fn var_method(&self) -> String;
}

/// Python `str.strip()` whitespace (differs from Rust's `trim` by U+001C..U+001F).
pub fn is_py_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

pub fn py_strip(s: &str) -> &str {
    s.trim_matches(is_py_space)
}

/// Tk variable `IntVar.get()`: integer text, else a double truncated toward zero.
pub fn parse_int_var(s: &str) -> Result<i64, Abort> {
    let t = s.trim();
    if let Ok(v) = t.parse::<i64>() {
        return Ok(v);
    }
    match parse_double_var(t) {
        Ok(f) if f.is_finite() => Ok(f.trunc() as i64),
        _ => Err(Abort),
    }
}

/// Tk variable `DoubleVar.get()`.
pub fn parse_double_var(s: &str) -> Result<f64, Abort> {
    let t = s.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("nan") || t.contains("inf") {
        return Err(Abort);
    }
    t.parse::<f64>().map_err(|_| Abort)
}

/// `start_typing`: returns the text to type when there is something to type.
/// `contents` is what Tk's `Text.get("1.0", END)` returns (text plus one newline).
pub fn begin<H: Host>(host: &mut H, contents: &str) -> bool {
    if py_strip(contents).is_empty() {
        host.status("Error: Tidak Ada Teks Untuk Diketik!");
        return false;
    }
    host.set_typing(true);
    true
}

/// `perform_typing`, run on the worker thread.
pub fn perform_typing<H: Host>(host: &mut H, text: &str) -> Result<(), Abort> {
    let delay = host.var_delay()?;
    host.status(&format!("Siapkan Kursor - Mulai Dalam {delay} Detik..."));

    let mut i = delay;
    while i > 0 {
        if !host.is_typing() {
            return Ok(());
        }
        host.status(&format!("Mulai Mengetik Dalam {i} Detik..."));
        host.sleep(1.0)?;
        i -= 1;
    }

    host.status("Sedang Mengetik...");
    let method = host.var_method();
    match method.as_str() {
        "char" => type_char_by_char(host, text)?,
        "batch" => type_by_batch(host, text)?,
        "keyboard" => type_with_keyboard_api(host, text)?,
        _ => {}
    }

    if host.is_typing() {
        host.set_typing(false);
        host.buttons_idle();
        host.status("Pengetikan Selesai!");
    }
    Ok(())
}

fn type_char_by_char<H: Host>(host: &mut H, text: &str) -> Result<(), Abort> {
    for ch in text.chars() {
        if !host.is_typing() {
            return Ok(());
        }
        let mut buf = [0u8; 4];
        host.pyautogui_write(ch.encode_utf8(&mut buf))?;
        let speed = host.var_speed()?;
        host.sleep(speed)?;
    }
    Ok(())
}

fn type_by_batch<H: Host>(host: &mut H, text: &str) -> Result<(), Abort> {
    let chars: Vec<char> = text.chars().collect();
    let batch_size = host.var_batch_size()?;
    // range(0, len(chars), batch_size): step 0 raises, a negative step is empty.
    if batch_size == 0 {
        return Err(Abort);
    }
    if batch_size < 0 {
        return Ok(());
    }
    let step = batch_size as usize;
    let mut i = 0usize;
    while i < chars.len() {
        if !host.is_typing() {
            return Ok(());
        }
        let end = i.saturating_add(step).min(chars.len());
        let batch: String = chars[i..end].iter().collect();
        host.pyautogui_write(&batch)?;
        let delay = host.var_batch_delay()?;
        host.sleep(delay)?;
        i = i.saturating_add(step);
    }
    Ok(())
}

fn type_with_keyboard_api<H: Host>(host: &mut H, text: &str) -> Result<(), Abort> {
    for ch in text.chars() {
        if !host.is_typing() {
            return Ok(());
        }
        let mut buf = [0u8; 4];
        host.keyboard_write(ch.encode_utf8(&mut buf))?;
    }
    Ok(())
}

/// `stop_typing`
pub fn stop_typing<H: Host>(host: &mut H) {
    host.set_typing(false);
    host.buttons_idle();
    host.status("Pengetikan Dihentikan!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Mock {
        typing: bool,
        events: Vec<String>,
        delay: String,
        speed: String,
        bsize: String,
        bdelay: String,
        method: String,
        stop_after_writes: Option<usize>,
        writes: usize,
    }
    impl Host for Mock {
        fn is_typing(&self) -> bool {
            self.typing
        }
        fn set_typing(&mut self, t: bool) {
            self.typing = t;
        }
        fn status(&mut self, s: &str) {
            self.events.push(format!("status:{s}"));
        }
        fn buttons_idle(&mut self) {
            self.events.push("buttons_idle".into());
        }
        fn sleep(&mut self, s: f64) -> Result<(), Abort> {
            if s < 0.0 {
                return Err(Abort);
            }
            self.events.push(format!("sleep:{s}"));
            Ok(())
        }
        fn pyautogui_write(&mut self, t: &str) -> Result<(), Abort> {
            self.events.push(format!("pyautogui:{t:?}"));
            self.writes += 1;
            if Some(self.writes) == self.stop_after_writes {
                self.typing = false;
            }
            Ok(())
        }
        fn keyboard_write(&mut self, t: &str) -> Result<(), Abort> {
            self.events.push(format!("keyboard:{t:?}"));
            self.writes += 1;
            if Some(self.writes) == self.stop_after_writes {
                self.typing = false;
            }
            Ok(())
        }
        fn var_delay(&self) -> Result<i64, Abort> {
            parse_int_var(&self.delay)
        }
        fn var_speed(&self) -> Result<f64, Abort> {
            parse_double_var(&self.speed)
        }
        fn var_batch_size(&self) -> Result<i64, Abort> {
            parse_int_var(&self.bsize)
        }
        fn var_batch_delay(&self) -> Result<f64, Abort> {
            parse_double_var(&self.bdelay)
        }
        fn var_method(&self) -> String {
            self.method.clone()
        }
    }

    fn mock(method: &str) -> Mock {
        Mock {
            typing: true,
            delay: "2".into(),
            speed: "0.001".into(),
            bsize: "3".into(),
            bdelay: "0.005".into(),
            method: method.into(),
            ..Default::default()
        }
    }

    #[test]
    fn empty_text_is_rejected() {
        let mut m = mock("char");
        m.typing = false;
        assert!(!begin(&mut m, "  \n"));
        assert_eq!(m.events, ["status:Error: Tidak Ada Teks Untuk Diketik!"]);
        assert!(!m.typing);
    }

    #[test]
    fn countdown_then_char_mode() {
        let mut m = mock("char");
        perform_typing(&mut m, "ab\n").unwrap();
        assert_eq!(
            m.events,
            [
                "status:Siapkan Kursor - Mulai Dalam 2 Detik...",
                "status:Mulai Mengetik Dalam 2 Detik...",
                "sleep:1",
                "status:Mulai Mengetik Dalam 1 Detik...",
                "sleep:1",
                "status:Sedang Mengetik...",
                "pyautogui:\"a\"",
                "sleep:0.001",
                "pyautogui:\"b\"",
                "sleep:0.001",
                "pyautogui:\"\\n\"",
                "sleep:0.001",
                "buttons_idle",
                "status:Pengetikan Selesai!",
            ]
        );
        assert!(!m.typing);
    }

    #[test]
    fn batch_mode_splits_by_size() {
        let mut m = mock("batch");
        m.delay = "0".into();
        perform_typing(&mut m, "abcdefg\n").unwrap();
        let w: Vec<_> = m
            .events
            .iter()
            .filter(|e| e.starts_with("pyautogui"))
            .collect();
        assert_eq!(
            w,
            [
                "pyautogui:\"abc\"",
                "pyautogui:\"def\"",
                "pyautogui:\"g\\n\""
            ]
        );
    }

    #[test]
    fn keyboard_mode_has_no_sleep_between_chars() {
        let mut m = mock("keyboard");
        m.delay = "0".into();
        perform_typing(&mut m, "hi").unwrap();
        assert!(!m.events.iter().any(|e| e.starts_with("sleep")));
        assert_eq!(
            m.events
                .iter()
                .filter(|e| e.starts_with("keyboard"))
                .count(),
            2
        );
    }

    #[test]
    fn stop_midway_skips_completion() {
        let mut m = mock("char");
        m.delay = "0".into();
        m.stop_after_writes = Some(1);
        perform_typing(&mut m, "abc").unwrap();
        assert!(!m.events.iter().any(|e| e == "status:Pengetikan Selesai!"));
    }

    #[test]
    fn unknown_method_still_finishes() {
        let mut m = mock("zzz");
        m.delay = "0".into();
        perform_typing(&mut m, "abc").unwrap();
        assert_eq!(m.events.last().unwrap(), "status:Pengetikan Selesai!");
    }

    #[test]
    fn bad_variables_abort_the_thread() {
        let mut m = mock("char");
        m.delay = "abc".into();
        assert_eq!(perform_typing(&mut m, "a"), Err(Abort));
        let mut m = mock("batch");
        m.delay = "0".into();
        m.bsize = "0".into();
        assert_eq!(perform_typing(&mut m, "a"), Err(Abort));
        let mut m = mock("char");
        m.delay = "0".into();
        m.speed = "-1".into();
        assert_eq!(perform_typing(&mut m, "a"), Err(Abort));
        assert!(m.typing);
    }

    #[test]
    fn negative_batch_size_types_nothing() {
        let mut m = mock("batch");
        m.delay = "0".into();
        m.bsize = "-4".into();
        perform_typing(&mut m, "abc").unwrap();
        assert!(!m.events.iter().any(|e| e.starts_with("pyautogui")));
        assert_eq!(m.events.last().unwrap(), "status:Pengetikan Selesai!");
    }

    #[test]
    fn int_var_parsing_matches_tk() {
        assert_eq!(parse_int_var("3"), Ok(3));
        assert_eq!(parse_int_var("3.9"), Ok(3));
        assert_eq!(parse_int_var("-2.5"), Ok(-2));
        assert_eq!(parse_int_var(""), Err(Abort));
        assert_eq!(parse_int_var("x"), Err(Abort));
    }

    #[test]
    fn strip_matches_python() {
        assert_eq!(py_strip("\u{1c} a \u{a0}\n"), "a");
        assert_eq!(py_strip("\u{200b}"), "\u{200b}");
    }
}
