"""Compare the original's golden traces with the Rust engine's replay, case by case."""
import json, subprocess, sys
from pathlib import Path

here = Path(__file__).parent
exe = here.parent / "target" / "release" / "replay.exe"
rust = subprocess.run([str(exe), str(here / "cases.jsonl")], capture_output=True, text=True, encoding="utf-8", check=True).stdout
gold = [json.loads(l) for l in (here / "golden.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()]
got = [json.loads(l) for l in rust.splitlines() if l.strip()]
cases = {json.loads(l)["id"]: json.loads(l) for l in (here / "cases.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()}


def norm(ev):
    return [[e[0], float(e[1])] if e[0] == "sleep" else e for e in ev]


bad = 0
for g, r in zip(gold, got):
    same = g["id"] == r["id"] and norm(g["events"]) == norm(r["events"]) and g["aborted"] == r["aborted"] and g["is_typing"] == r["is_typing"]
    if not same:
        bad += 1
        print("MISMATCH", cases[g["id"]])
        print("  python:", g["aborted"], g["is_typing"], g["events"][:12])
        print("  rust  :", r["aborted"], r["is_typing"], r["events"][:12])
print(f"{len(gold) - bad}/{len(gold)} cases match (rust produced {len(got)})")
sys.exit(1 if bad or len(gold) != len(got) else 0)
