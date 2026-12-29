use autotyping_mas_rori::input;

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let text = "Halo Dunia! 123 ~@#$ Hello\nbaris dua\tTab";
    match mode.as_str() {
        "pyautogui" => {
            for ch in text.chars() {
                input::pyautogui_write(&ch.to_string()).unwrap();
            }
        }
        "batch" => {
            input::pyautogui_write(&text[..20]).unwrap();
            input::pyautogui_write(&text[20..]).unwrap();
        }
        "keyboard" => input::keyboard_write("Halo é 日本語 😀\nbaris dua").unwrap(),
        _ => eprintln!("mode?"),
    }
}
