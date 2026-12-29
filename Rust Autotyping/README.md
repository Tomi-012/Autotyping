# Auto Typing By Mas Rori (Rust)

Porting murni Rust dari `Rekonstruksi` (`AutoTyping-Mas-Rori.exe`, `AutoTyping.recovered.pyc`, `launcher.py`, `interface.py`, `templates.py`, dan `themes.py`) ke satu binary Windows 64-bit tanpa ketergantungan Python.

## Menjalankan Aplikasi

Jalankan langsung:

```powershell
.\dist\AutoTyping-Mas-Rori.exe
```

Ukuran, judul jendela (`Auto Typing By Mas Rori`), ikon (`Logo Mas Rori.ico`), tema (`Oranye Hitam` dan `Default`), 3 tab (`Bot Typing`, `Pengaturan`, `Template`), perilaku pengetikan (`char`, `batch`, `keyboard`), dan lokasi penyimpanan data kompatibel 100% dengan aplikasi asli:

- `%APPDATA%\AutoTyping Mas Rori\templates.json`
- `%APPDATA%\AutoTyping Mas Rori\theme.json`

## Membangun Ulang

```powershell
cargo build --release --bin autotyping_mas_rori
```

## Verifikasi

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --release
python verify\compare.py
```
