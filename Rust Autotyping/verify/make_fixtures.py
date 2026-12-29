import json
items = {"Salam": "Halo\nDunia\t\"q\" \\ é 日本 😀 \x01 \x7f", "Kosong2": "  spasi  ", "a/b": "x"}
w = lambda n, o, **k: open("tests/fixtures/" + n, "w", encoding="utf-8", newline="").write(json.dumps(o, **k))
w("templates.json", {"version": 1, "templates": items}, ensure_ascii=False, indent=2)
w("empty.json", {"version": 1, "templates": {}}, ensure_ascii=False, indent=2)
w("theme_dark.json", {"theme": "dark"})
w("theme_default.json", {"theme": "default"})
