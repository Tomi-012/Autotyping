<div align="center">

# Auto Typing by Mas Rori — Edisi Rekonstruksi (Python + Tkinter)

**Aplikasi desktop Windows berbasis Python 3.12, Tkinter/ttk, dan bytecode mesin pengetikan hasil ekstraksi REA.**

![Platform](https://img.shields.io/badge/Platform-Windows%2064--bit-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![Python](https://img.shields.io/badge/Python-3.12-3776AB?style=for-the-badge&logo=python&logoColor=white)
![GUI](https://img.shields.io/badge/GUI-Tkinter%20%2F%20ttk-FF7624?style=for-the-badge)
![Packager](https://img.shields.io/badge/Build-PyInstaller%206.22-444444?style=for-the-badge)

[Kembali ke Root README](../README.md) · [Tampilan Lengkap](#tampilan-lengkap-aplikasi) · [Arsitektur Modul](#arsitektur-modul) · [Cara Build](#menjalankan-dan-membangun-ulang-dari-source) · [Edisi Rust](../Rust%20Autotyping/README.md)

</div>

---

## Tentang Folder Ini

Folder `Rekonstruksi/` berisi versi Python 3.12 dari **Auto Typing by Mas Rori**. Mesin pengetikan intinya dijalankan langsung dari bytecode hasil pemulihan REA ([`AutoTyping.recovered.pyc`](AutoTyping.recovered.pyc)), sementara antarmuka modern bertab, fitur pengelola template lokal, dan sistem dua tema dibangun ulang dalam kode Python yang bersih dan mudah dibaca (`launcher.py`, `interface.py`, `templates.py`, `themes.py`).

Executable siap pakai tersedia di [`dist/AutoTyping-Mas-Rori.exe`](dist/AutoTyping-Mas-Rori.exe) (~21,5 MB, Windows 64-bit).

---

## Tampilan Lengkap Aplikasi

### Tema Oranye Hitam (`rori-dark`)

Tema aktif saat pertama kali dibuka. Menggunakan palet gelap `#111111` / `#202020` / `#292929` dengan aksen oranye `#ff7624` berbasis gaya `clam`.

| Bot Typing | Pengaturan | Template |
| :---: | :---: | :---: |
| <img src="assets/dark-bot-typing.png" alt="Rekonstruksi - Bot Typing (Oranye Hitam)" width="100%"> | <img src="assets/dark-pengaturan.png" alt="Rekonstruksi - Pengaturan (Oranye Hitam)" width="100%"> | <img src="assets/dark-template.png" alt="Rekonstruksi - Template (Oranye Hitam)" width="100%"> |

### Tema Default (`vista`)

Tema bawaan sistem Windows dengan tombol aksi berwarna klasik (`#4CAF50`, `#F44336`, `#2196F3`) berbevel timbul (`RAISED`).

| Bot Typing | Pengaturan | Template |
| :---: | :---: | :---: |
| <img src="assets/default-bot-typing.png" alt="Rekonstruksi - Bot Typing (Default)" width="100%"> | <img src="assets/default-pengaturan.png" alt="Rekonstruksi - Pengaturan (Default)" width="100%"> | <img src="assets/default-template.png" alt="Rekonstruksi - Template (Default)" width="100%"> |

---

## Arsitektur Modul

| File | Peran & Tanggung Jawab |
| --- | --- |
| [`launcher.py`](launcher.py) | Titik masuk aplikasi. Memuat bytecode [`AutoTyping.recovered.pyc`](AutoTyping.recovered.pyc) via `marshal.loads`, menyuntikkan `create_widgets` dari `interface.py`, mengatur judul `Auto Typing By Mas Rori`, ukuran `560×500` (`minsize 480×420`), ikon `Logo Mas Rori.ico`, lalu memasang panel template dan tema. |
| [`AutoTyping.recovered.pyc`](AutoTyping.recovered.pyc) | Bytecode CPython 3.12 (magic `3531`, 13 code object) berisi kelas `AutoTypingApp`: pengelolaan thread pengetikan, hitung mundur, 3 metode pengetikan (`type_char_by_char`, `type_by_batch`, `type_with_keyboard_api`), `stop_typing`, `clear_text`, dan `toggle_always_on_top`. |
| [`interface.py`](interface.py) | Membangun tata letak utama: `ttk.Notebook` dengan tab **Bot Typing** (editor `ScrolledText`, tombol aksi, checkbox *Selalu di atas*, spinbox hitung mundur) dan tab **Pengaturan** (dropdown metode pengetikan serta spinbox parameter Karakter & Batch), plus bilah status di bagian bawah. |
| [`templates.py`](templates.py) | Menambahkan baris pilih cepat **Template:** + tombol **Tampilkan** di tab Bot Typing serta tab **Template** lengkap (CRUD: Baru, Simpan, Hapus, Tampilkan di Bot Typing) dengan penyimpanan atomik JSON. |
| [`themes.py`](themes.py) | Menambahkan kotak **Tema** (`Oranye Hitam` / `Default`) di tab Pengaturan, membuat tema ttk kustom `rori-dark`, menyelaraskan warna widget `tk.Text`/`tk.Button` non-ttk, dan menyimpan preferensi tema ke disk. |
| [`Logo Mas Rori.ico`](Logo%20Mas%20Rori.ico) | Ikon aplikasi yang dipakai baik pada jendela Tkinter (`iconbitmap`) maupun resource ikon executable PyInstaller. |
| [`requirements-lock.txt`](requirements-lock.txt) | Daftar versi terkunci dependensi runtime & build (`PyAutoGUI==0.9.54`, `keyboard==0.13.5`, `pillow==13.0.0`, `pyinstaller==6.22.3`, dan turunannya). |

---

## Fitur & Pengaturan Bawaan

| Pengaturan | Bawaan | Rentang / Pilihan |
| --- | --- | --- |
| **Judul & Ukuran Jendela** | `Auto Typing By Mas Rori`, `560×500` | Minimum `480×420`, *resizable* |
| **Selalu di atas** | Aktif (`True`) | Aktif / Nonaktif (`-topmost`) |
| **Mulai setelah (hitung mundur)** | `3` detik | `1` – `10` detik |
| **Metode pengetikan** | `Batch (cepat, sedikit buffer)` | `char`, `batch`, `keyboard` |
| **Delay per karakter** | `0.001` detik | `0.0001` – `0.1` detik (step `0.001`) |
| **Ukuran batch** | `20` karakter | `5` – `50` karakter |
| **Delay antar batch** | `0.005` detik | `0.001` – `0.1` detik (step `0.001`) |
| **Tema** | `Oranye Hitam` (`dark`) | `Oranye Hitam` (`dark`) / `Default` (`default`) |

---

## Penyimpanan Data Lokal

Data disimpan dalam format JSON UTF-8 di folder profil Windows:

```text
%APPDATA%\AutoTyping Mas Rori\
├── templates.json   # {"version": 1, "templates": {"Nama": "Isi teks"}}
└── theme.json       # {"theme": "dark"} atau {"theme": "default"}
```

- Kedua file ditulis menggunakan file sementara + `os.fsync()` + `os.replace()` (atomik).
- Jika `templates.json` gagal dibaca atau formatnya tidak valid, aplikasi memunculkan dialog error dan menolak menimpa file sampai diperbaiki.
- File ini kompatibel 100% dengan edisi [Rust Autotyping](../Rust%20Autotyping/README.md).

---

## Menjalankan dan Membangun Ulang dari Source

### Menjalankan Langsung Tanpa Build

Dari folder `Rekonstruksi/`:

```powershell
# Buat virtual environment Python 3.12 (bila belum ada)
py -3.12 -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r requirements-lock.txt

# Jalankan aplikasi langsung dari launcher.py
.\.venv\Scripts\python.exe launcher.py
```

### Membangun Ulang File EXE (`PyInstaller`)

```powershell
.\.venv\Scripts\python.exe -m PyInstaller --noconfirm --onefile --windowed `
  --name AutoTyping-Mas-Rori `
  --icon "Logo Mas Rori.ico" `
  --add-data "AutoTyping.recovered.pyc;." `
  --add-data "Logo Mas Rori.ico;." `
  launcher.py
```

Output executable akan terbentuk di `dist\AutoTyping-Mas-Rori.exe`.

---

## Catatan Teknis

- **Asal Bytecode:** `AutoTyping.recovered.pyc` adalah bytecode CPython 3.12 (SHA-256 `19d2819698a23370020ef736c81bdba65e6d3e3a1e854800407754df9f4211a4`) yang dipulihkan melalui MCP REA; source `.py` asli untuk logika inti tersebut tidak tersedia.
- **Kelemahan Bawaan Logika Asli:** Worker pengetikan pada bytecode asli memanggil `status_label.config(...)` dan `.get()` variabel Tkinter dari background thread serta tidak memblokir pembuatan thread baru apabila tombol mulai ditekan segera setelah berhenti.
- **Alternatif Native Tanpa Python:** Jika menginginkan executable yang lebih ringkas, startup lebih cepat, dan seluruh source code mesin pengetikan terbuka penuh, gunakan edisi [Rust Autotyping](../Rust%20Autotyping/README.md).
