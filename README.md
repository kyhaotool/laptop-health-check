# Laptop Health Check Tool

[Tiếng Việt](README.md) | [English](README.en.md)

Ứng dụng desktop **minh bạch, chạy cục bộ** để kiểm tra sức khỏe laptop: phần cứng, pin, nhiệt độ, ổ cứng, log hệ thống và các tệp tin nặng / lâu không dùng. Viết bằng **Rust + egui**, chạy native trên **Windows và Linux**.

Phiên bản **1.0.5** thay thế tính năng hỗ trợ từ xa cũ bằng **Sunshine + Moonlight** — giải pháp mã nguồn mở, hoạt động qua Internet, không cần cùng Wi-Fi.

[![CI](https://github.com/kyhaotool/laptop-health-check/actions/workflows/ci.yml/badge.svg)](https://github.com/kyhaotool/laptop-health-check/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/kyhaotool/laptop-health-check)](https://github.com/kyhaotool/laptop-health-check/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-stable-orange.svg)](https://www.rust-lang.org/)

> **Tải bản mới nhất:** vào mục [**Releases**](https://github.com/kyhaotool/laptop-health-check/releases/latest) và chọn gói phù hợp.

---

## Tính năng

### Chẩn đoán cục bộ

- **Tổng quan sức khỏe**: CPU, RAM, nhiệt độ (nếu cảm biến hỗ trợ), tình trạng ổ cứng, uptime, biểu đồ CPU/RAM 60 giây gần nhất.
- **Pin**: mức pin, tình trạng sạc, dung lượng thiết kế / thực tế, số chu kỳ (khi hệ thống cung cấp).
- **CPU & hiệu năng**: tải từng nhân, xung nhịp, tiến trình nặng, thông tin vi xử lý.
- **Ổ cứng & SSD**: dung lượng, filesystem, nhiệt độ và tình trạng SMART nếu đọc được.
- **Nhiệt độ & làm mát**: cảm biến nhiệt, quạt, ngưỡng cảnh báo.
- **Quét tệp tin 1 KB → 10 GB**: thanh trượt logarit, preset nhanh, lọc tệp lớn / tệp lâu không dùng.
- **Trình duyệt dung lượng thư mục**: xem thư mục nào chiếm nhiều dung lượng, đi sâu từng cấp.
- **Xóa an toàn**: chỉ xóa khi bạn tick chọn và xác nhận; không bao giờ tự động xóa.
- **Xuất báo cáo**: HTML (in thành PDF), CSV danh sách tệp, JSON đầy đủ.
- **Lịch sử quét (SQLite local)**: so sánh hai lần quét cạnh nhau.
- **Windows**: chkdsk /scan, SFC /scannow, DISM RestoreHealth, Event Viewer (khi cấp quyền Admin 1 lần).
- **Linux**: đọc log lỗi qua `journalctl`, quét thư mục hệ thống; hỗ trợ `pkexec` (Polkit).
- **Thông báo**: mọi toast đều được lưu lại trong bảng thông báo (🔔) để xem lại.
- **Song ngữ Việt / Anh**, Dark / Light mode, giao diện glassmorphism.

### Hỗ trợ từ xa (tuỳ chọn)

- **Sunshine** làm máy chủ trên laptop cần hỗ trợ.
- **Moonlight** làm trình xem trên máy kỹ thuật viên (Windows, macOS, Linux, Android, iOS).
- Hỗ trợ **cùng Wi-Fi**, **qua Internet** (UPnP hoặc mở cổng thủ công) và **Tailscale** khi router không hỗ trợ UPnP.
- Ghép nối bằng **PIN 4 số** qua API cục bộ của Sunshine.
- **Chỉ bật khi bạn bấm**: app không tự bật remote, không chạy nền mặc định, và dừng Sunshine khi app đóng bình thường.
- Không chat / gửi tệp trong app; dùng điện thoại hoặc ứng dụng chat bên ngoài khi cần trao đổi.

---

## Hỗ trợ từ xa qua Internet

### Cách hoạt động

1. Trên máy cần hỗ trợ, mở tab **Remote Support** → bấm **Cài Sunshine**. App tải AppImage chính thức từ GitHub của Sunshine và lưu trong dữ liệu ứng dụng, **không cần quyền root**.
2. Bấm **Bật Sunshine**. Lần đầu trên GNOME/Wayland, hệ thống sẽ hỏi chia sẻ màn hình — bấm **Chia sẻ**.
3. App tạo tài khoản web Sunshine cục bộ và lưu trong `settings.json` (quyền `600` trên Unix). Tài khoản này chỉ dùng để app duyệt PIN, không phải tài khoản mạng.
4. Kỹ thuật viên cài **Moonlight** trên máy của họ, chọn **Add PC**, nhập địa chỉ app hiển thị.
5. Moonlight hiện **PIN 4 số** → nhập PIN vào app (hoặc Web UI `https://localhost:47990` trên máy host).
6. Chọn **Desktop**, đặt 1080p / 60 FPS / 10–20 Mbps / HEVC; bật FEC nếu mạng yếu.

### Địa chỉ kết nối

| Mạng | Địa chỉ | Ghi chú |
|---|---|---|
| Cùng Wi-Fi | `192.168.x.x:47989` | Nhanh nhất, không cần cấu hình router |
| Internet + UPnP | `IP-công-cộng:47989` | App bật UPnP của Sunshine; router phải hỗ trợ |
| Internet + mở cổng tay | `IP-công-cộng:47989` | Mở các cổng bên dưới trong router |
| Tailscale | `100.x.x.x:47989` | Không cần mở cổng; hoạt động sau CGNAT |

### Cổng Sunshine

| Cổng | Giao thức | Dùng cho |
|---|---|---|
| 47984 | TCP | HTTPS / control |
| 47989 | TCP | HTTP / control |
| 48010 | TCP + UDP | RTSP / video |
| 47998 | UDP | Video |
| 47999 | UDP | Control |
| 48000 | UDP | Audio |
| 48002 | UDP | Microphone |

**Không** mở `47990` ra Internet. Đây là Web UI quản trị cục bộ của Sunshine (`https://localhost:47990`).

### Router không hỗ trợ UPnP?

Dùng **Tailscale** trên cả hai máy:

- Miễn phí cho nhu cầu cá nhân.
- Tạo mạng riêng WireGuard, không cần mở cổng, an toàn hơn Wi-Fi công cộng.
- Địa chỉ `100.x.x.x` không đổi khi IP công cộng thay đổi.
- App có nút cài Tailscale trên Arch Linux (qua Polkit) và nút mở trang đăng nhập.

### Bảo mật remote support

- Remote **opt-in**: chỉ bật khi bạn bấm; app không tự kết nối.
- Sunshine lắng nghe Web UI trên cổng `47990` ở các interface mạng; app chỉ gọi qua `https://localhost:47990` và mật khẩu web ngẫu nhiên được lưu cục bộ với quyền `600`. **Không** mở `47990` ra Internet. Trên mạng không tin cậy, đặt `origin_web_ui_allowed = pc` trong `sunshine.conf` để chỉ localhost được truy cập Web UI, hoặc chặn cổng này bằng firewall.
- Ghép nối cần PIN do Moonlight hiển thị; app không tự chấp nhận thiết bị lạ.
- App dừng Sunshine khi thoát bình thường. Nếu app bị kill cứng, hãy bấm **Tắt** trong tab Remote Support.
- Sunshine và Moonlight là chương trình riêng, tuân theo **GPL-3.0**; xem [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- Không có chat / chuyển tệp tích hợp — dùng kênh liên lạc bên ngoài.

---

## Minh bạch & quyền riêng tư

1. **Local-first**: dữ liệu quét, lịch sử và thông báo nằm trên máy bạn.
2. **Không telemetry, không tài khoản**: app không gửi số liệu chẩn đoán, không có analytics.
3. **Không chạy ngầm mặc định**: chế độ chạy ngầm là tuỳ chọn, bạn phải tự bật.
4. **Quyền tối thiểu**: chỉ xin Administrator (Windows UAC) hoặc Root (Linux Polkit/pkexec) khi bạn chọn tác vụ cần quyền.
5. **Không tự sửa hệ thống**: chỉ đọc và báo cáo; không tự sửa registry, không tự xóa tệp.

### Các kết nối mạng duy nhất

| Khi nào | Đích | Mục đích |
|---|---|---|
| Bạn bấm **Kiểm tra cập nhật** | `api.github.com` | So sánh phiên bản mới |
| Bạn mở tab **Remote Support** và Sunshine đã cài | `api.ipify.org` | Hiển thị IP công cộng cho kỹ thuật viên |
| Bạn bấm **Cài Sunshine** | GitHub Releases của Sunshine | Tải AppImage / bộ cài chính thức |
| Bạn bấm **Cài Moonlight** | Flathub | Cài Moonlight (tuỳ chọn) |
| Bạn bấm **Cài Tailscale** | kho phần mềm hệ thống | Cài Tailscale (tuỳ chọn) |
| Bạn bấm link trợ giúp | trình duyệt | Mở trang tài liệu / tải xuống |

Không có kết nối nào chứa dữ liệu quét, tên tệp hay thông tin phần cứng.

### Vị trí dữ liệu

- **Windows**: `%LOCALAPPDATA%\LaptopHealthCheck\`
- **Linux**: `~/.local/share/laptop-health-check/`
  - `health_history.db` — lịch sử quét
  - `notifications.json` — thông báo đã hiển thị
  - `settings.json` — cài đặt (có thể chứa mật khẩu web Sunshine, quyền `600`)
  - `sunshine.log` — log Sunshine do app quản lý
  - `tools/sunshine/` — AppImage Sunshine (nếu bạn chọn cài)

Xóa thư mục này sẽ xóa lịch sử và cài đặt cục bộ; không ảnh hưởng dữ liệu hệ thống.

---

## Tải và cài đặt

### Windows 10/11 (x64)

- **Portable**: tải `laptop-health-check-<version>-windows-x64.exe` từ [Releases](https://github.com/kyhaotool/laptop-health-check/releases/latest).
- **Bộ cài**: tải `LaptopHealthCheck-Setup-<version>-x64.exe` → chạy → tạo shortcut và mục gỡ cài.
- **npm** (cần Node.js 18+):
  ```powershell
  npm i -g --allow-git=all github:kyhaotool/laptop-health-check
  laptop-health-check
  ```
  npm 12 chặn dependency dạng git và script cài đặt theo mặc định. Cờ `--allow-git=all` cho phép tải gói từ GitHub; nếu script bị chặn, lần chạy đầu tiên vẫn tự tải binary. Với npm cũ hơn, có thể bỏ cờ này.

> Bản build chưa ký số thương mại. Windows SmartScreen có thể cảnh báo — chọn **More info → Run anyway** nếu bạn tin nguồn này. Đối chiếu hash với `SHA256SUMS.txt` trong Release.

### Linux (một lệnh)

```bash
curl -fsSL https://raw.githubusercontent.com/kyhaotool/laptop-health-check/main/scripts/install-linux.sh | sudo bash
```

Hoặc Debian/Ubuntu (`.deb`):

```bash
sudo apt install ./laptop-health-check_<version>_amd64.deb
```

Hoặc tar.gz:

```bash
tar -xzf laptop-health-check-<version>-linux-x86_64.tar.gz
cd laptop-health-check-<version>-linux-x86_64
./install.sh          # cài cho user hiện tại (~/.local)
# hoặc: sudo ./install.sh --system
```

### Arch Linux / Manjaro

```bash
sudo pacman -U laptop-health-check-<version>-1-x86_64.pkg.tar.zst
```

Hoặc build từ [`packaging/arch/PKGBUILD`](packaging/arch/PKGBUILD).

### Chạy trực tiếp không cài

```bash
chmod +x laptop-health-check
./laptop-health-check
```

### Phụ thuộc cho remote support

- `curl` — tải Sunshine, gọi API ghép nối, kiểm tra IP công cộng (Windows 10/11 đã có sẵn).
- `pkexec` (Polkit) — cài Tailscale và thao tác cần quyền trên Linux.
- `flatpak` — tuỳ chọn, để cài Moonlight trên máy kỹ thuật viên.
- Tailscale — tuỳ chọn, khi router không hỗ trợ UPnP.

---

## Chạy với quyền root trên Linux

Ứng dụng chạy bình thường với quyền user. Khi cần đọc log hệ thống hoặc quét thư mục bị giới hạn quyền:

- Bấm **“Cấp quyền Admin (1 lần)”** → app gọi `pkexec` và khởi động lại với quyền root, giữ `DISPLAY`, `WAYLAND_DISPLAY`, `XAUTHORITY`, `XDG_RUNTIME_DIR`, `DBUS_SESSION_BUS_ADDRESS`.
- Hoặc chạy trực tiếp (không khuyến nghị cho máy dùng chung):

```bash
sudo -E ./laptop-health-check
```

App không lưu mật khẩu và không tự nâng quyền.

---

## Build từ mã nguồn

Yêu cầu: **Rust stable**, `pkg-config`, và trên Linux thêm thư viện phát triển:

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

Kiểm tra định dạng và lint:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets
```

---

## Cấu trúc dự án

```
src/
  main.rs            # khởi động egui, nạp font tiếng Việt
  models.rs          # kiểu dữ liệu, hằng số ngưỡng 1 KB – 10 GB
  scanner/           # phần cứng, hệ thống, tệp tin, dung lượng, quyền admin
  ui/                # dashboard, pin, CPU, ổ cứng, nhiệt độ, remote, lịch sử, cài đặt
  storage.rs         # SQLite + settings + notifications cục bộ
  report.rs          # xuất HTML / CSV / JSON
  sunshine.rs        # cài đặt, cấu hình, chạy và ghép nối Sunshine; Tailscale/Moonlight
  updater.rs         # kiểm tra và tự cập nhật từ GitHub Releases
packaging/
  linux/             # .desktop, AppStream metainfo
  windows/           # script Inno Setup tạo installer
  arch/              # PKGBUILD
  icons/             # icon SVG/PNG/ICO
.github/workflows/   # CI + release tự động cho Linux, Arch, Windows
```

---

## Phát hành

Mỗi tag `v*` (ví dụ `v1.0.5`) kích hoạt GitHub Actions:

- build và test trên Linux + Windows;
- tạo `.tar.gz` + `.deb` cho Linux, `.pkg.tar.zst` cho Arch;
- tạo `.zip` portable + installer `.exe` cho Windows;
- tạo `SHA256SUMS.txt` và đính kèm tất cả vào GitHub Release.

Xem [CHANGELOG.md](CHANGELOG.md) để biết thay đổi từng phiên bản.

---

## Giấy phép & bản quyền

Mã nguồn và tài nguyên gốc của dự án được phát hành theo **MIT License**.

**Copyright (c) 2026 kyhaotool và các cộng tác viên.**

Bạn được phép sử dụng, sửa, phân phối và bán bản sao, miễn là giữ nguyên thông báo bản quyền và giấy phép. Xem [LICENSE](LICENSE) và [COPYRIGHT.md](COPYRIGHT.md).

### Bên thứ ba

- **Sunshine** — GPL-3.0, https://github.com/SunshineStream/Sunshine
- **Moonlight** — GPL-3.0, https://github.com/moonlight-stream/moonlight-qt
- **Tailscale** — BSD-3-Clause, https://tailscale.com/
- Các crate Rust — giấy phép của từng crate (chủ yếu MIT / Apache-2.0)

App **không nhúng** Sunshine hay Moonlight. Khi bạn bấm cài, app tải bản chính thức từ GitHub hoặc Flathub; chương trình đó vẫn tuân theo giấy phép riêng của nó. Xem [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

---

## Đóng góp

- Đọc [CONTRIBUTING.md](CONTRIBUTING.md) trước khi gửi pull request.
- Tuân thủ [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
- Báo lỗi bảo mật theo [SECURITY.md](SECURITY.md) — **không** đăng chi tiết khai thác công khai.
- Mọi đóng góp đều được chào đón: báo lỗi, dịch thuật, tài liệu, giao diện, kiểm thử.
