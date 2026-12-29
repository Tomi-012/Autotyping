<div align="center">

# Auto Typing by Mas Rori

**Tulis sekali, gunakan kembali kapan saja.**

Aplikasi desktop Windows 64-bit untuk mengetik teks secara otomatis ke aplikasi aktif, lengkap dengan pengelola template lokal dan dua pilihan tema — tersedia dalam edisi **Rust Murni (Native)** dan **Python 3.12 (Rekonstruksi)**.

![Platform](https://img.shields.io/badge/Platform-Windows%2064--bit-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![Rust](https://img.shields.io/badge/Edisi%20Rust-Native%20Standalone-FF7624?style=for-the-badge&logo=rust&logoColor=white)
![Python](https://img.shields.io/badge/Edisi%20Python-3.12%20%2B%20Tkinter-3776AB?style=for-the-badge&logo=python&logoColor=white)
![Parity](https://img.shields.io/badge/Trace%20Parity-74%2F74%20Match-2E7D32?style=for-the-badge)

[Tampilan Aplikasi](#tampilan-lengkap-aplikasi) · [Perbandingan Edisi](#perbandingan-edisi-rust-vs-python) · [Fitur Utama](#fitur-utama) · [Mulai Menggunakan](#mulai-menggunakan) · [Metode Pengetikan](#metode-pengetikan) · [Penyimpanan Data](#penyimpanan-data) · [Struktur Proyek](#struktur-proyek)

</div>

---

## Ringkasan Proyek

**Auto Typing by Mas Rori** membantu mengetikkan teks panjang atau berulang secara otomatis ke jendela aplikasi yang sedang aktif. Tulis teks di tab **Bot Typing**, atur hitungan mundur, klik **Mulai Mengetik**, lalu arahkan kursor ke kolom tujuan.

Repositori ini memuat dua edisi aplikasi yang **100% kompatibel satu sama lain** (baik tampilan, perilaku pengetikan, maupun format file data di `%APPDATA%`):

1. **[Rust Autotyping](Rust%20Autotyping/README.md)** — Porting ulang 100% ke **Rust murni** (binary tunggal Windows native tanpa ekstraksi runtime Python, hasil analisis REA + alur kerja `rust-anything`).
2. **[Rekonstruksi](Rekonstruksi/README.md)** — Edisi **Python 3.12 + Tkinter + PyInstaller** yang menjalankan bytecode mesin pengetikan asli (`AutoTyping.recovered.pyc`) bersama modul antarmuka, template, dan tema.

---

## Tampilan Lengkap Aplikasi

Kedua edisi membawa antarmuka yang identik pada ketiga tab (**Bot Typing**, **Pengaturan**, **Template**) serta dua tema (**Oranye Hitam** sebagai bawaan awal dan **Default**).

### Tema Oranye Hitam (Bawaan Awal)

| Bot Typing | Pengaturan | Template |
| :---: | :---: | :---: |
| <img src="Rust%20Autotyping/assets/dark-bot-typing.png" alt="Bot Typing - Tema Oranye Hitam" width="100%"> | <img src="Rust%20Autotyping/assets/dark-pengaturan.png" alt="Pengaturan - Tema Oranye Hitam" width="100%"> | <img src="Rust%20Autotyping/assets/dark-template.png" alt="Template - Tema Oranye Hitam" width="100%"> |

### Tema Default

| Bot Typing | Pengaturan | Template |
| :---: | :---: | :---: |
| <img src="Rust%20Autotyping/assets/default-bot-typing.png" alt="Bot Typing - Tema Default" width="100%"> | <img src="Rust%20Autotyping/assets/default-pengaturan.png" alt="Pengaturan - Tema Default" width="100%"> | <img src="Rust%20Autotyping/assets/default-template.png" alt="Template - Tema Default" width="100%"> |

> Tampilan tangkapan layar terpisah khusus edisi Tkinter dapat dilihat di [Rekonstruksi/README.md](Rekonstruksi/README.md#tampilan-lengkap-aplikasi), dan khusus edisi Rust di [Rust Autotyping/README.md](Rust%20Autotyping/README.md#tampilan-lengkap-aplikasi).

---

## Perbandingan Edisi: Rust vs Python

| Aspek | Edisi Rust (`Rust Autotyping/`) | Edisi Python (`Rekonstruksi/`) |
| --- | --- | --- |
| **Executable Siap Pakai** | [`Rust Autotyping/dist/AutoTyping-Mas-Rori.exe`](Rust%20Autotyping/dist/AutoTyping-Mas-Rori.exe) | [`Rekonstruksi/dist/AutoTyping-Mas-Rori.exe`](Rekonstruksi/dist/AutoTyping-Mas-Rori.exe) |
| **Ukuran Binary** | ~16,0 MB (native standalone) | ~21,5 MB (bundel PyInstaller onefile) |
| **Teknologi** | Rust (edition 2024), `eframe`/`egui` custom Tk-style, Win32 `SendInput` | Python 3.12, Tkinter/ttk, `pyautogui`, `keyboard`, bytecode `.pyc` |
| **Startup** | Instan (tanpa ekstraksi `_MEIPASS`) | Ekstraksi sementara PyInstaller saat dibuka |
| **Source Code Pengetikan** | Terbuka & terbaca penuh ([`src/engine.rs`](Rust%20Autotyping/src/engine.rs)) | Bytecode terkompilasi (`AutoTyping.recovered.pyc`) |
| **Kesesuaian Perilaku** | **74/74** golden trace cocok 100% + tes `SendInput` nyata **PASS** | Referensi perilaku asli |
| **Kompatibilitas Data** | Membaca & menulis file JSON yang sama persis (byte-identik) | `%APPDATA%\AutoTyping Mas Rori\*.json` |
| **Dokumentasi Lengkap** | [Baca README Rust Autotyping](Rust%20Autotyping/README.md) | [Baca README Rekonstruksi](Rekonstruksi/README.md) |

---

## Fitur Utama

- **Tiga Metode Pengetikan Otomatis:** *Karakter*, *Batch*, dan *Keyboard API* (mendukung teks multi-baris, simbol, hingga Unicode/emoji).
- **Hitung Mundur Fleksibel:** Pengaturan jeda awal `1–10` detik sebelum mengetik agar kamu sempat memindahkan fokus kursor ke aplikasi tujuan.
- **Kontrol Kecepatan Presisi:** Atur *delay per karakter*, *ukuran batch*, dan *delay antar batch* langsung dari tab **Pengaturan**.
- **Manajemen Template Lokal:** Buat, simpan, ubah, hapus, dan muat ulang teks berulang dari tab **Template** maupun pemilih cepat di tab **Bot Typing**.
- **Dua Tema Persisten:** Beralih seketika antara **Oranye Hitam** dan **Default**; pilihan terakhir otomatis tersimpan.
- **Always On Top (`Selalu di atas`):** Jendela tetap melayang di atas aplikasi lain agar mudah dijangkau saat berpindah fokus.
- **Kontrol Aksi Lengkap:** Tombol **Mulai Mengetik**, **Berhenti** (menghentikan proses di tengah jalan), dan **Bersihkan**, lengkap dengan bilah status langsung di bawah jendela.

---

## Mulai Menggunakan

### 1. Jalankan Langsung (Tanpa Instalasi)

Pilih salah satu executable Windows 64-bit berikut:

- **Direkomendasikan (Rust Native):** [`Rust Autotyping/dist/AutoTyping-Mas-Rori.exe`](Rust%20Autotyping/dist/AutoTyping-Mas-Rori.exe)
- **Referensi (Python/Tkinter):** [`Rekonstruksi/dist/AutoTyping-Mas-Rori.exe`](Rekonstruksi/dist/AutoTyping-Mas-Rori.exe)

### 2. Mengetik Teks Otomatis

1. Buka `AutoTyping-Mas-Rori.exe`.
2. Ketik atau tempel teks di kotak **Masukkan Teks Untuk Diketik:** pada tab **Bot Typing**.
3. Atur jeda **Mulai setelah ... detik** (bawaan `3` detik), dan sesuaikan metode pengetikan di tab **Pengaturan** bila perlu.
4. Klik **Mulai Mengetik**, lalu segera klik kolom teks di aplikasi tujuan sebelum hitungan mundur habis.
5. Klik **Berhenti** kapan saja untuk membatalkan pengetikan.

> **Tips:** Aplikasi mengirimkan input langsung ke jendela Windows yang sedang aktif (fokus). Pastikan kursor berada di kolom input tujuan sebelum hitungan mundur selesai.

### 3. Mengelola Template

1. Buka tab **Template**, isi **Nama** dan isi teks template, lalu klik **Simpan**.
2. Untuk memakai template dengan cepat, buka tab **Bot Typing**, pilih template di dropdown **Template:**, lalu klik **Tampilkan** (atau klik **Tampilkan di Bot Typing** langsung dari tab Template).
3. Untuk memperbarui template, pilih namanya pada **Pilih template tersimpan:**, ubah teksnya, lalu klik **Simpan**. Gunakan **Baru** untuk mengosongkan form, dan **Hapus** untuk menghapus template terpilih.

---

## Metode Pengetikan

| Metode | Nilai Internal | Cara Kerja | Pengaturan Terkait |
| --- | :---: | --- | --- |
| **Karakter (lambat tapi stabil)** | `char` | Mengirim 1 karakter per langkah melalui jalur virtual-key (`pyautogui` / Win32 `VkKeyScanW` + jeda 0,1 dtk + fail-safe 4 sudut layar). | Delay per karakter (`0.0001–0.1` dtk, bawaan `0.001`) |
| **Batch (cepat, sedikit buffer)** | `batch` | Memecah teks per kelompok karakter lalu mengirim tiap potongan melalui jalur `pyautogui` / Win32 VK. | Ukuran batch (`5–50` karakter, bawaan `20`) & Delay antar batch (`0.001–0.1` dtk, bawaan `0.005`) |
| **Keyboard API (sangat cepat)** | `keyboard` | Mengirim karakter langsung sebagai event keyboard Unicode (`keyboard.write` / Win32 `KEYEVENTF_UNICODE`) tanpa delay antar karakter. | Tidak memakai delay karakter atau batch |

---

## Penyimpanan Data

Kedua edisi menggunakan folder penyimpanan yang sama persis di Windows sehingga kamu bebas berpindah antara edisi Rust dan Python tanpa kehilangan data:

```text
%APPDATA%\AutoTyping Mas Rori\
├── templates.json   # Daftar template tersimpan (UTF-8, versi 1, urutan terjaga)
└── theme.json       # Preferensi tema aktif ("dark" atau "default")
```

- Penulisan file dilakukan secara **atomik** (tulis ke file sementara, `fsync`, lalu ganti file tujuan) agar data tidak rusak saat terjadi gangguan.
- Bila `templates.json` rusak atau formatnya tidak dikenali, aplikasi menampilkan dialog error dan **tidak menimpa** file tersebut sampai diperbaiki.
- Cadangkan folder `%APPDATA%\AutoTyping Mas Rori\` bila ingin memindahkan template ke komputer lain.

---

## Struktur Proyek

```text
Autotyping/
├── README.md                          # Dokumentasi utama repositori (file ini)
├── .gitignore                         # Pengecualian build cache Rust & __pycache__
├── Analisis_REA/                      # Catatan analisis REA historis
├── Rekonstruksi/                      # Edisi Python 3.12 + Tkinter + PyInstaller
│   ├── README.md                      # Dokumentasi lengkap edisi Rekonstruksi
│   ├── assets/                        # 6 tangkapan layar edisi Tkinter (2 tema × 3 tab)
│   ├── dist/
│   │   ├── AutoTyping-Mas-Rori.exe    # Binary siap pakai edisi Python
│   │   └── AutoTyping-Rekonstruksi.exe
│   ├── AutoTyping.recovered.pyc       # Bytecode mesin pengetikan Python 3.12
│   ├── launcher.py                    # Titik masuk & pemuat bytecode
│   ├── interface.py                   # Tata letak tab Bot Typing & Pengaturan
│   ├── templates.py                   # Panel & persistensi template lokal
│   ├── themes.py                      # Manajemen tema Oranye Hitam & Default
│   ├── Logo Mas Rori.ico              # Ikon aplikasi
│   └── requirements-lock.txt          # Kunci versi dependensi Python
└── Rust Autotyping/                   # Edisi Rust Murni (Native Windows 64-bit)
    ├── README.md                      # Dokumentasi lengkap edisi Rust
    ├── assets/                        # 6 tangkapan layar edisi Rust (2 tema × 3 tab)
    ├── dist/
    │   └── AutoTyping-Mas-Rori.exe    # Binary siap pakai edisi Rust (~16,0 MB)
    ├── src/
    │   ├── main.rs                    # Titik masuk aplikasi & konfigurasi viewport/ikon
    │   ├── lib.rs                     # Ekspor modul pustaka internal
    │   ├── engine.rs                  # Mesin pengetikan & unit test
    │   ├── input.rs                   # Implementasi Win32 SendInput (VK & Unicode)
    │   ├── store.rs                   # Persistensi atomik JSON (templates & theme)
    │   ├── widgets.rs                 # Komponen UI custom bergaya Tkinter (dark & vista)
    │   ├── app.rs                     # Integrasi antarmuka 3 tab & state aplikasi
    │   └── bin/                       # Binary utilitas verifikasi (replay & sendtest)
    ├── build.rs                       # Penanaman resource ikon PE Windows
    ├── tests/                         # Integration test format file & kompatibilitas Python
    ├── verify/                        # Suite perbandingan golden trace (74 kasus) & uji E2E
    ├── ref/                           # Hasil disassembly & rencana migrasi rust-anything
    ├── Cargo.toml                     # Manifest dependensi Rust
    ├── Cargo.lock                     # Kunci versi crate Rust
    └── Logo Mas Rori.ico              # Ikon aplikasi
```

---

## Ringkasan Build & Verifikasi

Untuk detail langkah kompilasi dan pengujian lengkap masing-masing edisi, buka dokumentasi di foldernya:

- **Edisi Rust (Native):** lihat [Rust Autotyping/README.md](Rust%20Autotyping/README.md) — telah teruji dengan `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --release` (`15/15`), `verify/compare.py` (`74/74` golden trace cocok), dan `verify/e2e_verify.py` (uji kirim tombol nyata `SendInput` ke jendela Windows).
- **Edisi Python (Rekonstruksi):** lihat [Rekonstruksi/README.md](Rekonstruksi/README.md) — panduan setup `.venv` Python 3.12 dan build PyInstaller `--onefile --windowed`.

---

## Catatan Penggunaan

- Pengiriman tombol bergantung pada fokus jendela aktif dan perilaku masing-masing aplikasi tujuan (termasuk layout keyboard sistem pada mode `Karakter`/`Batch`).
- Mode **Karakter** dan **Batch** mempertahankan fail-safe khas `pyautogui`: menggerakkan kursor mouse ke salah satu dari 4 sudut layar utama akan langsung membatalkan pengiriman input.
- Sesuai prinsip porting `rust-anything` (*port keeps behavior, bugs included*), seluruh perilaku asli mesin pengetikan dipertahankan secara konsisten antara edisi `Rekonstruksi` dan `Rust Autotyping`.
