# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [1.0.5] - 2026-12-14

### Added

- Optional remote support based on **Sunshine** (host) and **Moonlight**
  (viewer), including Internet connections.
- Automatic Sunshine detection, download/install, configuration and process
  lifecycle management.
- PIN pairing through Sunshine's local API.
- UPnP support, manual port-forwarding guidance and public-IP display.
- Tailscale installation/login helpers for routers without UPnP.
- Moonlight detection and optional Flatpak installation for the viewer side.
- Battery, thermal, storage-usage and diagnostics views.
- Folder usage browser with per-directory totals and drill-down.
- Persistent notification history with a header bell and unread count.
- Whole-page scrolling and horizontal scrolling for the file table.
- Password reveal and copy controls for the local Sunshine web account.

### Changed

- Redesigned dark glassmorphism UI.
- History database is vacuumed after deleting a scan record.
- Settings file is written with mode `600` on Unix because it can contain the
  local Sunshine web password.
- Version is now `1.0.5` (no `-demo` suffix).

### Removed

- The old custom remote protocol, invite codes, chat, screenshot/recording and
  file-transfer implementation.
- `xcap` and `image` dependencies.

### Fixed

- Infinite recursion in the notification helper.
- Stuck remote connection state in the old implementation (superseded).
- File-count display when filters are active.

## [1.0.4] - 2026-12-12

### Fixed

- Stuck “connected” state in the old remote session.
- Keepalive and reconnect handling.

## [1.0.3] - 2026-12-12

### Added

- Streaming control toggle and mouse-control events in the old remote viewer.

## [1.0.0] - 2026-12-12

### Added

- Initial public release: hardware, system, disk and file diagnostics for
  Windows and Linux, reports, local history, Vietnamese/English UI, packaging
  for Linux, Arch and Windows.

Older changes and release assets are available on the
[GitHub Releases](https://github.com/kyhaotool/laptop-health-check/releases) page.
