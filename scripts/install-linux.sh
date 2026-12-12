#!/usr/bin/env bash
set -euo pipefail
REPO="kyhaotool/laptop-health-check"
TAG=$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | grep -o '"tag_name": *"[^"]*"' | head -1 | cut -d'"' -f4)
[ -n "$TAG" ] || { echo "Cannot determine latest release"; exit 1; }
VER="${TAG#v}"
ASSET="laptop-health-check-${VER}-linux-x86_64.tar.gz"
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
curl -fL --retry 3 -o "$TMP/$ASSET" "https://github.com/${REPO}/releases/download/${TAG}/${ASSET}"
tar -xzf "$TMP/$ASSET" -C "$TMP"
DIR=$(find "$TMP" -maxdepth 1 -type d -name 'laptop-health-check-*' | head -1)
install -Dm755 "$DIR/laptop-health-check" /usr/local/bin/laptop-health-check
echo "Installed. Run: laptop-health-check"
