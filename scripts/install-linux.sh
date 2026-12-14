#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 kyhaotool and contributors.
# Install Laptop Health Check on Linux (system-wide).
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/kyhaotool/laptop-health-check/main/scripts/install-linux.sh | sudo bash
set -euo pipefail

REPO="kyhaotool/laptop-health-check"
VERSION="${VERSION:-latest}"
ARCH="$(uname -m)"
case "$ARCH" in
  x86_64|amd64) ASSET_ARCH="x86_64" ;;
  *) echo "Unsupported arch: $ARCH" >&2; exit 1 ;;
esac

if [[ "$VERSION" == "latest" ]]; then
  URL="https://github.com/${REPO}/releases/latest/download"
  # resolve latest tag for asset name
  TAG=$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | grep -o '"tag_name": *"[^"]*"' | head -1 | cut -d'"' -f4)
else
  TAG="$VERSION"
  URL="https://github.com/${REPO}/releases/download/${TAG}"
fi

if [[ -z "${TAG:-}" ]]; then
  echo "Could not determine latest release tag." >&2
  exit 1
fi

VER="${TAG#v}"
ASSET="laptop-health-check-${VER}-linux-x86_64.tar.gz"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "Downloading ${URL}/${ASSET} ..."
curl -fL --retry 3 -o "$TMP/$ASSET" "${URL}/${ASSET}"

tar -xzf "$TMP/$ASSET" -C "$TMP"
DIR="$TMP/laptop-health-check-${VER}-linux-x86_64"
if [[ ! -d "$DIR" ]]; then
  # fallback: find extracted dir
  DIR=$(find "$TMP" -maxdepth 1 -type d -name 'laptop-health-check-*' | head -1)
fi

install -Dm755 "$DIR/laptop-health-check" /usr/local/bin/laptop-health-check
install -Dm644 "$DIR/laptop-health-check.desktop" /usr/share/applications/laptop-health-check.desktop || true
install -Dm644 "$DIR/laptop-health-check.svg" /usr/share/icons/hicolor/scalable/apps/laptop-health-check.svg || true
install -Dm644 "$DIR/laptop-health-check.png" /usr/share/icons/hicolor/256x256/apps/laptop-health-check.png || true

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database /usr/share/applications || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true

echo "Installed. Run: laptop-health-check"