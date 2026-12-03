# VIDNEXT

Pemutar video offline desktop yang ringan dan modern, dibangun menggunakan **Rust**, **GTK4**, dan **libmpv** dengan tema **Dark Mode + Maroon/Crimson**.

## Fitur Utama

- **Koleksi Folder Video**: Memindai folder sumber video secara otomatis dengan thumbnail preview (via `ffmpeg`) dan pengurutan episode pintar lintas format (`MP4`, `MKV`, `WebM`, `AVI`, `MOV`, dll.).
- **Custom Thumbnail Folder**: Ubah thumbnail folder dengan gambar sendiri lengkap dengan editor **crop & atur posisi 16:9**.
- **Pemutar Video Terintegrasi (`libmpv` OpenGL)**:
  - Layout watch ala YouTube dengan playlist episode di sisi kanan.
  - Kontrol **Play/Pause** (klik tengah video atau `Space`), **Seek** (`←`/`→`), **Volume** (`↑`/`↓`), **Mute** (`M`), **Fullscreen** (`F`), **Kecepatan Putar** (`0.75×` – `2.0×`), serta switcher track **Sub** & **Audio** untuk file `.mkv`.
  - **Auto-Hide** bar kontrol saat mouse diam dan **Auto-Play** episode berikutnya.
- **Simpan Progres Tontonan**: Otomatis menyimpan menit terakhir, menampilkan pilihan **Lanjutkan** atau **Mulai dari Awal**, badge **`✓ Selesai`**, serta klik kanan kartu video untuk tandai selesai / reset progres manual.
- **Pengaturan Tersimpan**: Atur folder sumber, lompatan seek, langkah volume, animasi, dan auto-play yang tersimpan otomatis.

## Instalasi Mudah (Tanpa Install Rust)

1. Buka halaman **[Releases](https://github.com/RyuArata/VIDNEXT/releases/latest)** di repository ini.
2. Di bagian **Assets**, download paket sesuai OS *(bukan `Source code`)*:
   - **Windows (Paling Mudah — Installer `.exe`)**: download **`VIDNEXT-Setup-x86_64.exe`**, lalu **klik dua kali** untuk install langsung lewat wizard Windows (tanpa terminal; tersedia opsi buat shortcut Desktop & terdaftar di *Installed Apps*).
   - **Windows (Portable / PowerShell ZIP)**: download **`VIDNEXT-windows-x86_64.zip`** → ekstrak → jalankan PowerShell:
     ```powershell
     powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1
     ```
     *(Semua DLL GTK4, libmpv, dan FFmpeg sudah termasuk di dalam kedua paket.)*
   - **Linux**: download **`VIDNEXT-linux-x86_64.tar.gz`** → ekstrak → jalankan:
     ```bash
     chmod +x scripts/install.sh scripts/uninstall.sh
     ./scripts/install.sh
     ```
     *(Pastikan `gtk4`, `mpv`, dan `ffmpeg` sudah terpasang di sistem.)*

---

## Build & Install dari Source

### Dependensi Sistem

- **Rust & Cargo** (`rustc`, `cargo`)
- **GTK4** development library (`gtk4`)
- **libmpv** (`mpv`)
- **FFmpeg** (`ffmpeg`, untuk generate thumbnail video)

Contoh instalasi dependensi:

```bash
# Arch Linux
sudo pacman -S rust gtk4 mpv ffmpeg pkgconf

# Ubuntu / Debian
sudo apt install cargo rustc libgtk-4-dev libmpv-dev ffmpeg pkg-config

# Fedora
sudo dnf install rust cargo gtk4-devel mpv-libs-devel ffmpeg pkgconf-pkg-config

# macOS (Homebrew)
brew install rust gtk4 mpv ffmpeg pkg-config
```

## Instalasi

### Linux & macOS

```bash
git clone https://github.com/RyuArata/VIDNEXT.git
cd VIDNEXT
chmod +x scripts/install.sh scripts/uninstall.sh
./scripts/install.sh
```

### Windows (PowerShell)

Pastikan `gtk4`, `libmpv`, `ffmpeg`, dan `Rust` sudah terpasang (mis. via MSYS2/gvsbuild + `PKG_CONFIG_PATH`), lalu jalankan:

```powershell
git clone https://github.com/RyuArata/VIDNEXT.git
cd VIDNEXT
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1
```

Saat proses instalasi:
- Binary akan dibangun (`cargo build --release`) dan dipasang ke lokasi aplikasi lokal (`~/.local/bin/vidnext` di Linux/macOS atau `%LOCALAPPDATA%\VIDNEXT\vidnext.exe` di Windows).
- Aplikasi akan terdaftar di menu/search sistem (`.desktop` di Linux, Start Menu + Installed Apps di Windows).
- Installer akan menawarkan opsi **membuat shortcut di Desktop (`[y/N]`)** yang bisa kamu terima atau tolak (atau gunakan `--with-shortcut` / `--no-shortcut` di `scripts/install.sh`, maupun `-WithShortcut` / `-NoShortcut` di `scripts/install.ps1`).

## Menghapus Aplikasi (Uninstall)

- **Linux / macOS**: klik kanan ikon **VIDNEXT** di app launcher → **Hapus VIDNEXT**, jalankan `vidnext-uninstall`, atau `./scripts/uninstall.sh`
- **Windows**: hapus lewat **Settings → Installed Apps → VIDNEXT**, atau jalankan `.\scripts\uninstall.ps1`

## Shortcut Keyboard di Player

| Tombol | Aksi |
| :--- | :--- |
| `Space` / Klik video | Play / Pause |
| `←` / `→` | Mundur / Maju (default 5 detik, bisa diatur) |
| `↑` / `↓` | Volume naik / turun (default 5, bisa diatur) |
| `M` | Mute / Unmute |
| `F` | Masuk / Keluar Fullscreen |
| `Esc` | Keluar Fullscreen / Kembali ke folder |
