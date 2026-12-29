<div align="center">

# Auto Typing by Mas Rori — Edisi Rust (Native Standalone)

**Porting ulang 100% ke Rust murni dari edisi `Rekonstruksi` — satu file `.exe` Windows 64-bit tanpa runtime Python, dengan tampilan, perilaku pengetikan, dan format data yang identik.**

![Platform](https://img.shields.io/badge/Platform-Windows%2064--bit-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Edition%202024-FF7624?style=for-the-badge&logo=rust&logoColor=white)
![Clippy](https://img.shields.io/badge/Clippy-0%20Warnings-2E7D32?style=for-the-badge)
![Tests](https://img.shields.io/badge/Tests-15%2F15%20%7C%2074%2F74%20Traces-2E7D32?style=for-the-badge)

[Kembali ke Root README](../README.md) · [Tampilan Lengkap](#tampilan-lengkap-aplikasi) · [Arsitektur Kode](#arsitektur-kode-rust) · [Build & Uji](#membangun-dan-menjalankan-pengujian) · [Hasil Verifikasi](#hasil-verifikasi-lengkap) · [Edisi Python](../Rekonstruksi/README.md)

</div>

---

## Tentang Edisi Rust

Folder `Rust Autotyping/` adalah implementasi **100% Rust murni** dari **Auto Typing by Mas Rori**, dibangun melalui inspeksi artefak langsung terhadap [`Rekonstruksi/`](../Rekonstruksi/README.md) menggunakan **MCP REA** dan metodologi verifikasi **`rust-anything`**.

- **Satu Binary Native:** [`dist/AutoTyping-Mas-Rori.exe`](dist/AutoTyping-Mas-Rori.exe) (~16,0 MB) langsung berjalan tanpa mengekstrak Python, Tkinter, atau library eksternal.
- **Ikon PE Tertanam:** `build.rs` + `winresource` menanamkan [`Logo Mas Rori.ico`](Logo%20Mas%20Rori.ico) ke resource PE executable (1 icon group, 11 resource entries — identik dengan binary `Rekonstruksi`) sekaligus ikon jendela runtime.
- **UI Custom Bergaya Tkinter 1-to-1:** Seluruh widget (`TNotebook`, `ScrolledText` dengan scrollbar klasik, `TCombobox`, `TSpinbox`, tombol aksi bevel 3D, `TLabelframe`, checkbox, radio button) digambar presisi agar seragam dengan `Rekonstruksi` di kedua tema.
- **Kompatibilitas Data Penuh:** Menggunakan `%APPDATA%\AutoTyping Mas Rori\templates.json` dan `theme.json` dengan output JSON byte-identik terhadap Python.

---

## Tampilan Lengkap Aplikasi

### Tema Oranye Hitam (Bawaan Awal)

| Bot Typing | Pengaturan | Template |
| :---: | :---: | :---: |
| <img src="assets/dark-bot-typing.png" alt="Rust - Bot Typing (Oranye Hitam)" width="100%"> | <img src="assets/dark-pengaturan.png" alt="Rust - Pengaturan (Oranye Hitam)" width="100%"> | <img src="assets/dark-template.png" alt="Rust - Template (Oranye Hitam)" width="100%"> |

### Tema Default

| Bot Typing | Pengaturan | Template |
| :---: | :---: | :---: |
| <img src="assets/default-bot-typing.png" alt="Rust - Bot Typing (Default)" width="100%"> | <img src="assets/default-pengaturan.png" alt="Rust - Pengaturan (Default)" width="100%"> | <img src="assets/default-template.png" alt="Rust - Template (Default)" width="100%"> |

---

## Arsitektur Kode Rust

| File / Folder | Tanggung Jawab |
| --- | --- |
| [`src/main.rs`](src/main.rs) | Titik masuk (`#![windows_subsystem = "windows"]`). Memuat ikon jendela dari `Logo Mas Rori.ico`, menyetel judul `Auto Typing By Mas Rori`, ukuran `560×500`, `minsize 480×420`, dan `AlwaysOnTop`. |
| [`src/app.rs`](src/app.rs) | State utama aplikasi, integrasi 3 tab (**Bot Typing**, **Pengaturan**, **Template**), dialog native (`rfd`), manajemen thread pengetikan, dan penerapan tema + font `Segoe UI` / `Segoe UI Bold`. |
| [`src/widgets.rs`](src/widgets.rs) | Pustaka widget custom di atas `egui` yang mereplikasi visual Tkinter (`rori-dark` clam & Windows `vista`): tab notebook tersambung, bingkai panel, combobox siku, spinbox terpadu, tombol bevel 3D, scrollbar permanen, `LabelFrame`, checkbox, dan radio button. |
| [`src/engine.rs`](src/engine.rs) | Porting penuh mesin pengetikan dari `AutoTyping.recovered.pyc`: trait `Host`, hitung mundur, `char`, `batch`, `keyboard`, `stop_typing`, parsing `IntVar`/`DoubleVar` ala Tcl/Tk, `py_strip` (termasuk `U+001C..U+001F`), serta 10 unit test. |
| [`src/input.rs`](src/input.rs) | Implementasi pengiriman tombol Win32 `SendInput`: jalur `pyautogui_write` (pemetaan `VkKeyScanW` + modifier Shift/Ctrl/Alt, jeda 0,1 detik, fail-safe 4 sudut layar utama) dan `keyboard_write` (`KEYEVENTF_UNICODE` + `\n`/`\x08` VK). Semua blok `unsafe` dilengkapi komentar `// SAFETY:`. |
| [`src/store.rs`](src/store.rs) | Pembacaan & penyimpanan atomik JSON (`templates.json` dengan `serde_json/preserve_order` agar urutan template terjaga, dan `theme.json`), memakai counter atomik unik untuk nama file sementara. |
| [`build.rs`](build.rs) | Build script `winresource` untuk menanamkan `Logo Mas Rori.ico` dan metadata produk (`Auto Typing By Mas Rori`) ke dalam PE Windows. |
| [`src/bin/replay.rs`](src/bin/replay.rs) | Harness replay untuk membandingkan output mesin pengetikan Rust melawan 74 golden trace aplikasi asli. |
| [`src/bin/sendtest.rs`](src/bin/sendtest.rs) | Binary utilitas uji kirim tombol Win32 `SendInput` nyata ke jendela target Windows. |
| [`tests/store.rs`](tests/store.rs) | Integration test round-trip byte-identik terhadap fixture JSON yang dihasilkan Python, urutan penyisipan, overwrite atomik, dan penanganan file rusak. |
| [`verify/`](verify/) | Suite verifikasi: generator kasus ([`make_cases.py`](verify/make_cases.py)), perekam golden trace Python ([`py_golden.py`](verify/py_golden.py)), pembanding ([`compare.py`](verify/compare.py)), dan uji E2E live Windows ([`e2e_verify.py`](verify/e2e_verify.py)). |
| [`ref/`](ref/) | Artefak analisis: disassembly bytecode [`dis.txt`](ref/dis.txt) dan rencana migrasi [`rust-anything-plan.md`](ref/rust-anything-plan.md). |

---

## Dependensi Utama (`Cargo.toml`)

| Crate | Kegunaan |
| --- | --- |
| `eframe` (`0.38.1`) | Framework window & rendering GUI native Windows |
| `windows-sys` (`0.101.0`) | Pemanggilan langsung Win32 API (`SendInput`, `VkKeyScanW`, `GetCursorPos`, `GetSystemMetrics`) |
| `serde_json` (`1.0.157`, `preserve_order`) | Serialisasi & deserialisasi JSON dengan mempertahankan urutan kunci seperti `dict` Python |
| `rfd` (`0.18.0`) | Dialog pesan native Windows (peringatan, error, dan konfirmasi hapus template) |
| `image` (`0.25.10`, fitur `ico`) | Dekode ikon `Logo Mas Rori.ico` untuk viewport runtime |
| `winresource` (`0.1.34`, build-dep) | Menanamkan ikon aplikasi & metadata versi ke resource PE `.exe` |

---

## Membangun dan Menjalankan Pengujian

### Prasyarat

- Windows 64-bit dengan toolchain **Rust** (MSVC target `x86_64-pc-windows-msvc`, diuji pada Rust `1.100.1`).
- Windows SDK (`rc.exe` — otomatis dideteksi oleh `winresource`).
- Python 3.12 (opsional, hanya bila ingin menjalankan skrip perbandingan `verify/`).

### Perintah Build Release

Dari folder `Rust Autotyping/`:

```powershell
# Kompilasi binary release utama
cargo build --release --bin autotyping_mas_rori

# Salin ke folder dist/ agar siap pakai
Copy-Item target\release\autotyping_mas_rori.exe dist\AutoTyping-Mas-Rori.exe -Force
```

### Perintah Pengujian & Kualitas Kode

```powershell
# 1. Cek format & linter ketat
cargo fmt --check
cargo clippy --all-targets -- -D warnings

# 2. Jalankan seluruh unit test (engine) & integration test (storage)
cargo test --release

# 3. Bandingkan 74 golden trace terhadap bytecode Rekonstruksi asli
cargo build --release --bin replay
python verify\compare.py

# 4. Uji kirim tombol Win32 SendInput nyata + uji jalankan GUI di kedua tema
cargo build --release --bin sendtest
python verify\e2e_verify.py
```

---

## Hasil Verifikasi Lengkap

| Pemeriksaan | Cakupan | Status |
| --- | --- | :---: |
| **`cargo fmt --check`** | Konsistensi format seluruh source Rust | **PASS** (`exit 0`) |
| **`cargo clippy --all-targets -- -D warnings`** | Audit statis ketat seluruh target (lib, bin, tests) | **PASS** (`0` warning) |
| **`cargo test --release` (lib)** | 10 unit test `src/engine.rs` (hitung mundur, `char`, `batch`, `keyboard`, stop tengah jalan, abort variabel buruk, `py_strip`) | **10/10 PASS** |
| **`cargo test --release` (tests/store)** | 5 integration test `tests/store.rs` (round-trip byte-identik Python, urutan kunci, overwrite atomik paralel, validasi versi & file rusak) | **5/5 PASS** |
| **Golden Trace Diff (`verify/compare.py`)** | Perbandingan trace lengkap terhadap eksekusi nyata `Rekonstruksi/AutoTyping.recovered.pyc` (ASCII, Unicode, emoji, teks kosong, stop, nilai negatif/invalid) | **74/74 MATCH** |
| **Live Win32 `SendInput` (`verify/e2e_verify.py`)** | Pengiriman tombol nyata ke jendela `Text` Windows pada mode `pyautogui`, `batch`, dan `keyboard` (termasuk `é`, `日本語`, `😀`, `\n`, `\t`) | **3/3 PASS** |
| **Live GUI & PE Icon Check** | Peluncuran binary `dist/AutoTyping-Mas-Rori.exe` pada tema `Oranye Hitam` & `Default` (isolated `APPDATA`), verifikasi judul, `TopMost=True`, 6 tangkapan layar semua tab, dan REA `inspect_pe_resources` (`1` icon group, `11` resources) | **PASS** |

---

## Penyimpanan Data

Identik dengan edisi Python di [`Rekonstruksi/`](../Rekonstruksi/README.md):

```text
%APPDATA%\AutoTyping Mas Rori\
├── templates.json   # Daftar template tersimpan (UTF-8, indent 2 spasi, urutan terjaga)
└── theme.json       # Preferensi tema aktif ("dark" atau "default")
```

Data lama yang pernah kamu simpan di edisi Python akan otomatis terbaca di edisi Rust, begitu pula sebaliknya.
