#!/usr/bin/env bash
set -euo pipefail

APP_NAME="VIDNEXT"
BIN_NAME="vidnext"
APP_ID="id.ryuarata.Vidnext"

LOCAL_BIN="${HOME}/.local/bin"
LOCAL_APPS="${HOME}/.local/share/applications"
LOCAL_ICONS="${HOME}/.local/share/icons/hicolor/scalable/apps"
DESKTOP_DIR="$(command -v xdg-user-dir >/dev/null 2>&1 && xdg-user-dir DESKTOP 2>/dev/null || echo "${HOME}/Desktop")"

echo "Menghapus instalasi ${APP_NAME}..."

rm -f "${LOCAL_BIN}/${BIN_NAME}"
rm -f "${LOCAL_BIN}/${BIN_NAME}-uninstall"
rm -f "${LOCAL_APPS}/${BIN_NAME}.desktop"
rm -f "${LOCAL_ICONS}/${BIN_NAME}.svg"
rm -f "${LOCAL_ICONS}/${APP_ID}.svg"
rm -f "${DESKTOP_DIR}/${BIN_NAME}.desktop"

update-desktop-database "$LOCAL_APPS" >/dev/null 2>&1 || true
gtk-update-icon-cache -f "${HOME}/.local/share/icons/hicolor" >/dev/null 2>&1 || true

read -r -p "Hapus juga data konfigurasi & cache thumbnail? [y/N]: " PURGE_DATA
if [[ "${PURGE_DATA}" =~ ^[Yy]$ ]]; then
    rm -rf "${HOME}/.config/crimson-player"
    rm -rf "${HOME}/.cache/crimson-player"
    echo "  -> Konfigurasi & cache thumbnail dihapus."
else
    echo "  -> Konfigurasi & progres tontonan tetap disimpan."
fi

echo "${APP_NAME} berhasil dihapus dari sistem."
