"""Golden traces from the ORIGINAL app (Rekonstruksi: recovered bytecode + interface.py).

pyautogui, keyboard and time.sleep are replaced by recorders; everything else is the
real code running on a real Tk root. Output: one JSON trace per case in cases.jsonl.
"""
import json, marshal, sys, threading, time, types
from pathlib import Path

REK = Path(__file__).resolve().parents[2] / "Rekonstruksi"
sys.path.insert(0, str(REK))

events = []
state = {"writes": 0, "stop_after": None, "app": None}


def note(*e):
    events.append(list(e))


def after_write():
    state["writes"] += 1
    if state["stop_after"] is not None and state["writes"] == state["stop_after"]:
        state["app"].stop_typing()


fake_pg = types.ModuleType("pyautogui")
def pg_write(text, *a, **k):
    note("pyautogui", text); after_write()
fake_pg.write = pg_write
fake_kb = types.ModuleType("keyboard")
def kb_write(text, *a, **k):
    note("keyboard", text); after_write()
fake_kb.write = kb_write
sys.modules["pyautogui"] = fake_pg
sys.modules["keyboard"] = fake_kb

real_sleep = time.sleep
def fake_sleep(s):
    if s < 0:
        raise ValueError("sleep length must be non-negative")
    note("sleep", s)
time.sleep = fake_sleep

import tkinter as tk
from interface import create_widgets

payload = (REK / "AutoTyping.recovered.pyc").read_bytes()
ns = {"__name__": "recovered_autotyping", "__file__": "AutoTyping.py"}
exec(marshal.loads(payload[16:]), ns)
Cls = ns["AutoTypingApp"]
Cls.create_widgets = create_widgets

root = tk.Tk()
root.withdraw()
app = Cls(root)
state["app"] = app

for name in ("start_button", "stop_button"):
    w = getattr(app, name)
    orig = w.config
    def mk(orig, tag):
        def cfg(*a, **kw):
            if "state" in kw:
                note(tag, str(kw["state"]))
            return orig(*a, **kw)
        return cfg
    w.config = mk(orig, "start" if name == "start_button" else "stop")
    w.configure = w.config
sl = app.status_label
orig_cfg = sl.config
def status_cfg(*a, **kw):
    if "text" in kw:
        note("status", kw["text"])
    return orig_cfg(*a, **kw)
sl.config = status_cfg
sl.configure = status_cfg

aborted = []
threading.excepthook = lambda args: (aborted.append(1), print(repr(args.exc_value), file=sys.stderr))

out = []
cases = [json.loads(l) for l in open(Path(__file__).with_name("cases.jsonl"), encoding="utf-8") if l.strip()]
cur = {"i": 0, "threads": set()}


def setvar(var, value):
    var._tk.globalsetvar(str(var), value)


def finish_case():
    c = cases[cur["i"]]
    out.append({"id": c["id"], "events": events[:], "aborted": bool(aborted),
                "is_typing": bool(app.is_typing)})
    cur["i"] += 1
    root.after(0, next_case)


def poll():
    if any(t.is_alive() for t in cur["threads"]):
        root.after(1, poll)
    else:
        root.after(1, finish_case)


def next_case():
    if cur["i"] >= len(cases):
        root.quit()
        return
    c = cases[cur["i"]]
    aborted.clear()
    state["writes"] = 0
    state["stop_after"] = c.get("stop_after")
    app.is_typing = False
    app.start_button.config(state=tk.NORMAL); app.stop_button.config(state=tk.DISABLED)
    events.clear()
    app.text_input.delete("1.0", tk.END)
    app.text_input.insert("1.0", c["text"])
    setvar(app.delay_before_typing, c["delay"])
    setvar(app.typing_speed, c["speed"])
    setvar(app.batch_size, c["batch_size"])
    setvar(app.batch_delay, c["batch_delay"])
    app.typing_method.set(c["method"])
    before = set(threading.enumerate())
    app.start_typing()
    cur["threads"] = set(threading.enumerate()) - before
    root.after(1, poll)


root.after(0, next_case)
root.mainloop()

with open(Path(__file__).with_name("golden.jsonl"), "w", encoding="utf-8") as f:
    for o in out:
        f.write(json.dumps(o, ensure_ascii=False) + "\n")
print("golden traces:", len(out))