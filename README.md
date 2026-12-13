# Laptop Health Check (Tải & Cài đặt)

Mã nguồn mở (**MIT**) nằm ngay trong repo này — thư mục `src/` (Rust + egui). Repo đồng thời phát hành **file cài/tải về** ở mục Releases.

Build từ source: `cargo build --release` (cần Rust; Linux cần thêm libgtk-3-dev, libxcb, libgbm-dev, libdrm-dev).

## Windows (EXE / Setup)
- Tải trực tiếp (chạy ngay): https://github.com/kyhaotool/laptop-health-check/releases/latest/download/laptop-health-check-1.0.4-windows-x64.exe
- Setup installer: https://github.com/kyhaotool/laptop-health-check/releases/latest/download/LaptopHealthCheck-Setup-1.0.4-x64.exe
- Bản portable zip: https://github.com/kyhaotool/laptop-health-check/releases/latest/download/laptop-health-check-1.0.4-windows-x64-portable.zip
- Tất cả file + SHA256: https://github.com/kyhaotool/laptop-health-check/releases/latest

## Linux
Cài 1 lệnh (sudo):
```bash
curl -fsSL https://raw.githubusercontent.com/kyhaotool/laptop-health-check/main/scripts/install-linux.sh | sudo bash
laptop-health-check
```

Tải thủ công:
- Linux x86_64: https://github.com/kyhaotool/laptop-health-check/releases/latest/download/laptop-health-check-1.0.4-linux-x86_64.tar.gz
- Debian/Ubuntu (.deb): https://github.com/kyhaotool/laptop-health-check/releases/latest/download/laptop-health-check_1.0.4_amd64.deb
- Arch Linux (.pkg.tar.zst): https://github.com/kyhaotool/laptop-health-check/releases/latest/download/laptop-health-check-1.0.4-1-x86_64.pkg.tar.zst
- SHA256: https://github.com/kyhaotool/laptop-health-check/releases/latest/download/SHA256SUMS.txt

## Cài qua npm (Windows/Linux, cần Node.js 18+)
```bash
npm i -g github:kyhaotool/laptop-health-check
laptop-health-check
```

Nếu cài lỗi hoặc muốn cài lại sạch (xóa kỹ bản hỏng):
```powershell
npm uninstall -g laptop-health-check
npm cache clean --force
# Xóa thủ công phần còn sót (nếu còn)
Remove-Item -Recurse -Force "$env:APPDATA\npm\node_modules\laptop-health-check" -ErrorAction SilentlyContinue
Remove-Item -Force "$env:APPDATA\npm\laptop-health-check*" -ErrorAction SilentlyContinue
# Cài lại
npm i -g github:kyhaotool/laptop-health-check#main
laptop-health-check
```

## Hỗ trợ từ xa qua Wi-Fi (mới ở 1.0.4)
- Máy cần hỗ trợ: mở tab **Hỗ trợ Wi-Fi**, bật **Cho phép xem màn hình**, bấm **Mở phiên hỗ trợ Wi-Fi** và đọc **Mã mời**.
- Máy kỹ thuật viên: nhập IP + cổng + mã mời, bấm **Kết nối / Kết nối lại**.
- Muốn điều khiển chuột/phím: máy cần hỗ trợ phải bật thêm **Cho phép kỹ thuật viên điều khiển chuột/phím**.
- Từ 1.0.4, mã mời được lưu lại khi mở lại app (bấm **Đổi mã** nếu muốn mã mới). Bản cũ hơn sẽ đổi mã mỗi lần mở app.

### Không thấy màn hình sau khi báo "Đã kết nối"
1. Máy bên kia phải bật **Cho phép xem màn hình (streaming)** trước hoặc trong khi mở phiên.
2. Nếu máy bên kia vừa mở lại app/phiên mới: mã mời có thể đã đổi. Lấy mã mới rồi bấm **Ngắt kết nối** → **Kết nối lại**.
3. Nếu báo **Mã mời không đúng**: mã đã đổi do app bên kia khởi động lại — nhập mã hiện tại trên màn hình máy đó.
4. Màn hình bị khoá thường cho ảnh đen; cần mở khoá máy bên kia.

## Gỡ cài đặt (Uninstall)

### Windows
- Nếu cài bằng **Setup**: mở *Settings > Apps* (hoặc Control Panel) và gỡ **Laptop Health Check**.
- Nếu cài bằng **npm**:
```powershell
npm uninstall -g laptop-health-check
```
- Nếu dùng file **.exe portable**: xóa file `.exe` là xong.

### Linux
- Nếu cài bằng file **.deb**:
```bash
sudo apt remove laptop-health-check
```
- Nếu cài bằng script tar.gz:
```bash
sudo rm -f /usr/local/bin/laptop-health-check
sudo rm -f /usr/share/applications/laptop-health-check.desktop
sudo rm -f /usr/share/icons/hicolor/scalable/apps/laptop-health-check.svg
sudo rm -f /usr/share/icons/hicolor/256x256/apps/laptop-health-check.png
rm -rf ~/.local/share/laptop-health-check
```

### npm (mọi nền tảng)
```bash
npm uninstall -g laptop-health-check
```
