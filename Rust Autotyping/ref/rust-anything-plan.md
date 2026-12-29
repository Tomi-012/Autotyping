# Rust migration plan: Rekonstruksi (Python)

1 package, 4 source files (396 lines), 0 test files, 0 UI files, grouped into 4 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 3 | 0 | 1 | 0 |

## Start here

Check runtime dependencies and side effects before porting. Priority combines readiness, loops, tests and size. Test counts show direct runtime imports.

| # | Unit | Status | Next step | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `interface.py` | ready | review | 76 | 60 | 97 | 0 | PyO3 | - |
| 2 | `templates.py` | ready | review | 165 | 51 | 80 | 0 | PyO3 | Dynamic typing (8); State outside the arguments (globals, environment) (2); Exceptions (7) |
| 3 | `themes.py` | ready | review | 124 | 60 | 87 | 0 | PyO3 | Dynamic typing (7); Exceptions (3); Clock and random numbers (1) |

### `interface.py`

76 lines in 1 file, full import wave 0, priority 60, readiness 97, bridge **PyO3**.

- Leaf: imports no other unit.
- No tests found: write characterization tests against the original code first.

### `templates.py`

165 lines in 1 file, full import wave 0, priority 51, readiness 80, bridge **PyO3**.

- Leaf: imports no other unit.
- No tests found: write characterization tests against the original code first.
- Dynamic typing x8: `templates.py:16`, `templates.py:76`, `templates.py:78`
- State outside the arguments (globals, environment) x2: `templates.py:11`
- Exceptions x7: `templates.py:74`, `templates.py:77`, `templates.py:79`
- Clock and random numbers x1: `templates.py:90`

### `themes.py`

124 lines in 1 file, full import wave 1, priority 60, readiness 87, bridge **PyO3**.

- No tests found: write characterization tests against the original code first.
- Imports `templates.py`: port it first, or port them together.
- Dynamic typing x7: `themes.py:20`, `themes.py:53`, `themes.py:54`
- Exceptions x3: `themes.py:47`, `themes.py:117`, `themes.py:120`
- Clock and random numbers x1: `themes.py:121`

## Why these picks, and what is left to decide

- `interface.py`: Pick 1 of 3: priority 60, readiness 97, 76 lines, status ready. Runtime wave 0. Review the flagged boundaries before recording.
  - Compare arguments after each call as well as the return value.
  - Look at `interface.py:6`.
- `templates.py`: Pick 2 of 3: priority 51, readiness 80, 165 lines, status ready. Runtime wave 0. Review the flagged boundaries before recording.
  - Check for shared state on this path. Compare repeated calls and a fresh run.
  - Check for time or randomness on this path. Pin those inputs before recording.
  - Compare arguments after each call as well as the return value.
  - 2 of 3 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `templates.py:11`, `templates.py:90`, `templates.py:181`.
- `themes.py`: Pick 3 of 3: priority 60, readiness 87, 124 lines, status ready. Runtime wave 1. Check `templates.py` first. Review the flagged boundaries before recording.
  - Runtime dependency `templates.py`. Check for shared state on this path. Compare repeated calls and a fresh run.
  - Check for time or randomness on this path. Pin those inputs before recording.
  - Compare arguments after each call as well as the return value.
  - 1 of 2 exports cannot cross the bridge as declared: `bridge` keeps it in the original and says why.
  - Look at `templates.py:11`, `themes.py:121`, `themes.py:135`.

## Order by package

The full import wave includes type-only dependencies. Use the runtime plan under Start here for port order.

### 1. Rekonstruksi (`.`, portable, 0 test files)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `interface.py` | ready | 76 | 97 | PyO3 | - |
| 0 | `templates.py` | ready | 165 | 80 | PyO3 | Dynamic typing (8); State outside the arguments (globals, environment) (2) |
| 1 | `themes.py` | ready | 124 | 87 | PyO3 | Dynamic typing (7); Exceptions (3) |
| 2 | `launcher.py` | blocked | 31 | 81 | PyO3 | String offsets and slicing (1); Dynamic code (eval, code built at runtime, computed import) (1) |

## PyPI dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `keyboard` | 1 | ? | unknown |  |
| `pyautogui` | 1 | ? | unknown |  |

Fit is a judgement; no row here was tested. An input in a note shows one known difference, not every one.

## Blocked

- `launcher.py`: Uses dynamic code (eval, code built at runtime or computed imports).

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Dynamic code (eval, code built at runtime, computed import)** (High): eval, code built and run at runtime, and computed imports have no Rust equivalent. Keep this part in the original language or replace it with an explicit registry.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now`, `random` and `uuid.uuid4`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, `uuid4(real)`, a documented mulberry32). Or pass the time and the seed in as parameters.
- **State outside the arguments (globals, environment)** (Medium): A function that reads or changes a module, package or global variable, or reads the environment, does not depend on its arguments alone: a port owns a second copy of the variable (other code of the source module no longer sees its changes) and a recording holds this machine's value. `bridge` keeps such an export in the source language; port it together with the state, or pass the state in as a parameter.

## Whole app

Shape: **cli**.

| Entry point | Kind | Found from |
| --- | --- | --- |
| `launcher.py` | cli | `if __name__ == "__main__"` at launcher.py:37 |

### Every dependency

| Dependency | Declared | Used by | Rust | Fit | Note |
| --- | --- | --- | --- | --- | --- |
| `keyboard` | no | 1 | ? | unknown |  |
| `pyautogui` | no | 1 | ? | unknown |  |

Fit is a judgement; no row here was tested. An input in a note shows one known difference, not every one.

### Pieces, in port order

- wave 0: `interface.py` (76 lines)
- wave 0: `templates.py` (165 lines)
- wave 1: `themes.py` (124 lines)
- wave 2: `launcher.py` (31 lines)

### Decisions for the user

**D1** (shape): The app is a cli, entered through launcher.py. Port every entry point, in that shape?

> Yes: a clap front door (`app front-door`) takes every command over first

**D2** (error text): `app replay` compares the original's error messages (standard error) byte for byte. Is their exact wording part of the contract (scripts or users match on it)?

> Keep it exact (the default) when anything reads the messages; otherwise record with `--stderr status-only`, so a case that fails with the original's exit code or status passes on other wording

**D3** (blocked launcher.py): launcher.py is blocked: Uses dynamic code (eval, code built at runtime or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D4** (dependency keyboard): Which crate replaces keyboard (used by 1 unit)?

> Research it against primary sources into rust/research/keyboard.md before porting what uses it

**D5** (dependency pyautogui): Which crate replaces pyautogui (used by 1 unit)?

> Research it against primary sources into rust/research/pyautogui.md before porting what uses it

