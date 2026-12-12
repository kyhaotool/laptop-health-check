# Laptop Health Check Tool

Ứng dụng desktop **minh bạch** để kiểm tra sức khỏe laptop: phần cứng, RAM, ổ cứng, log hệ thống và các tệp tin nặng / lâu không dùng. Viết bằng **Rust + egui**, chạy native trên **Windows, Linux và Arch Linux**, không chạy ngầm và không gửi dữ liệu ra ngoài.

[![CI](https://github.com/kyhaotool/laptop-health-check/actions/workflows/ci.yml/badge.svg)](https://github.com/kyhaotool/laptop-health-check/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/kyhaotool/laptop-health-check)](https://github.com/kyhaotool/laptop-health-check/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

> **Tải bản mới nhất:** vào mục [**Releases**](https://github.com/kyhaotool/laptop-health-check/releases/latest) và chọn gói phù hợp với máy của bạn.

---

## Tính năng

- **Tổng quan sức khỏe**: CPU, RAM, nhiệt độ (nếu cảm biến hỗ trợ), tình trạng ổ cứng, uptime, biểu đồ CPU/RAM 60 giây gần nhất.
- **Quét tệp tin với thanh trượt 1 KB → 10 GB**: kéo slider theo thang logarit để lọc chính xác tệp lớn; có preset 1 KB, 1 MB, 10 MB, 100 MB, 500 MB, 1 GB, 5 GB, 10 GB.
- **Phát hiện tệp lâu không dùng**: ngưỡng số ngày tùy chỉnh (mặc định 180 ngày).
- **Xóa an toàn**: chỉ xóa khi bạn tick chọn và xác nhận trong hộp thoại; không bao giờ tự động xóa.
- **Xuất báo cáo**: HTML (mở bằng trình duyệt và in thành PDF), CSV danh sách tệp, JSON đầy đủ.
- **Lịch sử quét (SQLite local)**: so sánh hai lần quét cạnh nhau.
- **Windows**: chkdsk /scan, SFC /scannow, DISM RestoreHealth, Event Viewer (khi cấp quyền Admin 1 lần).
- **Linux**: đọc log lỗi qua `journalctl`, quét các thư mục hệ thống; hỗ trợ chạy bằng **root** qua `pkexec` (Polkit).
- **Hỗ trợ từ xa qua Wi-Fi** (kiểu UltraViewer, view-only): tạo mã mời 1 lần, xem màn hình, chat, nhận báo cáo — chỉ hoạt động khi bạn chủ động mở phiên.
- **Song ngữ Việt / Anh**, Dark / Light mode.

## Nguyên tắc minh bạch

1. **Không chạy ngầm**: mọi tác vụ chỉ chạy khi bạn bấm nút và dừng khi đóng ứng dụng.
2. **Không telemetry**: không có kết nối mạng ra ngoài, không gửi báo cáo tự động.
3. **Dữ liệu cục bộ**: lịch sử lưu trong SQLite tại máy của bạn.
   - Windows: `%LOCALAPPDATA%\LaptopHealthCheck\health_history.db`
   - Linux: `~/.local/share/laptop-health-check/health_history.db`
4. **Quyền tối thiểu**: chỉ xin Administrator (Windows UAC) hoặc Root (Linux Polkit/pkexec) một lần khi bạn chọn các tác vụ cần quyền.
5. **Không tự sửa hệ thống**: chỉ đọc và báo cáo; không tự động sửa registry, không tự xóa tệp.

## Tải và cài đặt

### Windows 10/11 (x64)

- **Tải trực tiếp `.exe` (portable):** https://github.com/kyhaotool/laptop-health-check/releases/latest (file `laptop-health-check-*-windows-x64.exe`)
- **Bản cài đặt (Setup):** tải `LaptopHealthCheck-Setup-<version>-x64.exe` từ Releases → chạy cài đặt (tạo shortcut + gỡ cài trong Control Panel).
- **Cài qua npm (Windows/macOS/Linux, cần Node.js 18+):**
  ```powershell
  npm i -g github:kyhaotool/laptop-health-check
  laptop-health-check
  ```

> Bản build chưa ký số (code signing certificate). Windows SmartScreen có thể hiện cảnh báo — chọn **More info → Run anyway** nếu bạn tin nguồn này. Kiểm tra hash với `SHA256SUMS.txt` trong Release.

### Linux (sudo / một lệnh)

```bash
curl -fsSL https://raw.githubusercontent.com/kyhaotool/laptop-health-check/main/scripts/install-linux.sh | sudo bash
```

Hoặc Debian/Ubuntu (`.deb`):

```bash
sudo apt install ./laptop-health-check_<version>_amd64.deb
```

Hoặc cài thủ công từ tar.gz:

```bash
tar -xzf laptop-health-check-<version>-linux-x86_64.tar.gz
cd laptop-health-check-<version>-linux-x86_64
sudo ./install.sh --system
```

### Arch Linux / Manjaro

```bash
sudo pacman -U laptop-health-check-<version>-1-x86_64.pkg.tar.zst
```

Nếu muốn tự build từ AUR-style PKGBUILD, xem [`packaging/arch/PKGBUILD`](packaging/arch/PKGBUILD).

### Chạy trực tiếp không cài

```bash
chmod +x laptop-health-check
./laptop-health-check
```

## Chạy với quyền root trên Linux

Ứng dụng chạy bình thường với quyền user. Khi cần đọc log hệ thống hoặc quét thư mục bị giới hạn quyền:

- Bấm **“Cấp quyền Admin (1 lần)”** trên thanh tiêu đề → ứng dụng gọi `pkexec` (Polkit) và tự khởi động lại với quyền root, giữ nguyên `DISPLAY`, `WAYLAND_DISPLAY`, `XAUTHORITY`, `XDG_RUNTIME_DIR`, `DBUS_SESSION_BUS_ADDRESS` để cửa sổ hiển thị đúng.
- Hoặc chạy trực tiếp (không khuyến nghị cho máy dùng chung):

```bash
sudo -E ./laptop-health-check
```

Ứng dụng không lưu mật khẩu, không tự nâng quyền và không chạy nền.

## Build từ mã nguồn

Yêu cầu: **Rust stable** (1.80+), `pkg-config`, và trên Linux thêm các thư viện phát triển:

```bash
# Ubuntu / Debian
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev \
  libxcb1-dev libx11-dev libgl1-mesa-dev libgtk-3-dev

# Arch
sudo pacman -S --needed base-devel rust pkgconf wayland xcb-util mesa
```

```bash
cargo build --release
cargo test --release
./target/release/laptop-health-check
```

## Cấu trúc dự án

```
src/
  main.rs            # khởi động egui, nạp font tiếng Việt
  models.rs          # kiểu dữ liệu, hằng số ngưỡng 1 KB – 10 GB
  scanner/           # quét phần cứng, hệ thống, tệp tin, quyền admin
  ui/                # các tab giao diện (dashboard, files, system, remote…)
  storage.rs         # lịch sử SQLite cục bộ
  report.rs          # xuất HTML / CSV / JSON
  remote.rs          # hỗ trợ Wi-Fi view-only
packaging/
  linux/             # .desktop, AppStream metainfo
  windows/           # script Inno Setup tạo installer
  icons/             # icon SVG/PNG/ICO
.github/workflows/   # CI + release tự động cho Linux, Arch, Windows
```

## Phát hành

Mỗi tag `v*` (ví dụ `v1.0.0`) sẽ kích hoạt GitHub Actions:

- build và test trên Linux + Windows;
- tạo `.tar.gz` + `.deb` cho Linux, `.pkg.tar.zst` cho Arch, `.zip` portable + installer `.exe` cho Windows;
- đính kèm tất cả vào GitHub Release tương ứng.

## Giấy phép

[MIT](LICENSE) © 2026 kyhaotool
