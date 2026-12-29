"""Generate recorded input cases (edge cases, unicode, bad values, stop mid-run)."""
import json
from pathlib import Path

texts = ["hello", "a\nb\tc", "héllo wörld 日本語 😀", "x" * 47, " ", "", "  \n ", "\u001c", "line1\r\nline2",
         "The quick brown fox jumps over the lazy dog 0123456789 !@#$%^&*()"]
cases = []
def add(**k):
    k.setdefault("delay", "0"); k.setdefault("speed", "0.001")
    k.setdefault("batch_size", "20"); k.setdefault("batch_delay", "0.005"); k.setdefault("method", "batch")
    k["id"] = len(cases); cases.append(k)

for m in ("char", "batch", "keyboard"):
    for t in texts:
        add(text=t, method=m)
for m in ("char", "batch", "keyboard"):
    add(text="abcdefghij", method=m, delay="2")
    add(text="abcdefghij", method=m, delay="1", stop_after=1)
    add(text="abcdefghij", method=m, delay="0", stop_after=3)
    add(text="abcdefghij", method=m, delay="-3")
    add(text="abcdefghij", method=m, delay="3.9")
    add(text="abcdefghij", method=m, delay="abc")
    add(text="abcdefghij", method=m, delay="")
    add(text="abcdefghij", method=m, speed="-1")
    add(text="abcdefghij", method=m, speed="abc")
    add(text="abcdefghij", method=m, batch_delay="-0.5")
    add(text="abcdefghij", method=m, batch_delay="x")
for bs in ("1", "3", "5", "50", "0", "-4", "2.9", "abc", ""):
    add(text="abcdefghijklmnopqrstuvwxyz", method="batch", batch_size=bs)
add(text="abc", method="zzz")
add(text="abc", method="")
Path(__file__).with_name("cases.jsonl").write_text("\n".join(json.dumps(c, ensure_ascii=False) for c in cases) + "\n", encoding="utf-8")
print(len(cases), "cases")
