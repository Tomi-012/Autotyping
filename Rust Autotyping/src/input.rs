//! Windows keyboard output. `pyautogui_write` mirrors pyautogui 0.9.54 on Windows
//! (virtual-key press per ASCII character, 0.1 s pause after each call, fail-safe at
//! all four primary screen corners); `keyboard_write` mirrors `keyboard.write`
//! (Unicode events, with `\n` and `\x08` sent as virtual keys).

use crate::engine::Abort;
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, SendInput,
    VK_BACK, VK_CONTROL, VK_MENU, VK_RETURN, VK_SHIFT, VK_TAB, VkKeyScanW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN,
};

fn send(inputs: &[INPUT]) {
    // SAFETY: `inputs` is a valid slice of initialized `INPUT` structs and its length fits in u32.
    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

fn key_event(vk: u16, scan: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn vk_down(vk: u16) {
    send(&[key_event(vk, 0, 0)]);
}

fn vk_up(vk: u16) {
    send(&[key_event(vk, 0, KEYEVENTF_KEYUP)]);
}

/// pyautogui 0.9.54 FAILSAFE_POINTS: the four corners of the primary screen.
fn fail_safe_triggered() -> bool {
    let mut p = POINT { x: 1, y: 1 };
    // SAFETY: `p` is a valid mutable stack `POINT` and `GetSystemMetrics` takes standard constants.
    let (ok, right, bottom) = unsafe {
        (
            GetCursorPos(&mut p) != 0,
            GetSystemMetrics(SM_CXSCREEN) - 1,
            GetSystemMetrics(SM_CYSCREEN) - 1,
        )
    };
    if !ok {
        return false;
    }
    (p.x == 0 && p.y == 0)
        || (p.x == 0 && p.y == bottom)
        || (p.x == right && p.y == 0)
        || (p.x == right && p.y == bottom)
}

/// Characters pyautogui knows; the rest are silently skipped by `press`.
fn press_char(ch: char) {
    match ch {
        '\n' | '\r' => {
            vk_down(VK_RETURN);
            vk_up(VK_RETURN);
        }
        '\t' => {
            vk_down(VK_TAB);
            vk_up(VK_TAB);
        }
        ' '..='~' => {
            // SAFETY: `VkKeyScanW` accepts any BMP UTF-16 code unit and has no pointer arguments.
            let r = unsafe { VkKeyScanW(ch as u16) };
            if r == -1 {
                return;
            }
            let vk = (r & 0xff) as u16;
            let shift = r & 0x100 != 0;
            let ctrl = r & 0x200 != 0;
            let alt = r & 0x400 != 0;
            if shift {
                vk_down(VK_SHIFT);
            }
            if ctrl {
                vk_down(VK_CONTROL);
            }
            if alt {
                vk_down(VK_MENU);
            }
            vk_down(vk);
            vk_up(vk);
            if alt {
                vk_up(VK_MENU);
            }
            if ctrl {
                vk_up(VK_CONTROL);
            }
            if shift {
                vk_up(VK_SHIFT);
            }
        }
        _ => {}
    }
}

pub fn pyautogui_write(text: &str) -> Result<(), Abort> {
    for ch in text.chars() {
        if fail_safe_triggered() {
            return Err(Abort);
        }
        press_char(ch);
    }
    if fail_safe_triggered() {
        return Err(Abort);
    }
    std::thread::sleep(std::time::Duration::from_millis(100));
    Ok(())
}

pub fn keyboard_write(text: &str) -> Result<(), Abort> {
    for ch in text.chars() {
        match ch {
            '\n' => {
                vk_down(VK_RETURN);
                vk_up(VK_RETURN);
            }
            '\x08' => {
                vk_down(VK_BACK);
                vk_up(VK_BACK);
            }
            _ => {
                let mut units = [0u16; 2];
                for u in ch.encode_utf16(&mut units) {
                    send(&[
                        key_event(0, *u, KEYEVENTF_UNICODE),
                        key_event(0, *u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
                    ]);
                }
            }
        }
    }
    Ok(())
}
