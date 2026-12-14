#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 kyhaotool and contributors.
# Laptop Health Check - Linux installer / uninstaller
# Usage:
#   ./install.sh              install for current user (~/.local)
#   ./install.sh --system     install system-wide (/usr/local, needs sudo)
#   ./install.sh --uninstall  remove the user installation
#   ./install.sh --uninstall --system  remove the system installation
set -euo pipefail

APP_NAME="laptop-health-check"
APP_DISPLAY="Laptop Health Check"
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

MODE="user"
UNINSTALL=0
for arg in "$@"; do
  case "$arg" in
    --system) MODE="system" ;;
    --user) MODE="user" ;;
    --uninstall) UNINSTALL=1 ;;
    -h|--help)
      sed -n '2,9p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "Unknown option: $arg" >&2
      exit 1
      ;;
  esac
done

if [[ "$MODE" == "system" ]]; then
  PREFIX="/usr/local"
  DATA_DIR="/usr/local/share"
  if [[ "$(id -u)" -ne 0 ]]; then
    echo "Cần quyền root. Chạy lại với: sudo $0 --system" >&2
    exit 1
  fi
else
  PREFIX="${HOME}/.local"
  DATA_DIR="${HOME}/.local/share"
fi

BIN_DIR="${PREFIX}/bin"
APP_DIR="${DATA_DIR}/applications"
ICON_DIR="${DATA_DIR}/icons/hicolor/scalable/apps"
PNG_DIR="${DATA_DIR}/icons/hicolor/256x256/apps"
METAINFO_DIR="${DATA_DIR}/metainfo"

if [[ "$UNINSTALL" -eq 1 ]]; then
  rm -f "${BIN_DIR}/${APP_NAME}"
  rm -f "${APP_DIR}/${APP_NAME}.desktop"
  rm -f "${ICON_DIR}/${APP_NAME}.svg"
  rm -f "${PNG_DIR}/${APP_NAME}.png"
  rm -f "${METAINFO_DIR}/com.kyhaotool.LaptopHealthCheck.metainfo.xml"
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" || true
  command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t -f "${DATA_DIR}/icons/hicolor" || true
  echo "Đã gỡ ${APP_DISPLAY} khỏi ${PREFIX}."
  exit 0
fi

if [[ ! -x "${SCRIPT_DIR}/${APP_NAME}" ]]; then
  echo "Không tìm thấy file binary '${APP_NAME}' cạnh install.sh." >&2
  echo "Hãy giải nén đầy đủ gói tar.gz rồi chạy lại." >&2
  exit 1
fi

install -d "${BIN_DIR}" "${APP_DIR}" "${ICON_DIR}" "${PNG_DIR}" "${METAINFO_DIR}"

install -m 755 "${SCRIPT_DIR}/${APP_NAME}" "${BIN_DIR}/${APP_NAME}"

if [[ -f "${SCRIPT_DIR}/${APP_NAME}.desktop" ]]; then
  install -m 644 "${SCRIPT_DIR}/${APP_NAME}.desktop" "${APP_DIR}/${APP_NAME}.desktop"
elif [[ -f "${SCRIPT_DIR}/packaging/linux/${APP_NAME}.desktop" ]]; then
  install -m 644 "${SCRIPT_DIR}/packaging/linux/${APP_NAME}.desktop" "${APP_DIR}/${APP_NAME}.desktop"
fi

if [[ -f "${SCRIPT_DIR}/${APP_NAME}.svg" ]]; then
  install -m 644 "${SCRIPT_DIR}/${APP_NAME}.svg" "${ICON_DIR}/${APP_NAME}.svg"
elif [[ -f "${SCRIPT_DIR}/packaging/icons/${APP_NAME}.svg" ]]; then
  install -m 644 "${SCRIPT_DIR}/packaging/icons/${APP_NAME}.svg" "${ICON_DIR}/${APP_NAME}.svg"
fi

if [[ -f "${SCRIPT_DIR}/${APP_NAME}.png" ]]; then
  install -m 644 "${SCRIPT_DIR}/${APP_NAME}.png" "${PNG_DIR}/${APP_NAME}.png"
elif [[ -f "${SCRIPT_DIR}/packaging/icons/${APP_NAME}.png" ]]; then
  install -m 644 "${SCRIPT_DIR}/packaging/icons/${APP_NAME}.png" "${PNG_DIR}/${APP_NAME}.png"
fi

if [[ -f "${SCRIPT_DIR}/com.kyhaotool.LaptopHealthCheck.metainfo.xml" ]]; then
  install -m 644 "${SCRIPT_DIR}/com.kyhaotool.LaptopHealthCheck.metainfo.xml" \
    "${METAINFO_DIR}/com.kyhaotool.LaptopHealthCheck.metainfo.xml"
elif [[ -f "${SCRIPT_DIR}/packaging/linux/com.kyhaotool.LaptopHealthCheck.metainfo.xml" ]]; then
  install -m 644 "${SCRIPT_DIR}/packaging/linux/com.kyhaotool.LaptopHealthCheck.metainfo.xml" \
    "${METAINFO_DIR}/com.kyhaotool.LaptopHealthCheck.metainfo.xml"
fi

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t -f "${DATA_DIR}/icons/hicolor" || true

echo "Đã cài ${APP_DISPLAY} vào ${BIN_DIR}/${APP_NAME}"
echo "Mở ứng dụng từ menu hệ thống hoặc chạy: ${APP_NAME}"
if [[ ":$PATH:" != *":${BIN_DIR}:"* ]]; then
  echo "Lưu ý: ${BIN_DIR} chưa có trong PATH. Thêm vào ~/.bashrc hoặc ~/.zshrc:"
  echo "  export PATH=\"${BIN_DIR}:\$PATH\""
fi
