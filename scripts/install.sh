#!/usr/bin/env bash
set -euo pipefail

APP_NAME="VIDNEXT"
BIN_NAME="vidnext"
APP_ID="id.ryuarata.Vidnext"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
LOCAL_BIN="${HOME}/.local/bin"
LOCAL_APPS="${HOME}/.local/share/applications"
LOCAL_ICONS="${HOME}/.local/share/icons/hicolor/scalable/apps"
DESKTOP_DIR="$(command -v xdg-user-dir >/dev/null 2>&1 && xdg-user-dir DESKTOP 2>/dev/null || echo "${HOME}/Desktop")"

SHORTCUT_CHOICE=""
for arg in "$@"; do
    case "$arg" in
        --with-shortcut) SHORTCUT_CHOICE="y" ;;
        --no-shortcut) SHORTCUT_CHOICE="n" ;;
        -h|--help)
            echo "Usage: ./install.sh [--with-shortcut | --no-shortcut]"
            exit 0
            ;;
    esac
done

echo "=========================================="
echo "   Installer ${APP_NAME} (Offline Video Player)"
echo "=========================================="
echo ""

# 1. Check for pre-built binary or build from source
PREBUILT_BIN="${REPO_ROOT}/${BIN_NAME}"
RELEASE_BIN="${REPO_ROOT}/target/release/${BIN_NAME}"

if [ -f "$PREBUILT_BIN" ]; then
    echo "[1/4] Binary pre-built terdeteksi (lewati compile Rust)..."
    SOURCE_BIN="$PREBUILT_BIN"
else
    missing=()
    for cmd in cargo rustc pkg-config ffmpeg; do
        if ! command -v "$cmd" >/dev/null 2>&1; then
            missing+=("$cmd")
        fi
    done

    if ! pkg-config --exists gtk4 2>/dev/null; then
        missing+=("gtk4-dev")
    fi
    if ! pkg-config --exists mpv 2>/dev/null; then
        missing+=("libmpv-dev")
    fi

    if [ ${#missing[@]} -gt 0 ]; then
        echo "Error: Dependensi berikut belum terpasang: ${missing[*]}"
        echo ""
        echo "Contoh perintah install dependensi:"
        echo "  Arch Linux : sudo pacman -S rust gtk4 mpv ffmpeg pkgconf"
        echo "  Ubuntu/Deb : sudo apt install cargo rustc libgtk-4-dev libmpv-dev ffmpeg pkg-config"
        echo "  Fedora     : sudo dnf install rust cargo gtk4-devel mpv-libs-devel ffmpeg pkgconf-pkg-config"
        echo "  macOS      : brew install rust gtk4 mpv ffmpeg pkg-config"
        exit 1
    fi

    echo "[1/4] Membangun binary release ${APP_NAME}..."
    cd "$REPO_ROOT"
    cargo build --release
    SOURCE_BIN="$RELEASE_BIN"
fi

# 2. Install binary, uninstaller, icons, and desktop entry
echo "[2/4] Memasang aplikasi ke ${LOCAL_BIN} dan menu desktop..."
mkdir -p "$LOCAL_BIN" "$LOCAL_APPS" "$LOCAL_ICONS"

rm -f "${LOCAL_BIN}/${BIN_NAME}"
cp "$SOURCE_BIN" "${LOCAL_BIN}/${BIN_NAME}"
chmod +x "${LOCAL_BIN}/${BIN_NAME}"

# Install standalone uninstaller command so app can always be removed cleanly
rm -f "${LOCAL_BIN}/${BIN_NAME}-uninstall"
cp "${SCRIPT_DIR}/uninstall.sh" "${LOCAL_BIN}/${BIN_NAME}-uninstall"
chmod +x "${LOCAL_BIN}/${BIN_NAME}-uninstall"

# Install icons
cp "${REPO_ROOT}/assets/vidnext-icon.svg" "${LOCAL_ICONS}/${BIN_NAME}.svg"
cp "${REPO_ROOT}/assets/vidnext-icon.svg" "${LOCAL_ICONS}/${APP_ID}.svg"

# Write .desktop entry for launcher/search
DESKTOP_FILE="${LOCAL_APPS}/${BIN_NAME}.desktop"
cat > "$DESKTOP_FILE" <<EOF
[Desktop Entry]
Type=Application
Name=${APP_NAME}
GenericName=Offline Video Player
Comment=Offline Video Library & Media Player
Exec=${LOCAL_BIN}/${BIN_NAME}
Icon=${BIN_NAME}
Terminal=false
Categories=AudioVideo;Video;Player;
Keywords=video;player;offline;mkv;mp4;vidnext;
StartupWMClass=${APP_ID}
StartupNotify=true
Actions=Uninstall;

[Desktop Action Uninstall]
Name=Hapus ${APP_NAME}
Exec=${LOCAL_BIN}/${BIN_NAME}-uninstall
EOF
chmod 644 "$DESKTOP_FILE"

# Refresh desktop & icon caches
echo "[3/4] Memperbarui database aplikasi & ikon..."
update-desktop-database "$LOCAL_APPS" >/dev/null 2>&1 || true
gtk-update-icon-cache -f "${HOME}/.local/share/icons/hicolor" >/dev/null 2>&1 || true

# 4. Optional Desktop shortcut prompt
echo "[4/4] Pengaturan shortcut Desktop"
if [ -z "$SHORTCUT_CHOICE" ]; then
    read -r -p "Apakah kamu ingin membuat shortcut ${APP_NAME} di Desktop? [y/N]: " SHORTCUT_CHOICE
fi

if [[ "${SHORTCUT_CHOICE}" =~ ^[Yy]$ ]]; then
    mkdir -p "$DESKTOP_DIR"
    cp "$DESKTOP_FILE" "${DESKTOP_DIR}/${BIN_NAME}.desktop"
    chmod +x "${DESKTOP_DIR}/${BIN_NAME}.desktop"
    if command -v gio >/dev/null 2>&1; then
        gio set "${DESKTOP_DIR}/${BIN_NAME}.desktop" metadata::trusted true >/dev/null 2>&1 || true
    fi
    echo "  -> Shortcut Desktop dibuat di ${DESKTOP_DIR}/${BIN_NAME}.desktop"
else
    echo "  -> Pembuatan shortcut Desktop dilewati."
fi

echo ""
echo "${APP_NAME} berhasil dipasang!"
echo "  - Buka lewat menu/search desktop: cari \"${APP_NAME}\""
echo "  - Atau jalankan dari terminal: ${BIN_NAME}"
echo "  - Untuk menghapus aplikasi: ${BIN_NAME}-uninstall (atau ./uninstall.sh)"
if [[ ":${PATH}:" != *":${LOCAL_BIN}:"* ]]; then
    echo ""
    echo "Catatan: ${LOCAL_BIN} belum ada di PATH terminal kamu."
    echo "Tambahkan ke ~/.bashrc atau ~/.zshrc jika ingin memanggil '${BIN_NAME}' langsung:"
    echo "  export PATH=\"\$HOME/.local/bin:\$PATH\""
fi
