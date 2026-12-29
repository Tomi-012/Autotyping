"""End-to-end verification of the compiled Rust AutoTyping application:
1. Live Windows SendInput test into a real Windows textbox across all 3 modes.
2. Live GUI launch & window inspection + screenshot capture in both Dark (first-run)
   and Default (light) themes using an isolated temporary APPDATA directory.
"""
import ctypes
from ctypes import wintypes
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import tkinter as tk
from PIL import Image

ctypes.windll.shcore.SetProcessDpiAwareness(2)
user32 = ctypes.windll.user32
gdi32 = ctypes.windll.gdi32
EnumWindowsProc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
SEND_EXE = ROOT / "target" / "release" / "sendtest.exe"
APP_EXE = ROOT / "dist" / "AutoTyping-Mas-Rori.exe"


def run_send(mode: str) -> str:
    root = tk.Tk()
    root.title(f"Target {mode}")
    root.geometry("420x220+200+200")
    root.attributes("-topmost", True)
    txt = tk.Text(root)
    txt.pack(fill="both", expand=True)
    root.update()

    hwnd = root.winfo_id()
    fg = user32.GetForegroundWindow()
    fg_tid = user32.GetWindowThreadProcessId(fg, None)
    my_tid = ctypes.windll.kernel32.GetCurrentThreadId()
    if fg_tid != my_tid:
        user32.AttachThreadInput(fg_tid, my_tid, True)
    user32.SetForegroundWindow(hwnd)
    user32.BringWindowToTop(hwnd)
    root.focus_force()
    txt.focus_set()
    root.update()
    if fg_tid != my_tid:
        user32.AttachThreadInput(fg_tid, my_tid, False)

    proc = subprocess.Popen([str(SEND_EXE), mode])
    while proc.poll() is None:
        root.update()
        time.sleep(0.01)
    t_end = time.time() + 0.35
    while time.time() < t_end:
        root.update()
        time.sleep(0.01)
    got = txt.get("1.0", "end-1c")
    root.destroy()
    return got


def capture_gui(theme: str | None, out_png: Path) -> bool:
    with tempfile.TemporaryDirectory() as td:
        appdir = Path(td) / "AutoTyping Mas Rori"
        appdir.mkdir()
        (appdir / "templates.json").write_text(
            json.dumps({"version": 1, "templates": {"Salam": "Halo dari Rust!"}}, ensure_ascii=False, indent=2),
            encoding="utf-8",
        )
        if theme is not None:
            (appdir / "theme.json").write_text(json.dumps({"theme": theme}), encoding="utf-8")
        env = os.environ.copy()
        env["APPDATA"] = td
        p = subprocess.Popen([str(APP_EXE)], env=env)
        found = []
        for _ in range(60):
            time.sleep(0.15)
            found.clear()

            def cb(h, _l):
                pid = wintypes.DWORD()
                user32.GetWindowThreadProcessId(h, ctypes.byref(pid))
                if pid.value == p.pid and user32.IsWindowVisible(h):
                    buf = ctypes.create_unicode_buffer(256)
                    user32.GetWindowTextW(h, buf, 256)
                    if buf.value == "Auto Typing By Mas Rori":
                        r = wintypes.RECT()
                        user32.GetWindowRect(h, ctypes.byref(r))
                        ex = user32.GetWindowLongW(h, -20)
                        found.append((h, buf.value, r.right - r.left, r.bottom - r.top, bool(ex & 8)))
                return True

            user32.EnumWindows(EnumWindowsProc(cb), 0)
            if found:
                break
        time.sleep(0.8)
        label = theme if theme is not None else "first-run-dark"
        print(f"GUI {label}:", found)
        ok = False
        if found:
            h, title, w, ht, top = found[0]
            hdc = user32.GetWindowDC(h)
            mfc = gdi32.CreateCompatibleDC(hdc)
            bmp = gdi32.CreateCompatibleBitmap(hdc, w, ht)
            gdi32.SelectObject(mfc, bmp)
            user32.PrintWindow(h, mfc, 2)

            class BIH(ctypes.Structure):
                _fields_ = [
                    ("biSize", wintypes.DWORD),
                    ("biWidth", wintypes.LONG),
                    ("biHeight", wintypes.LONG),
                    ("biPlanes", wintypes.WORD),
                    ("biBitCount", wintypes.WORD),
                    ("biCompression", wintypes.DWORD),
                    ("biSizeImage", wintypes.DWORD),
                    ("biXPelsPerMeter", wintypes.LONG),
                    ("biYPelsPerMeter", wintypes.LONG),
                    ("biClrUsed", wintypes.DWORD),
                    ("biClrImportant", wintypes.DWORD),
                ]

            bmi = BIH(biSize=ctypes.sizeof(BIH), biWidth=w, biHeight=-ht, biPlanes=1, biBitCount=32)
            buf = ctypes.create_string_buffer(w * ht * 4)
            gdi32.GetDIBits(mfc, bmp, 0, ht, buf, ctypes.byref(bmi), 0)
            gdi32.DeleteObject(bmp)
            gdi32.DeleteDC(mfc)
            user32.ReleaseDC(h, hdc)
            Image.frombuffer("RGBA", (w, ht), buf, "raw", "BGRA", 0, 1).save(out_png)
            user32.PostMessageW(h, 0x0010, 0, 0)
            ok = title == "Auto Typing By Mas Rori" and top and w >= 480 and ht >= 420
        try:
            p.wait(timeout=4)
        except subprocess.TimeoutExpired:
            p.kill()
        return ok


def main() -> int:
    ok = True
    for mode, want in [
        ("pyautogui", "Halo Dunia! 123 ~@#$ Hello\nbaris dua\tTab"),
        ("batch", "Halo Dunia! 123 ~@#$ Hello\nbaris dua\tTab"),
        ("keyboard", "Halo é 日本語 😀\nbaris dua"),
    ]:
        got = run_send(mode)
        matched = got == want
        ok = ok and matched
        print(f"SENDINPUT {mode}:", "PASS" if matched else f"FAIL got={got!r} want={want!r}")

    ok = ok and capture_gui(None, HERE / "shot_rust_dark.png")
    ok = ok and capture_gui("default", HERE / "shot_rust_light.png")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
