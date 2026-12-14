# Laptop Health Check Tool

[Tiếng Việt](README.md) | [English](README.en.md)

A transparent, **local-first** desktop app for inspecting laptop health: hardware, battery, thermals, disks, system logs, large files and stale files. Built with **Rust + egui** for **Windows and Linux**.

Version **1.0.5** replaces the old custom remote viewer with **Sunshine + Moonlight** — an open-source remote-support stack that works over the Internet, not just on the same Wi-Fi.

[![CI](https://github.com/kyhaotool/laptop-health-check/actions/workflows/ci.yml/badge.svg)](https://github.com/kyhaotool/laptop-health-check/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/kyhaotool/laptop-health-check)](https://github.com/kyhaotool/laptop-health-check/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

> **Download:** see [Releases](https://github.com/kyhaotool/laptop-health-check/releases/latest).

---

## Features

- Health dashboard: CPU, RAM, battery, thermals, disks, uptime and live charts.
- CPU / battery / thermal / storage / diagnostics tabs.
- Large-file and stale-file scanner with a 1 KB – 10 GB logarithmic threshold.
- Folder usage browser with per-directory size and drill-down.
- Safe deletion: only selected files, with an explicit confirmation dialog.
- HTML / CSV / JSON reports.
- Local SQLite scan history and side-by-side comparison.
- Persistent notification centre.
- Windows: chkdsk, SFC, DISM and Event Viewer (after one-time admin elevation).
- Linux: journal logs and system folders; optional Polkit elevation.
- Vietnamese / English UI, dark / light themes.
- Optional **Sunshine + Moonlight** remote support over LAN, the Internet or Tailscale.

## Remote support

1. On the host laptop, open **Remote Support** → **Install Sunshine**. The app downloads the official Sunshine AppImage into its own data directory (no root required).
2. Press **Start Sunshine**. On GNOME/Wayland, approve the screen-sharing dialog the first time.
3. The app creates a local Sunshine web account and stores it in `settings.json` with mode `600` on Unix.
4. The technician installs **Moonlight**, chooses **Add PC**, and enters the address shown by the app.
5. Moonlight displays a 4-digit PIN; enter it in the app (or in Sunshine’s web UI at `https://localhost:47990`).
6. Choose **Desktop** and start with 1080p / 60 FPS / 10–20 Mbps / HEVC; enable FEC on weak networks.

Connection options:

| Network | Address | Notes |
|---|---|---|
| Same Wi-Fi | `192.168.x.x:47989` | Fastest, no router changes |
| Internet + UPnP | `public-ip:47989` | Router must support UPnP |
| Internet + port forwarding | `public-ip:47989` | Forward the Sunshine ports below |
| Tailscale | `100.x.x.x:47989` | No port forwarding; works behind CGNAT |

Required Sunshine ports: TCP `47984`, `47989`, `48010`; UDP `47998`, `47999`, `48000`, `48002`, `48010`. **Do not expose** TCP `47990` (local web UI) to the Internet.

If UPnP is unavailable, use **Tailscale** on both machines. It is free for personal use, needs no port forwarding and keeps a stable `100.x.x.x` address.

Remote support is opt-in. It starts only after you press the button, and the app stops Sunshine on a normal exit. There is no built-in chat or file transfer; use an external chat/phone channel. The Sunshine web manager listens on port `47990`; the app calls it over `https://localhost:47990`, and the generated password is stored locally with mode `600`. Never forward `47990` to the Internet. On untrusted networks, set `origin_web_ui_allowed = pc` in `sunshine.conf` to restrict the web UI to localhost, or block the port in your firewall.

## Privacy and transparency

- Local-first: scans, history and notifications stay on your machine.
- No telemetry and no app account.
- Background mode is **off by default**; enabling it is an explicit choice.
- Admin/root is requested only for a specific action, through UAC or Polkit.
- The app only reads and reports; it does not modify system settings or delete files automatically.

Network calls:

| When | Destination | Purpose |
|---|---|---|
| You press **Check for updates** | `api.github.com` | Compare the latest release |
| Remote tab is open and Sunshine is installed | `api.ipify.org` | Show the public IP to the technician |
| You press **Install Sunshine** | Sunshine GitHub Releases | Download the official AppImage / installer |
| You press **Install Moonlight** | Flathub | Optional viewer installation |
| You press **Install Tailscale** | system package repository | Optional Tailscale installation |
| You open a help link | your browser | Documentation / downloads |

No scan results, file names or hardware details are uploaded.

Data locations:

- Windows: `%LOCALAPPDATA%\LaptopHealthCheck\`
- Linux: `~/.local/share/laptop-health-check/`
  - `health_history.db`, `notifications.json`, `settings.json`, `sunshine.log`
  - `tools/sunshine/` when Sunshine is installed by the app

`settings.json` may contain the local Sunshine web password and is chmod `600` on Unix.

## Install

### Windows 10/11 (x64)

- Portable: `laptop-health-check-<version>-windows-x64.exe` from Releases.
- Installer: `LaptopHealthCheck-Setup-<version>-x64.exe`.
- npm (Node.js 18+):

  ```powershell
  npm i -g --allow-git=all github:kyhaotool/laptop-health-check
  laptop-health-check
  ```

  npm 12 blocks git dependencies and install scripts by default. `--allow-git=all` permits the GitHub install; if the postinstall script is blocked, the launcher downloads the binary on first run. On older npm versions the flag can be omitted.

The builds are not commercially code-signed; SmartScreen may warn. Verify `SHA256SUMS.txt` from the release.

### Linux

```bash
curl -fsSL https://raw.githubusercontent.com/kyhaotool/laptop-health-check/main/scripts/install-linux.sh | sudo bash
```

Or install the `.deb` / `.pkg.tar.zst` / tar.gz asset from Releases:

```bash
tar -xzf laptop-health-check-<version>-linux-x86_64.tar.gz
cd laptop-health-check-<version>-linux-x86_64
./install.sh          # user install
# or: sudo ./install.sh --system
```

Remote support needs `curl`. `pkexec` (Polkit) is used for Tailscale and privileged actions; `flatpak` is optional for Moonlight.

## Build from source

Requirements: Rust stable, `pkg-config`, and on Linux:

```bash
# Ubuntu / Debian
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev \
  libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libx11-dev libgl1-mesa-dev libgbm-dev libdrm-dev libegl1-mesa-dev \
  libgtk-3-dev libssl-dev

# Arch
sudo pacman -S --needed base-devel rust pkgconf wayland libxkbcommon \
  libxcb libx11 mesa gtk3
```

```bash
cargo build --release
cargo test --release
./target/release/laptop-health-check
```

## Project layout

```
src/
  main.rs            # egui entry point and Vietnamese font loading
  models.rs          # shared data types and thresholds
  scanner/           # hardware, system, files, folder usage, admin helpers
  ui/                # dashboard, battery, CPU, storage, thermal, remote, history, settings
  storage.rs         # local SQLite, settings and notifications
  report.rs          # HTML / CSV / JSON export
  sunshine.rs        # Sunshine install/config/run/pairing, Tailscale and Moonlight helpers
  updater.rs         # GitHub release update check and self-update
packaging/           # Linux, Windows, Arch and icon assets
.github/workflows/   # CI and tagged release builds
```

## Releases

Pushing a tag such as `v1.0.5` triggers GitHub Actions to build and test on Linux and Windows, package `.tar.gz`, `.deb`, `.pkg.tar.zst`, portable `.zip` and the Windows installer, generate `SHA256SUMS.txt`, and publish the GitHub Release.

See [CHANGELOG.md](CHANGELOG.md).

## License and copyright

The project source and original assets are released under the **MIT License**.

**Copyright (c) 2026 kyhaotool and contributors.**

See [LICENSE](LICENSE), [COPYRIGHT.md](COPYRIGHT.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Sunshine and Moonlight are separate GPL-3.0 programs. This app does not bundle them; it downloads official builds only when the user asks and runs Sunshine as an external process.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).
